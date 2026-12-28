// SPDX-License-Identifier: GPL-3.0-or-later
//! Windows: one transparent topmost window per pet. Clicks pass through, except on the
//! pet's body.
mod window;

use crate::{artist::*, settings::*, KEEP, WINDOW_SCALE};
use petcursor_brain::{anchor_and_scale, frame_name, PetView, World};
use std::{
    cell::{Cell, RefCell},
    mem::zeroed,
    ptr::{null, null_mut},
};
use window::SettingsWindow;
use windows_sys::{
    core::{w, BOOL, PCWSTR},
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::*, Registry::*, SystemInformation::*, Threading::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};

const TRAY: u32 = WM_APP + 1;
/// Milliseconds between two steps
const FAST: u32 = 15;
const SLOW: u32 = 100;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn seconds() -> f64 {
    unsafe { GetTickCount64() as f64 / 1000. }
}

/// A square of premultiplied BGRA pixels with one frame in it, mirrored or not. The box of
/// the pet is `size` wide, in the middle of the square.
fn render(artist: &mut Artist, frame: usize, mirrored: bool, size: f64, side: i32) -> Vec<u32> {
    let (pixels, flipped) = artist.image(frame);
    let n = IMAGE_SIZE as i32;
    let at = |x: i32, y: i32| -> [f32; 4] {
        if x < 0 || y < 0 || x >= n || y >= n {
            return [0.; 4];
        }
        let p = &pixels[(y * n + x) as usize * 4..][..4];
        let a = p[3] as f32;
        [p[0] as f32 * a / 255., p[1] as f32 * a / 255., p[2] as f32 * a / 255., a]
    };
    let (anchor, scale) = anchor_and_scale(frame_name(frame).0);
    let zoom = n as f64 / (size * scale);
    let turn = if mirrored != flipped { -1. } else { 1. };
    let middle = side as f64 / 2.;
    let mut out = Vec::with_capacity((side * side) as usize);
    // 3x3 samples per pixel, so that shrinking leaves no jagged edges
    const S: i32 = 3;
    for y in 0..side {
        for x in 0..side {
            let mut sum = [0f32; 4];
            for k in 0..S * S {
                let px = x as f64 + ((k % S) as f64 + 0.5) / S as f64 - middle;
                let py = y as f64 + ((k / S) as f64 + 0.5) / S as f64 - middle - size * (anchor - 0.5);
                let u = px * turn * zoom + n as f64 * 0.5 - 0.5;
                let v = py * zoom + n as f64 * anchor - 0.5;
                if u < -1. || v < -1. || u > n as f64 || v > n as f64 {
                    continue;
                }
                let (fx, fy) = ((u - u.floor()) as f32, (v - v.floor()) as f32);
                let (x0, y0) = (u.floor() as i32, v.floor() as i32);
                let (a, b, c, d) = (at(x0, y0), at(x0 + 1, y0), at(x0, y0 + 1), at(x0 + 1, y0 + 1));
                for q in 0..4 {
                    sum[q] += (a[q] * (1. - fx) + b[q] * fx) * (1. - fy) + (c[q] * (1. - fx) + d[q] * fx) * fy;
                }
            }
            let [r, g, b, a] = sum.map(|v| (v / (S * S) as f32 + 0.5) as u32);
            out.push(a << 24 | r.min(a) << 16 | g.min(a) << 8 | b.min(a));
        }
    }
    out
}

/// A bitmap in memory, from the top line down
struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    bits: *mut u32,
    width: i32,
    height: i32,
}

impl Surface {
    fn new(width: i32, height: i32) -> Option<Surface> {
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                ..zeroed()
            };
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bitmap.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            SelectObject(dc, bitmap as _);
            Some(Surface { dc, bitmap, bits: bits as _, width, height })
        }
    }

    fn pixels(&mut self) -> &mut [u32] {
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, (self.width * self.height) as usize)
        }
    }

    fn save(&mut self, file: &str) {
        let (w, h) = (self.width, self.height);
        let size = (w * h * 4) as u32;
        let mut out = b"BM".to_vec();
        for v in [54 + size, 0, 54, 40, w as u32, (-h) as u32, 1 | 32 << 16, 0, size, 0, 0, 0, 0] {
            out.extend(v.to_le_bytes());
        }
        self.pixels().iter().for_each(|p| out.extend(p.to_le_bytes()));
        std::fs::write(file, out).unwrap();
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            DeleteDC(self.dc);
            DeleteObject(self.bitmap as _);
        }
    }
}

struct PetWindow {
    hwnd: HWND,
    surface: Option<Surface>,
    artist: Artist,
    size: f64,
    rendered: Vec<((u16, bool), Vec<u32>)>,
    shown: Option<(u16, bool)>,
    at: (i32, i32),
    interactive: bool,
    visible: bool,
}

impl PetWindow {
    fn new(pet: &PetSettings) -> PetWindow {
        let style = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let hwnd = unsafe {
            let instance = GetModuleHandleW(null());
            CreateWindowExW(style, w!("PetCursor"), w!("PetCursor"), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), instance, null())
        };
        PetWindow {
            hwnd,
            surface: None,
            artist: Artist::new(pet.look, 2),
            size: 0.,
            rendered: Vec::new(),
            shown: None,
            at: (0, 0),
            interactive: false,
            visible: false,
        }
    }

    fn set_pet(&mut self, pet: &PetSettings, scale: f64) {
        let size = (pet.size as f64 * scale).round();
        let resized = size != self.size;
        if resized {
            self.size = size;
            let side = (size * WINDOW_SCALE / 2.).round() as i32 * 2;
            self.surface = Surface::new(side, side);
        }
        if self.artist.set_look(pet.look) || resized {
            self.rendered.clear();
            self.shown = None;
        }
    }

    fn draw(&mut self, v: &PetView) {
        let Some(surface) = &mut self.surface else { return };
        let side = surface.width;
        let key = (v.frame, v.mirrored);
        let at = (v.x - side / 2, v.y - side / 2);
        if self.shown != Some(key) {
            if let Some(i) = self.rendered.iter().position(|r| r.0 == key) {
                let hit = self.rendered.remove(i);
                self.rendered.push(hit);
            } else {
                if self.rendered.len() >= KEEP {
                    self.rendered.remove(0);
                }
                self.rendered.push((key, render(&mut self.artist, v.frame as usize, v.mirrored, self.size, side)));
            }
            surface.pixels().copy_from_slice(&self.rendered.last().unwrap().1);
            let (to, size, from) = (POINT { x: at.0, y: at.1 }, SIZE { cx: side, cy: side }, POINT { x: 0, y: 0 });
            let blend =
                BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            unsafe { UpdateLayeredWindow(self.hwnd, null_mut(), &to, &size, surface.dc, &from, 0, &blend, ULW_ALPHA) };
            self.shown = Some(key);
        } else if at != self.at {
            unsafe { SetWindowPos(self.hwnd, null_mut(), at.0, at.1, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) };
        }
        self.at = at;
        self.show(true);
        if v.interactive != self.interactive {
            self.interactive = v.interactive;
            unsafe {
                let style = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE);
                let through = WS_EX_TRANSPARENT as isize;
                SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, if v.interactive { style & !through } else { style | through });
            }
        }
    }

    fn show(&mut self, on: bool) {
        if on != self.visible {
            self.visible = on;
            unsafe { ShowWindow(self.hwnd, if on { SW_SHOWNOACTIVATE } else { SW_HIDE }) };
        }
    }
}

struct App {
    settings: Settings,
    /// When they were changed, if they have not been saved since
    unsaved: Option<f64>,
    world: World,
    windows: Vec<PetWindow>,
    settings_window: Option<SettingsWindow>,
    main: HWND,
    /// Pixels in a point
    scale: f64,
    last: f64,
    interval: u32,
    snapshot: Option<(String, f64)>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
    static TASKBAR_CREATED: Cell<u32> = const { Cell::new(0) };
}

/// Does nothing when called from inside another call: some functions of Windows call the
/// window procedure before they return
fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

const RUN_KEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
fn starts_at_login() -> bool {
    unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN_KEY, w!("PetCursor"), RRF_RT_REG_SZ, null_mut(), null_mut(), null_mut()) == 0 }
}
fn set_start_at_login(on: bool) {
    unsafe {
        if !on {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN_KEY, w!("PetCursor"));
        } else if let Ok(path) = std::env::current_exe() {
            let value = wide(&format!("\"{}\"", path.display()));
            RegSetKeyValueW(HKEY_CURRENT_USER, RUN_KEY, w!("PetCursor"), REG_SZ, value.as_ptr() as _, value.len() as u32 * 2);
        }
    }
}

unsafe extern "system" fn add_screen(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(monitor, &mut info) != 0 {
        let parts = |r: RECT| [r.left as f64, r.top as f64, (r.right - r.left) as f64, (r.bottom - r.top) as f64];
        let (a, b) = (parts(info.rcMonitor), parts(info.rcWork));
        let screen = [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]];
        let list = &mut *(list as *mut Vec<[f64; 8]>);
        // The main screen first
        list.insert(if info.dwFlags & 1 != 0 { 0 } else { list.len() }, screen);
    }
    1
}
fn screens() -> Vec<[f64; 8]> {
    let mut list = Vec::new();
    unsafe { EnumDisplayMonitors(null_mut(), null(), Some(add_screen), &mut list as *mut _ as LPARAM) };
    list
}

impl App {
    /// After every change of the settings
    fn changed(&mut self) {
        self.unsaved = Some(seconds());
        self.apply();
        self.refresh();
    }

    fn apply(&mut self) {
        self.world.configure(&self.settings.for_brain(self.scale), self.settings.distance as f64 * self.scale);
        let mut count = 0;
        for (n, (_, pet)) in self.settings.visible().enumerate() {
            if n == self.windows.len() {
                self.windows.push(PetWindow::new(pet));
            }
            self.windows[n].set_pet(pet, self.scale);
            count += 1;
        }
        self.windows[count..].iter_mut().for_each(|w| w.show(false));
        self.set_interval(FAST);
    }

    fn refresh(&mut self) {
        if let Some(w) = &mut self.settings_window {
            w.refresh(&self.settings, starts_at_login());
        }
    }

    fn save_now(&mut self) {
        if self.unsaved.take().is_some() {
            // Without a console there is nobody to tell. The pets go on with the settings.
            let _ = self.settings.save();
        }
    }

    fn open_settings(&mut self) {
        let scale = self.scale;
        let window = self.settings_window.get_or_insert_with(|| SettingsWindow::new(scale));
        window.refresh(&self.settings, starts_at_login());
        window.open();
    }

    fn set_interval(&mut self, milliseconds: u32) {
        if milliseconds != self.interval {
            self.interval = milliseconds;
            unsafe { SetTimer(self.main, 1, milliseconds, None) };
        }
    }

    fn tick(&mut self) {
        let now = seconds();
        let dt = now - self.last;
        self.last = now;
        let mut p = POINT { x: 0, y: 0 };
        // It fails on the lock screen
        if unsafe { GetCursorPos(&mut p) } == 0 {
            return;
        }
        let down = unsafe {
            let button = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
            GetAsyncKeyState(button as i32) < 0
        };
        let step = self.world.step(dt, p.x as f64, p.y as f64, down);
        for (window, view) in self.windows.iter_mut().zip(&step.pets) {
            window.draw(view);
        }
        // A slider changes the settings many times in a row
        if self.unsaved.is_some_and(|t| now - t >= 1.) {
            self.save_now();
        }
        self.set_interval(if step.all_asleep { SLOW } else { FAST });
    }
}

fn tray_icon(hwnd: HWND, action: u32) {
    unsafe {
        let mut data: NOTIFYICONDATAW = zeroed();
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = hwnd;
        data.uID = 1;
        data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        data.uCallbackMessage = TRAY;
        data.hIcon = program_icon();
        for (to, from) in data.szTip.iter_mut().zip(wide("PetCursor")) {
            *to = from;
        }
        Shell_NotifyIconW(action, &data);
    }
}
fn program_icon() -> HICON {
    unsafe {
        let icon = LoadIconW(GetModuleHandleW(null()), 1 as PCWSTR);
        if icon.is_null() {
            LoadIconW(null_mut(), IDI_APPLICATION)
        } else {
            icon
        }
    }
}

fn show_menu(hwnd: HWND) {
    const SETTINGS: usize = 10;
    const LOGIN: usize = 11;
    const QUIT: usize = 12;
    let Some(pets) = with_app(|a| a.settings.pets.clone()) else { return };
    let chosen = unsafe {
        let menu = CreatePopupMenu();
        let add = |id: usize, title: &str, on: bool| {
            // A single & would underline the next letter
            let title = wide(&title.replace('&', "&&"));
            AppendMenuW(menu, MF_STRING | if on { MF_CHECKED } else { 0 }, id, title.as_ptr());
        };
        let separator = || AppendMenuW(menu, MF_SEPARATOR, 0, null());
        for (i, p) in pets.iter().enumerate() {
            add(i + 1, &p.name, p.shown);
        }
        if !pets.is_empty() {
            separator();
        }
        add(SETTINGS, "Settings…", false);
        add(LOGIN, "Start at login", starts_at_login());
        separator();
        add(QUIT, "Quit", false);
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        // Otherwise the menu would not close with a click somewhere else
        SetForegroundWindow(hwnd);
        let chosen = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, p.x, p.y, 0, hwnd, null());
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(menu);
        chosen as usize
    };
    match chosen {
        SETTINGS => {
            with_app(|a| a.open_settings());
        }
        LOGIN => {
            set_start_at_login(!starts_at_login());
            with_app(|a| a.refresh());
        }
        QUIT => unsafe {
            DestroyWindow(hwnd);
        },
        n if n > 0 => {
            with_app(|a| {
                if let Some(p) = a.settings.pets.get_mut(n - 1) {
                    p.shown = !p.shown;
                    a.changed();
                }
            });
        }
        _ => {}
    }
}

/// PETCURSOR_SNAPSHOT=name: after 4 seconds this works the settings window like a user
/// would, saves pictures to name-0.bmp, name-settings.bmp and so on, and quits. CI runs
/// it. It only works with PETCURSOR_CONFIG, a folder for its settings, so that it never
/// touches yours.
fn rehearse() {
    with_app(|a| a.open_settings());
    let hwnd = with_app(|a| a.settings_window.as_ref().unwrap().hwnd()).unwrap();
    let pets = || with_app(|a| a.settings.pets.clone()).unwrap();
    let before = pets().len();
    window::click(hwnd, window::REMOVE);
    assert_eq!(pets().len(), before - 1, "remove a pet");
    window::click(hwnd, window::ADD);
    assert_eq!(pets().len(), before, "add a pet");
    window::choose(hwnd, Field::Preset, 8);
    window::choose(hwnd, Field::Place, 1);
    window::slide(hwnd, Field::Size, 140);
    window::write(hwnd, Field::Name, "Rex");
    let pet = pets().pop().unwrap();
    assert_eq!((pet.look, pet.size), (petcursor_art::PRESETS[8].1, 140), "change a pet");
    assert_eq!(pet.name, "Rex", "name a pet");
    assert_ne!(pet.place, petcursor_brain::Place::Around, "move a pet");
    let name = with_app(|a| {
        a.tick();
        a.save_now();
        assert_eq!(Settings::load(), a.settings, "save the settings");
        let (name, _) = a.snapshot.take().unwrap();
        for (i, w) in a.windows.iter_mut().filter(|w| w.visible).enumerate() {
            w.surface.as_mut().unwrap().save(&format!("{name}-{i}.bmp"));
        }
        name
    })
    .unwrap();
    const RENDER_FULL_CONTENT: u32 = 2;
    unsafe {
        let mut r: RECT = zeroed();
        GetWindowRect(hwnd, &mut r);
        let mut picture = Surface::new(r.right - r.left, r.bottom - r.top).unwrap();
        UpdateWindow(hwnd);
        windows_sys::Win32::Storage::Xps::PrintWindow(hwnd, picture.dc, RENDER_FULL_CONTENT);
        picture.save(&format!("{name}-settings.bmp"));
    }
    unsafe { PostQuitMessage(0) };
}

unsafe extern "system" fn procedure(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_TIMER => {
            with_app(|a| a.tick());
            let due = |a: &mut App| a.snapshot.as_ref().is_some_and(|s| seconds() - s.1 >= 4.);
            if with_app(due) == Some(true) {
                rehearse();
            }
            0
        }
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_LBUTTONDOWN => {
            let mut p = POINT { x: 0, y: 0 };
            GetCursorPos(&mut p);
            with_app(|a| {
                if let Some(i) = a.windows.iter().position(|c| c.hwnd == hwnd) {
                    a.world.press(i, p.x as f64, p.y as f64);
                    a.set_interval(FAST);
                }
            });
            0
        }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => {
            with_app(|a| a.world.set_screens(&screens()));
            DefWindowProcW(hwnd, message, w, l)
        }
        TRAY => {
            match l as u32 & 0xffff {
                WM_RBUTTONUP => show_menu(hwnd),
                WM_LBUTTONUP => {
                    with_app(|a| a.open_settings());
                }
                _ => {}
            }
            0
        }
        WM_ENDSESSION => {
            with_app(|a| a.save_now());
            0
        }
        WM_DESTROY => {
            if with_app(|a| a.main) == Some(hwnd) {
                with_app(|a| a.save_now());
                tray_icon(hwnd, NIM_DELETE);
                PostQuitMessage(0);
            }
            0
        }
        // The taskbar was restarted, and lost its icons
        _ if message != 0 && message == TASKBAR_CREATED.get() => {
            tray_icon(hwnd, NIM_ADD);
            0
        }
        _ => DefWindowProcW(hwnd, message, w, l),
    }
}

pub fn run() {
    unsafe {
        let _only_one = CreateMutexW(null(), 1, w!("PetCursor"));
        if GetLastError() == ERROR_ALREADY_EXISTS {
            return;
        }
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(null());
        let mut class: WNDCLASSW = zeroed();
        class.lpfnWndProc = Some(procedure);
        class.hInstance = instance;
        class.lpszClassName = w!("PetCursor");
        class.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        RegisterClassW(&class);
        // Never shown. It gets the timer, the tray icon and the news about screens.
        let main = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            w!("PetCursor"),
            w!("PetCursor"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        TASKBAR_CREATED.set(RegisterWindowMessageW(w!("TaskbarCreated")));
        let mut world = World::new(GetTickCount64());
        world.set_screens(&screens());
        let mut app = App {
            settings: Settings::load(),
            unsaved: None,
            world,
            windows: Vec::new(),
            settings_window: None,
            main,
            scale: GetDpiForSystem().max(96) as f64 / 96.,
            last: seconds(),
            interval: 0,
            snapshot: snapshot_name().map(|name| (name, seconds())),
        };
        app.apply();
        // Without pets there would be nothing to see
        let empty = app.settings.visible().next().is_none();
        APP.with(|a| *a.borrow_mut() = Some(app));
        if empty {
            with_app(|a| a.open_settings());
        }
        tray_icon(main, NIM_ADD);
        let mut message: MSG = zeroed();
        while GetMessageW(&mut message, null_mut(), 0, 0) > 0 {
            // The Tab key in the settings window
            let settings = with_app(|a| a.settings_window.as_ref().map(|w| w.hwnd())).flatten();
            if settings.is_some_and(|w| IsDialogMessageW(w, &message) != 0) {
                continue;
            }
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

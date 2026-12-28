// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings window, with a control for every entry of `FIELDS`
use super::*;
use windows_sys::Win32::UI::Controls::{Dialogs::*, *};

const WIDTH: f64 = 676.;
const MARGIN: f64 = 18.;
const ROW: f64 = 32.;
/// The left column, with the preview
const LEFT: f64 = 208.;
const LABEL: f64 = 146.;
const TOP: f64 = MARGIN + 42.;
const HEIGHT: f64 = TOP + ROW * FIELDS.len() as f64 + MARGIN;
/// Behind the preview, 0xRRGGBB
const SKY: u32 = 0x94b3d1;

const TABS: usize = 200;
pub const ADD: usize = 201;
pub const REMOVE: usize = 202;
const LOGIN: usize = 203;
/// Followed by one for each field
const FIRST_FIELD: usize = 100;
const PREVIEW_TIMER: usize = 2;
// These two are missing in windows-sys
const SS_RIGHT: u32 = 2;
const TBM_GETPOS: u32 = WM_USER;

fn id_of(field: Field) -> usize {
    FIRST_FIELD + FIELDS.iter().position(|f| f.0 == field).unwrap()
}
fn field_of(id: usize) -> Option<Field> {
    FIELDS.get(id.checked_sub(FIRST_FIELD)?).map(|f| f.0)
}
fn colorref(c: [u8; 3]) -> u32 {
    c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16
}

pub struct SettingsWindow {
    hwnd: HWND,
    scale: f64,
    /// The numbers next to the sliders
    numbers: Vec<(Field, HWND)>,
    preview: Option<Surface>,
    artist: Artist,
    ticks: usize,
    /// How many tabs there are
    tabs: usize,
    empty: bool,
    pub selected: usize,
}

impl SettingsWindow {
    pub fn new(scale: f64) -> SettingsWindow {
        unsafe {
            let classes = INITCOMMONCONTROLSEX {
                dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
                dwICC: ICC_TAB_CLASSES | ICC_BAR_CLASSES | ICC_STANDARD_CLASSES,
            };
            InitCommonControlsEx(&classes);
            let instance = GetModuleHandleW(null());
            let mut class: WNDCLASSW = zeroed();
            class.lpfnWndProc = Some(procedure);
            class.hInstance = instance;
            class.lpszClassName = w!("PetCursorSettings");
            class.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
            class.hIcon = program_icon();
            class.hbrBackground = (COLOR_3DFACE + 1) as _;
            RegisterClassW(&class);

            let px = |v: f64| (v * scale).round() as i32;
            let dpi = (96. * scale) as u32;
            let style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
            let mut r = RECT { left: 0, top: 0, right: px(WIDTH), bottom: px(HEIGHT) };
            AdjustWindowRectExForDpi(&mut r, style, 0, 0, dpi);
            let (w, h) = (r.right - r.left, r.bottom - r.top);
            let mut area: RECT = zeroed();
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut _ as _, 0);
            let x = area.left + ((area.right - area.left - w) / 2).max(0);
            let y = area.top + ((area.bottom - area.top - h) / 2).max(0);
            let hwnd = CreateWindowExW(
                0,
                w!("PetCursorSettings"),
                w!("PetCursor Settings"),
                style,
                x,
                y,
                w,
                h,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );

            let mut metrics: NONCLIENTMETRICSW = zeroed();
            metrics.cbSize = size_of::<NONCLIENTMETRICSW>() as u32;
            SystemParametersInfoForDpi(SPI_GETNONCLIENTMETRICS, metrics.cbSize, &mut metrics as *mut _ as _, 0, dpi);
            let font = CreateFontIndirectW(&metrics.lfMessageFont);

            let add = |class: PCWSTR, title: &str, style: u32, id: usize, x: f64, y: f64, w: f64, h: f64| {
                let c = CreateWindowExW(
                    0,
                    class,
                    wide(title).as_ptr(),
                    WS_CHILD | WS_VISIBLE | style,
                    px(x),
                    px(y),
                    px(w),
                    px(h),
                    hwnd,
                    id as _,
                    instance,
                    null(),
                );
                SendMessageW(c, WM_SETFONT, font as usize, 1);
                c
            };
            let (button, label) = (w!("BUTTON"), w!("STATIC"));
            add(WC_TABCONTROLW, "", WS_TABSTOP | TCS_FOCUSNEVER, TABS, MARGIN, MARGIN, WIDTH - MARGIN * 2., 28.);
            add(button, "Add a pet", WS_TABSTOP, ADD, MARGIN, TOP + LEFT + 12., LEFT, 28.);
            add(button, "Remove this pet", WS_TABSTOP, REMOVE, MARGIN, TOP + LEFT + 46., LEFT, 28.);
            add(button, "Start at login", WS_TABSTOP | BS_AUTOCHECKBOX as u32, LOGIN, MARGIN, HEIGHT - MARGIN - 24., LEFT, 24.);

            let mut numbers = Vec::new();
            let left = MARGIN + LEFT + 20.;
            for (i, (field, title)) in FIELDS.iter().enumerate() {
                let y = TOP + ROW * i as f64;
                add(label, title, SS_RIGHT, 0, left, y + 5., LABEL, 20.);
                let (id, x) = (FIRST_FIELD + i, left + LABEL + 12.);
                let wide_ = WIDTH - MARGIN - x;
                match field.control() {
                    Control::Text => {
                        let edit = CreateWindowExW(
                            WS_EX_CLIENTEDGE,
                            w!("EDIT"),
                            null(),
                            WS_CHILD | WS_VISIBLE | WS_TABSTOP | ES_AUTOHSCROLL as u32,
                            px(x),
                            px(y + 1.),
                            px(wide_),
                            px(25.),
                            hwnd,
                            id as _,
                            instance,
                            null(),
                        );
                        SendMessageW(edit, WM_SETFONT, font as usize, 1);
                        SendMessageW(edit, EM_SETLIMITTEXT, 24, 0);
                    }
                    Control::Check => {
                        add(button, "", WS_TABSTOP | BS_AUTOCHECKBOX as u32, id, x, y + 2., 24., 24.);
                    }
                    Control::Choice(titles) => {
                        // The height includes the open list
                        let list = add(w!("COMBOBOX"), "", WS_TABSTOP | WS_VSCROLL | CBS_DROPDOWNLIST as u32, id, x, y + 1., wide_, 300.);
                        for t in titles {
                            SendMessageW(list, CB_ADDSTRING, 0, wide(t).as_ptr() as LPARAM);
                        }
                    }
                    Control::Color => {
                        add(button, title, WS_TABSTOP | BS_OWNERDRAW as u32, id, x, y + 2., 54., 24.);
                    }
                    Control::Slider(from, to) => {
                        let bar = add(TRACKBAR_CLASSW, "", WS_TABSTOP | TBS_NOTICKS, id, x - 6., y + 2., wide_ - 34., 26.);
                        SendMessageW(bar, TBM_SETRANGEMIN, 0, from as LPARAM);
                        SendMessageW(bar, TBM_SETRANGEMAX, 1, to as LPARAM);
                        SendMessageW(bar, TBM_SETPAGESIZE, 0, 8);
                        numbers.push((*field, add(label, "", SS_RIGHT, 0, x + wide_ - 38., y + 5., 38., 20.)));
                    }
                }
            }
            SetTimer(hwnd, PREVIEW_TIMER, PREVIEW_TICK, None);
            SettingsWindow {
                hwnd,
                scale,
                numbers,
                preview: Surface::new(px(LEFT), px(LEFT)),
                artist: Artist::new(petcursor_art::PRESETS[0].1, 2),
                ticks: 0,
                tabs: 0,
                empty: false,
                selected: 0,
            }
        }
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn open(&self) {
        unsafe {
            ShowWindow(self.hwnd, SW_SHOWNORMAL);
            SetForegroundWindow(self.hwnd);
        }
    }

    fn send(&self, id: usize, message: u32, w: usize, l: isize) -> isize {
        unsafe { SendMessageW(GetDlgItem(self.hwnd, id as i32), message, w, l) }
    }

    /// Shows the settings of the selected pet
    pub fn refresh(&mut self, s: &Settings, login: bool) {
        self.selected = self.selected.min(s.pets.len().saturating_sub(1));
        while self.tabs > s.pets.len() {
            self.tabs -= 1;
            self.send(TABS, TCM_DELETEITEM, self.tabs, 0);
        }
        for (i, p) in s.pets.iter().enumerate() {
            let mut text = wide(&p.name.replace('&', "&&"));
            let mut item: TCITEMW = unsafe { zeroed() };
            item.mask = TCIF_TEXT;
            item.pszText = text.as_mut_ptr();
            let new = i == self.tabs;
            self.send(TABS, if new { TCM_INSERTITEMW } else { TCM_SETITEMW }, i, &item as *const _ as isize);
            self.tabs += new as usize;
        }
        self.send(TABS, TCM_SETCURSEL, self.selected, 0);
        let enable = |id: usize, on: bool| unsafe {
            EnableWindow(GetDlgItem(self.hwnd, id as i32), on as BOOL);
        };
        enable(ADD, s.can_add());
        enable(REMOVE, !s.pets.is_empty());
        self.send(LOGIN, BM_SETCHECK, login as usize, 0);
        for (field, _) in FIELDS {
            let id = id_of(field);
            enable(id, field.enabled(s, self.selected));
            match field.get(s, self.selected) {
                Some(Value::Text(t)) => unsafe {
                    // Not while the user is typing
                    let edit = GetDlgItem(self.hwnd, id as i32);
                    if GetFocus() != edit {
                        SetWindowTextW(edit, wide(&t).as_ptr());
                    }
                },
                Some(Value::Check(on)) => {
                    self.send(id, BM_SETCHECK, on as usize, 0);
                }
                Some(Value::Choice(i)) => {
                    self.send(id, CB_SETCURSEL, i.unwrap_or(usize::MAX), 0);
                }
                Some(Value::Color(_)) => unsafe {
                    InvalidateRect(GetDlgItem(self.hwnd, id as i32), null(), 0);
                },
                Some(Value::Slider(n)) => {
                    self.send(id, TBM_SETPOS, 1, n as isize);
                    if let Some(number) = self.numbers.iter().find(|x| x.0 == field) {
                        unsafe { SetWindowTextW(number.1, wide(&n.to_string()).as_ptr()) };
                    }
                }
                None => {}
            }
        }
        self.empty = s.pets.is_empty();
        if let Some(p) = s.pets.get(self.selected) {
            self.artist.set_look(p.look);
        }
        self.draw_preview();
    }

    fn draw_preview(&mut self) {
        let Some(surface) = &mut self.preview else { return };
        let side = surface.width;
        let mut picture = vec![0; (side * side) as usize];
        if !self.empty {
            picture = render(&mut self.artist, preview_frame(self.ticks), false, 176. * self.scale, side);
        }
        for (to, p) in surface.pixels().iter_mut().zip(picture) {
            let rest = 255 - (p >> 24);
            let mix = |shift: u32| ((p >> shift & 255) + (SKY >> shift & 255) * rest / 255).min(255) << shift;
            *to = 0xff000000 | mix(16) | mix(8) | mix(0);
        }
        let r = self.preview_rect();
        unsafe { InvalidateRect(self.hwnd, &r, 0) };
    }

    fn preview_rect(&self) -> RECT {
        let px = |v: f64| (v * self.scale).round() as i32;
        RECT { left: px(MARGIN), top: px(TOP), right: px(MARGIN) + px(LEFT), bottom: px(TOP) + px(LEFT) }
    }

    fn paint(&self, dc: HDC) {
        if let Some(s) = &self.preview {
            let r = self.preview_rect();
            unsafe { BitBlt(dc, r.left, r.top, s.width, s.height, s.dc, 0, 0, SRCCOPY) };
        }
    }

    /// What the user has set
    fn value_of(&self, field: Field) -> Option<Value> {
        let id = id_of(field);
        Some(match field.control() {
            Control::Text => {
                let mut text = [0u16; 64];
                let n = unsafe { GetWindowTextW(GetDlgItem(self.hwnd, id as i32), text.as_mut_ptr(), 64) };
                Value::Text(String::from_utf16_lossy(&text[..n as usize]))
            }
            Control::Check => Value::Check(self.send(id, BM_GETCHECK, 0, 0) == 1),
            Control::Choice(_) => Value::Choice(usize::try_from(self.send(id, CB_GETCURSEL, 0, 0)).ok()),
            Control::Slider(..) => Value::Slider(self.send(id, TBM_GETPOS, 0, 0) as u32),
            Control::Color => return None,
        })
    }
}

fn change(field: Field, value: impl FnOnce(&SettingsWindow) -> Option<Value>) {
    with_app(|a| {
        let Some(w) = &a.settings_window else { return };
        let Some(value) = value(w) else { return };
        let before = a.settings.clone();
        field.set(&mut a.settings, w.selected, value);
        if a.settings != before {
            a.changed();
        }
    });
}

/// Asks for a color, with the current one to start from
fn pick_color(hwnd: HWND, field: Field) {
    thread_local! {
        static CUSTOM: RefCell<[u32; 16]> = const { RefCell::new([0xffffff; 16]) };
    }
    let current = with_app(|a| field.get(&a.settings, a.settings_window.as_ref()?.selected)).flatten();
    let Some(Value::Color(color)) = current else { return };
    let mut custom = CUSTOM.with(|c| *c.borrow());
    let chosen = unsafe {
        let mut dialog: CHOOSECOLORW = zeroed();
        dialog.lStructSize = size_of::<CHOOSECOLORW>() as u32;
        dialog.hwndOwner = hwnd;
        dialog.rgbResult = colorref(color);
        dialog.lpCustColors = custom.as_mut_ptr();
        dialog.Flags = CC_RGBINIT | CC_FULLOPEN;
        (ChooseColorW(&mut dialog) != 0).then_some(dialog.rgbResult)
    };
    CUSTOM.with(|c| *c.borrow_mut() = custom);
    if let Some(c) = chosen {
        change(field, |_| Some(Value::Color([c as u8, (c >> 8) as u8, (c >> 16) as u8])));
    }
}

fn draw_color(item: &DRAWITEMSTRUCT) {
    let Some(field) = field_of(item.CtlID as usize) else { return };
    let Some(color) = with_app(|a| field.get(&a.settings, a.settings_window.as_ref()?.selected)) else {
        // Busy; draw it a little later
        unsafe { InvalidateRect(item.hwndItem, null(), 0) };
        return;
    };
    unsafe {
        let mut r = item.rcItem;
        FillRect(item.hDC, &r, GetSysColorBrush(if item.itemState & ODS_FOCUS != 0 { COLOR_HIGHLIGHT } else { COLOR_BTNSHADOW }));
        InflateRect(&mut r, -1, -1);
        FillRect(item.hDC, &r, GetSysColorBrush(COLOR_WINDOW));
        InflateRect(&mut r, -2, -2);
        if let (Some(Value::Color(c)), 0) = (color, item.itemState & ODS_DISABLED) {
            let brush = CreateSolidBrush(colorref(c));
            FillRect(item.hDC, &r, brush);
            DeleteObject(brush as _);
        } else {
            FillRect(item.hDC, &r, GetSysColorBrush(COLOR_3DFACE));
        }
    }
}

unsafe extern "system" fn procedure(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        WM_COMMAND => {
            let (id, code) = (w & 0xffff, (w >> 16) as u32);
            match (id, field_of(id).map(|f| (f, f.control()))) {
                (_, Some((field, Control::Text))) if code == EN_CHANGE => change(field, |w| w.value_of(field)),
                (_, Some((field, Control::Check))) if code == BN_CLICKED => change(field, |w| w.value_of(field)),
                (_, Some((field, Control::Choice(_)))) if code == CBN_SELCHANGE => change(field, |w| w.value_of(field)),
                (_, Some((field, Control::Color))) if code == BN_CLICKED => pick_color(hwnd, field),
                (ADD, _) => {
                    with_app(|a| {
                        let new = a.settings.add();
                        if let Some(w) = &mut a.settings_window {
                            w.selected = new;
                        }
                        a.changed();
                    });
                }
                (REMOVE, _) => {
                    with_app(|a| {
                        let Some(w) = &a.settings_window else { return };
                        if w.selected < a.settings.pets.len() {
                            a.settings.pets.remove(w.selected);
                            a.changed();
                        }
                    });
                }
                (LOGIN, _) => {
                    set_start_at_login(!starts_at_login());
                    with_app(|a| a.refresh());
                }
                // The Escape key
                (2, _) => {
                    ShowWindow(hwnd, SW_HIDE);
                }
                _ => {}
            }
            0
        }
        WM_HSCROLL => {
            if let Some(field) = field_of(GetDlgCtrlID(l as HWND) as usize) {
                change(field, |w| w.value_of(field));
            }
            0
        }
        WM_NOTIFY => {
            let header = &*(l as *const NMHDR);
            if header.idFrom == TABS && header.code == TCN_SELCHANGE {
                let i = SendMessageW(header.hwndFrom, TCM_GETCURSEL, 0, 0);
                // The name of the other pet must go, even if it was being typed
                SetFocus(hwnd);
                with_app(|a| {
                    if let Some(w) = &mut a.settings_window {
                        w.selected = i.max(0) as usize;
                    }
                    a.refresh();
                });
            }
            0
        }
        WM_DRAWITEM => {
            draw_color(&*(l as *const DRAWITEMSTRUCT));
            1
        }
        WM_TIMER => {
            if IsWindowVisible(hwnd) != 0 {
                with_app(|a| {
                    if let Some(w) = &mut a.settings_window {
                        w.ticks += 1;
                        w.draw_preview();
                    }
                });
            }
            0
        }
        WM_PAINT => {
            let mut paint: PAINTSTRUCT = zeroed();
            let dc = BeginPaint(hwnd, &mut paint);
            let painted = with_app(|a| {
                if let Some(w) = &a.settings_window {
                    w.paint(dc);
                }
            });
            EndPaint(hwnd, &paint);
            if painted.is_none() {
                InvalidateRect(hwnd, null(), 0);
            }
            0
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            with_app(|a| a.save_now());
            0
        }
        _ => DefWindowProcW(hwnd, message, w, l),
    }
}

// ---- what a user does, for the rehearsal ----

pub fn click(hwnd: HWND, id: usize) {
    unsafe { SendMessageW(GetDlgItem(hwnd, id as i32), BM_CLICK, 0, 0) };
}
pub fn choose(hwnd: HWND, field: Field, index: usize) {
    let id = id_of(field);
    unsafe {
        let list = GetDlgItem(hwnd, id as i32);
        SendMessageW(list, CB_SETCURSEL, index, 0);
        SendMessageW(hwnd, WM_COMMAND, id | (CBN_SELCHANGE as usize) << 16, list as LPARAM);
    }
}
pub fn slide(hwnd: HWND, field: Field, value: isize) {
    unsafe {
        let bar = GetDlgItem(hwnd, id_of(field) as i32);
        SendMessageW(bar, TBM_SETPOS, 1, value);
        SendMessageW(hwnd, WM_HSCROLL, 0, bar as LPARAM);
    }
}
pub fn write(hwnd: HWND, field: Field, text: &str) {
    unsafe { SetWindowTextW(GetDlgItem(hwnd, id_of(field) as i32), wide(text).as_ptr()) };
}

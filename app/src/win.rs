// SPDX-License-Identifier: GPL-3.0-or-later
//! Vỏ Windows: mỗi mèo một cửa sổ trong suốt, luôn nổi, click xuyên qua trừ đúng thân mèo.
use crate::{CACH, CO, HINH, KHUNG};
use meo_nao::{neo_va_co, ten, Hien, Nha};
use std::{cell::RefCell, mem::zeroed, ptr::{null, null_mut}};
use windows_sys::{core::*, Win32::{Foundation::*, Graphics::{Gdi::*, GdiPlus::*}, System::{LibraryLoader::*, Registry::*, SystemInformation::*, Threading::*},
    UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*}}};

const TRAY: u32 = WM_APP + 1;
const NHO: usize = 24; // số hình đã dựng giữ lại cho mỗi mèo
fn w(s: &str) -> Vec<u16> { s.encode_utf16().chain([0]).collect() }

struct CuaSo { hwnd: HWND, dc: HDC, bmp: HBITMAP, bits: *mut u32, side: i32, shown: u32, pos: (i32, i32), bam: bool, hien: bool, kho: Vec<(u32, Vec<u32>)> }
struct App { nha: Nha, cs: [CuaSo; 2], main: HWND, on: [bool; 2], co: u32, ti_le: f64, truoc: f64, nhip: u32, chup: Option<(String, f64)> }
thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) }; static TASKBAR: RefCell<u32> = const { RefCell::new(0) }; }

fn doc(ten: &str, mac_dinh: u32) -> u32 { unsafe {
    let (mut v, mut n) = (0u32, 4u32);
    if RegGetValueW(HKEY_CURRENT_USER, w("Software\\Meo").as_ptr(), w(ten).as_ptr(), RRF_RT_REG_DWORD, null_mut(), &mut v as *mut u32 as _, &mut n) == 0 { v } else { mac_dinh }
} }
fn ghi(ten: &str, v: u32) { unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, w("Software\\Meo").as_ptr(), w(ten).as_ptr(), REG_DWORD, &v as *const u32 as _, 4); } }
const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
fn tu_mo() -> bool { unsafe { RegGetValueW(HKEY_CURRENT_USER, w(RUN).as_ptr(), w("Meo").as_ptr(), RRF_RT_REG_SZ, null_mut(), null_mut(), null_mut()) == 0 } }
fn dat_tu_mo(on: bool) { unsafe {
    if !on { RegDeleteKeyValueW(HKEY_CURRENT_USER, w(RUN).as_ptr(), w("Meo").as_ptr()); return }
    if let Result::Ok(p) = std::env::current_exe() { let v = w(&format!("\"{}\"", p.display())); RegSetKeyValueW(HKEY_CURRENT_USER, w(RUN).as_ptr(), w("Meo").as_ptr(), REG_SZ, v.as_ptr() as _, v.len() as u32 * 2); }
} }

unsafe extern "system" fn gom(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
    let mut i: MONITORINFO = zeroed(); i.cbSize = size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(m, &mut i) != 0 {
        let f = |r: RECT| [r.left as f64, r.top as f64, (r.right - r.left) as f64, (r.bottom - r.top) as f64];
        let (a, b) = (f(i.rcMonitor), f(i.rcWork)); let v = &mut *(l as *mut Vec<[f64; 8]>); let x = [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]];
        if i.dwFlags & 1 != 0 { v.insert(0, x) } else { v.push(x) }
    }
    1
}
fn man_hinh() -> Vec<[f64; 8]> { let mut v = Vec::new(); unsafe { EnumDisplayMonitors(null_mut(), null(), Some(gom), &mut v as *mut _ as LPARAM); } v }

/// Giải nén PNG bằng GDI+ của Windows, ra điểm ảnh BGRA đã nhân alpha
fn giai_nen(png: &[u8]) -> Option<(Vec<u32>, i32, i32)> { unsafe {
    let st = SHCreateMemStream(png.as_ptr(), png.len() as u32); if st.is_null() { return None }
    let mut b: *mut GpBitmap = null_mut(); let mut ra = None;
    if GdipCreateBitmapFromStream(st, &mut b) == 0 && !b.is_null() {
        let (mut rw, mut rh) = (0, 0); GdipGetImageWidth(b as _, &mut rw); GdipGetImageHeight(b as _, &mut rh);
        let rc = Rect { X: 0, Y: 0, Width: rw as i32, Height: rh as i32 }; let mut d: BitmapData = zeroed(); const PARGB32: i32 = 0xE200B;
        if GdipBitmapLockBits(b, &rc, ImageLockModeRead as u32, PARGB32, &mut d) == 0 {
            let mut v = Vec::with_capacity((rw * rh) as usize);
            for y in 0..rh as isize { v.extend_from_slice(std::slice::from_raw_parts((d.Scan0 as *const u8).offset(y * d.Stride as isize) as *const u32, rw as usize)) }
            GdipBitmapUnlockBits(b, &mut d); ra = Some((v, rw as i32, rh as i32));
        }
        GdipDisposeImage(b as _);
    }
    // IUnknown::Release là ô thứ ba trong bảng hàm
    let vt = *(st as *const *const unsafe extern "system" fn(*mut core::ffi::c_void) -> u32); (*vt.add(2))(st as _);
    ra
} }

/// Dựng hình vào khung vuông side x side, điểm ảnh BGRA đã nhân alpha
fn dung(meo: usize, hinh: usize, lat: bool, size: f64, side: i32) -> Vec<u32> {
    let mut out = vec![0u32; (side * side) as usize];
    let Some((buf, iw, ih)) = giai_nen(HINH[meo][hinh]) else { return out };
    let at = |x: i32, y: i32| -> [f32; 4] { if x < 0 || y < 0 || x >= iw || y >= ih { return [0.; 4] } let p = buf[(y * iw + x) as usize]; [(p >> 16 & 255) as f32, (p >> 8 & 255) as f32, (p & 255) as f32, (p >> 24) as f32] };
    let (neo, s) = neo_va_co(ten(hinh).0); let z = iw as f64 / (size * s); let c = side as f64 / 2.;
    const N: i32 = 3; // lấy mẫu 3x3 cho mỗi điểm để thu nhỏ không bị răng cưa
    for y in 0..side { for x in 0..side {
        let mut t = [0f32; 4];
        for k in 0..N * N {
            let px = x as f64 + ((k % N) as f64 + 0.5) / N as f64 - c; let py = y as f64 + ((k / N) as f64 + 0.5) / N as f64 - c - size * (neo - 0.5);
            let u = (if lat { -px } else { px }) * z + iw as f64 * 0.5 - 0.5; let v = py * z + ih as f64 * neo - 0.5;
            if u < -1. || v < -1. || u > iw as f64 || v > ih as f64 { continue }
            let (x0, y0) = (u.floor(), v.floor()); let (fx, fy) = ((u - x0) as f32, (v - y0) as f32); let (x0, y0) = (x0 as i32, y0 as i32);
            let (a, b, d, e) = (at(x0, y0), at(x0 + 1, y0), at(x0, y0 + 1), at(x0 + 1, y0 + 1));
            for q in 0..4 { t[q] += (a[q] * (1. - fx) + b[q] * fx) * (1. - fy) + (d[q] * (1. - fx) + e[q] * fx) * fy }
        }
        let g = |q: usize| (t[q] / (N * N) as f32 + 0.5) as u32;
        out[(y * side + x) as usize] = g(3) << 24 | g(0).min(g(3)) << 16 | g(1).min(g(3)) << 8 | g(2).min(g(3));
    } }
    out
}

impl CuaSo {
    unsafe fn moi(cls: *const u16, inst: HINSTANCE) -> CuaSo {
        let hwnd = CreateWindowExW(WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, cls, w("Mèo").as_ptr(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), inst, null());
        CuaSo { hwnd, dc: CreateCompatibleDC(null_mut()), bmp: null_mut(), bits: null_mut(), side: 0, shown: u32::MAX, pos: (i32::MIN, 0), bam: false, hien: false, kho: Vec::new() }
    }
    unsafe fn dat_co(&mut self, side: i32) {
        self.shown = u32::MAX; self.pos = (i32::MIN, 0); if side == self.side { return }
        let mut bi: BITMAPINFO = zeroed(); bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: side, biHeight: -side, biPlanes: 1, biBitCount: 32, ..zeroed() };
        let mut bits = null_mut(); let b = CreateDIBSection(self.dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0); if b.is_null() { return }
        SelectObject(self.dc, b as _); if !self.bmp.is_null() { DeleteObject(self.bmp as _); }
        self.bmp = b; self.bits = bits as _; self.side = side; self.kho.clear();
    }
    unsafe fn ve(&mut self, meo: usize, h: &Hien, size: f64) {
        if self.bits.is_null() { return }
        let key = h.hinh as u32 * 2 + h.lat as u32; let p = (h.x - self.side / 2, h.y - self.side / 2);
        if key != self.shown {
            if let Some(i) = self.kho.iter().position(|k| k.0 == key) { let k = self.kho.remove(i); self.kho.push(k) }
            else { if self.kho.len() >= NHO { self.kho.remove(0); } self.kho.push((key, dung(meo, h.hinh as usize, h.lat, size, self.side))) }
            let px = &self.kho.last().unwrap().1; std::ptr::copy_nonoverlapping(px.as_ptr(), self.bits, px.len());
            let (dst, sz, src) = (POINT { x: p.0, y: p.1 }, SIZE { cx: self.side, cy: self.side }, POINT { x: 0, y: 0 });
            let bl = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            UpdateLayeredWindow(self.hwnd, null_mut(), &dst, &sz, self.dc, &src, 0, &bl, ULW_ALPHA); self.shown = key; self.pos = p;
        } else if p != self.pos { SetWindowPos(self.hwnd, null_mut(), p.0, p.1, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE); self.pos = p }
        if !self.hien { ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); self.hien = true }
        if h.bam != self.bam {
            self.bam = h.bam; let e = GetWindowLongPtrW(self.hwnd, GWL_EXSTYLE); let t = WS_EX_TRANSPARENT as isize;
            SetWindowLongPtrW(self.hwnd, GWL_EXSTYLE, if h.bam { e & !t } else { e | t });
        }
    }
    unsafe fn an(&mut self) { if self.hien { ShowWindow(self.hwnd, SW_HIDE); self.hien = false } }
}

/// MEO_CHUP=ten: sau 4 giây ghi hình hai mèo ra ten-0.bmp, ten-1.bmp rồi thoát (CI dùng để kiểm hình)
fn chup(a: &App, f: &str) { for (i, c) in a.cs.iter().enumerate() { if c.bits.is_null() { continue }
    let n = (c.side * c.side) as usize; let px = unsafe { std::slice::from_raw_parts(c.bits, n) }; let mut o: Vec<u8> = b"BM".to_vec();
    for v in [54 + n as u32 * 4, 0, 54, 40, c.side as u32, (-c.side) as u32, 1 | 32 << 16, 0, n as u32 * 4, 0, 0, 0, 0] { o.extend(v.to_le_bytes()) }
    for p in px { o.extend(p.to_le_bytes()) } let _ = std::fs::write(format!("{f}-{i}.bmp"), o);
} }
fn gio() -> f64 { unsafe { GetTickCount64() as f64 / 1000. } }
impl App {
    fn ap_dung(&mut self) { unsafe {
        let size = (self.co as f64 * self.ti_le).round(); self.nha.setup(size, CACH * self.ti_le, self.on);
        for c in &mut self.cs { c.dat_co((size * KHUNG / 2.).round() as i32 * 2) }
        self.dat_nhip(15);
    } }
    unsafe fn dat_nhip(&mut self, ms: u32) { if ms != self.nhip { self.nhip = ms; SetTimer(self.main, 1, ms, None); } }
    unsafe fn buoc(&mut self) {
        let now = gio(); let dt = now - self.truoc; self.truoc = now; let mut p: POINT = zeroed();
        if GetCursorPos(&mut p) == 0 { return } // màn khoá, hộp UAC
        let nut = if GetSystemMetrics(SM_SWAPBUTTON) != 0 { VK_RBUTTON } else { VK_LBUTTON };
        let r = self.nha.step(dt, p.x as f64, p.y as f64, GetAsyncKeyState(nut as i32) < 0); let size = (self.co as f64 * self.ti_le).round();
        for i in 0..2 { if r.meo[i].bat { self.cs[i].ve(i, &r.meo[i], size) } else { self.cs[i].an() } }
        if let Some((f, t)) = &self.chup { if now - t >= 4. { chup(self, f); PostQuitMessage(0) } }
        self.dat_nhip(if r.ngu || self.on == [false; 2] { 100 } else { 15 });
    }
}
fn voi<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> { APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f))) }

unsafe fn khay(h: HWND, op: u32) {
    let mut n: NOTIFYICONDATAW = zeroed(); n.cbSize = size_of::<NOTIFYICONDATAW>() as u32; n.hWnd = h; n.uID = 1; n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP; n.uCallbackMessage = TRAY;
    n.hIcon = LoadIconW(GetModuleHandleW(null()), 1 as PCWSTR); if n.hIcon.is_null() { n.hIcon = LoadIconW(null_mut(), IDI_APPLICATION) }
    for (d, s) in n.szTip.iter_mut().zip(w("Mèo")) { *d = s }
    Shell_NotifyIconW(op, &n);
}
unsafe fn menu(h: HWND) {
    let Some((on, co)) = voi(|a| (a.on, a.co)) else { return }; let m = CreatePopupMenu();
    let them = |id: usize, t: &str, c: bool| { AppendMenuW(m, MF_STRING | if c { MF_CHECKED } else { 0 }, id, w(t).as_ptr()); };
    let vach = || { AppendMenuW(m, MF_SEPARATOR, 0, null()); };
    them(1, "Mèo cam", on[0]); them(2, "Mèo tam thể", on[1]); vach();
    for (i, (t, s)) in CO.iter().enumerate() { them(10 + i, t, *s == co) }
    vach(); let tm = tu_mo(); them(20, "Mở cùng máy", tm); them(21, "Thoát", false);
    let mut p: POINT = zeroed(); GetCursorPos(&mut p); SetForegroundWindow(h);
    let c = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, p.x, p.y, 0, h, null()) as usize; PostMessageW(h, WM_NULL, 0, 0); DestroyMenu(m);
    match c {
        1 | 2 => { voi(|a| { a.on[c - 1] = !a.on[c - 1]; ghi(["Cam", "TamThe"][c - 1], a.on[c - 1] as u32); a.ap_dung() }); }
        10..=12 => { voi(|a| { a.co = CO[c - 10].1; ghi("Co", a.co); a.ap_dung() }); }
        20 => dat_tu_mo(!tm), 21 => { DestroyWindow(h); } _ => {}
    }
}
unsafe extern "system" fn proc(h: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_TIMER => { voi(|a| a.buoc()); 0 }
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        WM_LBUTTONDOWN => { let mut p: POINT = zeroed(); GetCursorPos(&mut p); voi(|a| { if let Some(i) = a.cs.iter().position(|c| c.hwnd == h) { a.nha.press(i, p.x as f64, p.y as f64); a.dat_nhip(15) } }); 0 }
        WM_DISPLAYCHANGE | WM_SETTINGCHANGE => { voi(|a| { a.nha.screens(&man_hinh()); }); DefWindowProcW(h, m, wp, l) }
        TRAY => { if matches!(l as u32 & 0xffff, WM_RBUTTONUP | WM_LBUTTONUP) { menu(h) } 0 }
        WM_DESTROY => { if voi(|a| a.main) == Some(h) { khay(h, NIM_DELETE); PostQuitMessage(0) } 0 }
        _ => { if m != 0 && m == TASKBAR.with(|t| *t.borrow()) { khay(h, NIM_ADD) } DefWindowProcW(h, m, wp, l) }
    }
}
pub fn chay() { unsafe {
    let _khoa = CreateMutexW(null(), 1, w("MeoDesktop").as_ptr()); if GetLastError() == ERROR_ALREADY_EXISTS { return }
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let (mut tk, mut gi): (usize, GdiplusStartupInput) = (0, zeroed()); gi.GdiplusVersion = 1; GdiplusStartup(&mut tk, &gi, null_mut());
    let inst = GetModuleHandleW(null()); let cls = w("MeoDesktop"); let mut c: WNDCLASSW = zeroed(); c.lpfnWndProc = Some(proc); c.hInstance = inst; c.lpszClassName = cls.as_ptr(); c.hCursor = LoadCursorW(null_mut(), IDC_ARROW); RegisterClassW(&c);
    let main = CreateWindowExW(WS_EX_TOOLWINDOW, cls.as_ptr(), w("Mèo").as_ptr(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), inst, null());
    TASKBAR.with(|t| *t.borrow_mut() = RegisterWindowMessageW(w("TaskbarCreated").as_ptr()));
    let mut nha = Nha::new(GetTickCount64()); nha.screens(&man_hinh());
    let mut a = App { nha, cs: [CuaSo::moi(cls.as_ptr(), inst), CuaSo::moi(cls.as_ptr(), inst)], main, on: [doc("Cam", 1) != 0, doc("TamThe", 1) != 0], co: doc("Co", 96).clamp(48, 256), ti_le: GetDpiForSystem().max(96) as f64 / 96., truoc: gio(), nhip: 0, chup: std::env::var("MEO_CHUP").ok().map(|f| (f, gio())) };
    a.ap_dung(); APP.with(|x| *x.borrow_mut() = Some(a)); khay(main, NIM_ADD);
    let mut m: MSG = zeroed(); while GetMessageW(&mut m, null_mut(), 0, 0) > 0 { TranslateMessage(&m); DispatchMessageW(&m); }
} }

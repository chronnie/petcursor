// SPDX-License-Identifier: GPL-3.0-or-later
//! Vỏ macOS: mỗi mèo một NSPanel trong suốt, luôn nổi, click xuyên qua trừ đúng thân mèo.
use crate::{CACH, CO, HINH, KHUNG};
use meo_nao::{neo_va_co, ten, Hien, Nha};
use objc2::{define_class, msg_send, rc::Retained, runtime::{AnyObject, NSObject, ProtocolObject}, sel, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_app_kit::*;
use objc2_core_foundation::{CGFloat, CGPoint, CGRect, CGSize};
use objc2_foundation::*;
use objc2_quartz_core::*;
use objc2_service_management::{SMAppService, SMAppServiceStatus};
use std::{cell::RefCell, time::Instant};

const NHO: usize = 24; // số hình đã giải nén giữ lại cho mỗi mèo
const KHOA: [&str; 2] = ["meoCam", "meoTamThe"];

define_class!(
    #[unsafe(super(NSView))] #[thread_kind = MainThreadOnly] #[name = "MeoView"] #[ivars = usize]
    struct Khung;
    impl Khung {
        #[unsafe(method(acceptsFirstMouse:))] fn first(&self, _e: Option<&NSEvent>) -> bool { true }
        #[unsafe(method(mouseDown:))] fn down(&self, _e: &NSEvent) { nhan(*self.ivars()) }
    }
);
struct CuaSo { panel: Retained<NSPanel>, lop: Retained<CALayer>, shown: u32, pos: (i32, i32), bam: bool, kho: Vec<(u16, Retained<NSImage>)> }
struct App { nha: Nha, cs: [CuaSo; 2], on: [bool; 2], co: u32, truoc: Instant, nhip: f64, timer: Option<Retained<NSTimer>>, dinh: f64, muc: Retained<NSStatusItem>, dl: Retained<Delegate>, chup: Option<(String, Instant)> }
thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) } }
fn voi<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> { APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f))) }
fn nhan(i: usize) { voi(|a| { let p = a.chuot(); a.nha.press(i, p.0, p.1); a.dat_nhip(1. / 60.) }); }

define_class!(
    #[unsafe(super(NSObject))] #[thread_kind = MainThreadOnly] #[name = "MeoDelegate"]
    struct Delegate;
    unsafe impl NSObjectProtocol for Delegate {}
    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationDidFinishLaunching:))] fn xong(&self, _n: &NSNotification) { khoi_dong(self) }
    }
    impl Delegate {
        #[unsafe(method(nhip:))] fn nhip(&self, _t: &NSTimer) { voi(|a| a.buoc()); }
        #[unsafe(method(manHinh:))] fn man_hinh(&self, _n: &NSNotification) { voi(|a| a.man_hinh()); }
        #[unsafe(method(batTat:))] fn bat_tat(&self, m: &NSMenuItem) { let i = m.tag() as usize; voi(|a| { a.on[i] = !a.on[i]; mac_dinh().setBool_forKey(a.on[i], &NSString::from_str(KHOA[i])); a.ap_dung() }); }
        #[unsafe(method(doiCo:))] fn doi_co(&self, m: &NSMenuItem) { let s = m.tag(); voi(|a| { a.co = s as u32; mac_dinh().setInteger_forKey(s, ns_string!("co")); a.ap_dung() }); }
        #[unsafe(method(moCung:))] fn mo_cung(&self, _m: &NSMenuItem) { unsafe {
            if !co_sm() { return } let s = SMAppService::mainAppService();
            let r = if s.status() == SMAppServiceStatus::Enabled { s.unregisterAndReturnError() } else { s.registerAndReturnError() };
            if let Err(e) = r { eprintln!("Meo: khong dat duoc mo cung may: {}", e.localizedDescription()) }
        } voi(|a| a.menu()); }
    }
);
fn mac_dinh() -> Retained<NSUserDefaults> { NSUserDefaults::standardUserDefaults() }
fn co_sm() -> bool { objc2::runtime::AnyClass::get(c"SMAppService").is_some() }

impl CuaSo {
    fn moi(mtm: MainThreadMarker, i: usize) -> CuaSo { unsafe {
        let r = CGRect::new(CGPoint::new(0., 0.), CGSize::new(10., 10.));
        let p = NSPanel::initWithContentRect_styleMask_backing_defer(NSPanel::alloc(mtm), r, NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel, NSBackingStoreType::Buffered, false);
        p.setOpaque(false); p.setBackgroundColor(Some(&NSColor::clearColor())); p.setHasShadow(false); p.setLevel(NSStatusWindowLevel); p.setIgnoresMouseEvents(true); p.setHidesOnDeactivate(false); p.setReleasedWhenClosed(false);
        p.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::FullScreenAuxiliary | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle);
        let v = Khung::alloc(mtm).set_ivars(i); let v: Retained<Khung> = msg_send![super(v), initWithFrame: r];
        v.setWantsLayer(true); p.setContentView(Some(&v)); let lop = CALayer::new(); v.layer().unwrap().addSublayer(&lop);
        CuaSo { panel: p, lop, shown: u32::MAX, pos: (i32::MIN, 0), bam: false, kho: Vec::new() }
    } }
    fn ve(&mut self, meo: usize, h: &Hien, size: f64, dinh: f64) {
        let side = size * KHUNG; let key = h.hinh as u32 * 2 + h.lat as u32;
        if key != self.shown {
            self.shown = key;
            if let Some(i) = self.kho.iter().position(|k| k.0 == h.hinh) { let k = self.kho.remove(i); self.kho.push(k) }
            else {
                if self.kho.len() >= NHO { self.kho.remove(0); }
                let d = NSData::with_bytes(HINH[meo][h.hinh as usize]);
                let Some(im) = NSImage::initWithData(NSImage::alloc(), &d) else { return }; self.kho.push((h.hinh, im));
            }
            let (neo, s) = neo_va_co(ten(h.hinh as usize).0); let im: &AnyObject = &self.kho.last().unwrap().1;
            unsafe {
                CATransaction::begin(); CATransaction::setDisableActions(true);
                self.lop.setTransform(CATransform3DIdentity); self.lop.setBounds(CGRect::new(CGPoint::new(0., 0.), CGSize::new(size, size)));
                self.lop.setAnchorPoint(CGPoint::new(0.5, 1. - neo)); self.lop.setPosition(CGPoint::new(side / 2., side / 2. + size * (0.5 - neo)));
                self.lop.setContents(Some(im)); self.lop.setTransform(CATransform3D::new_scale(if h.lat { -s } else { s }, s, 1.)); CATransaction::commit();
            }
        }
        // Cocoa tính y từ dưới lên, não mèo tính từ trên xuống
        if (h.x, h.y) != self.pos { self.pos = (h.x, h.y); self.panel.setFrameOrigin(CGPoint::new(h.x as CGFloat - side / 2., dinh - h.y as CGFloat - side / 2.)) }
        if h.bam != self.bam { self.bam = h.bam; self.panel.setIgnoresMouseEvents(!h.bam) }
    }
}
impl App {
    fn chuot(&self) -> (f64, f64) { let p = NSEvent::mouseLocation(); (p.x, self.dinh - p.y) }
    fn man_hinh(&mut self) {
        let s = NSScreen::screens(MainThreadMarker::new().unwrap()); if s.is_empty() { return }
        let f = s.objectAtIndex(0).frame(); self.dinh = f.origin.y + f.size.height; let top = self.dinh;
        let g = |r: CGRect| [r.origin.x, top - r.origin.y - r.size.height, r.size.width, r.size.height];
        let l: Vec<[f64; 8]> = s.iter().map(|s| { let (a, b) = (g(s.frame()), g(s.visibleFrame())); [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]] }).collect();
        self.nha.screens(&l);
    }
    fn ap_dung(&mut self) {
        let size = self.co as f64; self.nha.setup(size, CACH, self.on);
        for i in 0..2 {
            let c = &mut self.cs[i]; c.shown = u32::MAX; c.pos = (i32::MIN, 0); c.panel.setContentSize(CGSize::new(size * KHUNG, size * KHUNG));
            if self.on[i] { c.panel.orderFrontRegardless() } else { c.panel.orderOut(None) }
        }
        self.menu(); self.dat_nhip(1. / 60.);
    }
    fn dat_nhip(&mut self, t: f64) { if t == self.nhip { return } self.nhip = t; unsafe {
        if let Some(x) = self.timer.take() { x.invalidate() }
        let x = NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(t, &self.dl, sel!(nhip:), None, true);
        x.setTolerance(t / 10.); NSRunLoop::mainRunLoop().addTimer_forMode(&x, NSRunLoopCommonModes); self.timer = Some(x);
    } }
    fn buoc(&mut self) {
        let now = Instant::now(); let dt = (now - self.truoc).as_secs_f64(); self.truoc = now; let p = self.chuot();
        let r = self.nha.step(dt, p.0, p.1, NSEvent::pressedMouseButtons() & 1 == 1);
        for i in 0..2 { if r.meo[i].bat { self.cs[i].ve(i, &r.meo[i], self.co as f64, self.dinh) } }
        // MEO_CHUP=ten: sau 4 giây tự chụp hai cửa sổ mèo rồi thoát, để kiểm hình mà không cần quyền ghi màn hình
        if let Some((f, t)) = &self.chup { if t.elapsed().as_secs() >= 4 { chup(self, f); std::process::exit(0) } }
        self.dat_nhip(if r.ngu || self.on == [false; 2] { 0.1 } else { 1. / 60. });
    }
    fn menu(&self) { unsafe {
        let mtm = MainThreadMarker::new().unwrap(); let m = NSMenu::new(mtm);
        let them = |t: &str, s: objc2::runtime::Sel, tag: usize, on: bool| {
            let x = NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &NSString::from_str(t), Some(s), ns_string!(""));
            x.setTarget(Some(&self.dl)); x.setTag(tag as isize); x.setState(if on { NSControlStateValueOn } else { NSControlStateValueOff }); m.addItem(&x);
        };
        let vach = || m.addItem(&NSMenuItem::separatorItem(mtm));
        them("Mèo cam", sel!(batTat:), 0, self.on[0]); them("Mèo tam thể", sel!(batTat:), 1, self.on[1]); vach();
        for (t, s) in CO { them(t, sel!(doiCo:), s as usize, s == self.co) }
        vach(); if co_sm() { them("Mở cùng máy", sel!(moCung:), 0, SMAppService::mainAppService().status() == SMAppServiceStatus::Enabled) }
        m.addItem(&NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), ns_string!("Thoát"), Some(sel!(terminate:)), ns_string!("q")));
        self.muc.setMenu(Some(&m));
    } }
}
fn khoi_dong(d: &Delegate) { unsafe {
    let mtm = MainThreadMarker::new().unwrap(); let df = mac_dinh();
    let doc = |k: &str| { let k = NSString::from_str(k); df.objectForKey(&k).is_none() || df.boolForKey(&k) }; let co = df.integerForKey(ns_string!("co")) as u32;
    let muc = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength); if let Some(b) = muc.button(mtm) { b.setTitle(ns_string!("🐱")) }
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.as_millis() as u64);
    let mut a = App { nha: Nha::new(seed), cs: [CuaSo::moi(mtm, 0), CuaSo::moi(mtm, 1)], on: [doc(KHOA[0]), doc(KHOA[1])], co: if (48..=256).contains(&co) { co } else { 96 }, truoc: Instant::now(), nhip: 0., timer: None, dinh: 0., muc, dl: Retained::retain(d as *const _ as *mut Delegate).unwrap(), chup: std::env::var("MEO_CHUP").ok().map(|f| (f, Instant::now())) };
    NSNotificationCenter::defaultCenter().addObserver_selector_name_object(d, sel!(manHinh:), Some(NSApplicationDidChangeScreenParametersNotification), None);
    a.man_hinh(); a.ap_dung(); APP.with(|x| *x.borrow_mut() = Some(a));
} }
fn chup(a: &App, f: &str) { for i in 0..2 {
    let v = a.cs[i].panel.contentView().unwrap(); let b = v.bounds(); let Some(r) = v.bitmapImageRepForCachingDisplayInRect(b) else { continue };
    if let Some(g) = NSGraphicsContext::graphicsContextWithBitmapImageRep(&r) { v.layer().unwrap().renderInContext(&g.CGContext()) }
    if let Some(d) = unsafe { r.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) } { d.writeToFile_atomically(&NSString::from_str(&format!("{f}-{i}.png")), true); }
} }

pub fn chay() {
    let mtm = MainThreadMarker::new().unwrap(); let app = NSApplication::sharedApplication(mtm);
    let d: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(mtm), init] };
    app.setDelegate(Some(ProtocolObject::from_ref(&*d))); app.setActivationPolicy(NSApplicationActivationPolicy::Accessory); app.run();
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! macOS shell: one transparent floating NSPanel per cat. Clicks pass through, except on the cat's body.
use crate::{FRAMES, REST_DISTANCE, SIZES, WINDOW_SCALE};
use objc2::{
    define_class, msg_send,
    rc::Retained,
    runtime::{AnyObject, NSObject, ProtocolObject},
    sel, AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly,
};
use objc2_app_kit::*;
use objc2_core_foundation::{CGFloat, CGPoint, CGRect, CGSize};
use objc2_foundation::*;
use objc2_quartz_core::*;
use objc2_service_management::{SMAppService, SMAppServiceStatus};
use petcursor_brain::{anchor_and_scale, frame_name, CatView, World};
use std::{cell::RefCell, time::Instant};

const CACHE_LEN: usize = 24; // decoded frames kept per cat
const KEYS: [&str; 2] = ["showGinger", "showCalico"];

define_class!(
    #[unsafe(super(NSView))] #[thread_kind = MainThreadOnly] #[name = "PetCursorView"] #[ivars = usize]
    struct CatContentView;
    impl CatContentView {
        #[unsafe(method(acceptsFirstMouse:))] fn first(&self, _e: Option<&NSEvent>) -> bool { true }
        #[unsafe(method(mouseDown:))] fn down(&self, _e: &NSEvent) { press_cat(*self.ivars()) }
    }
);
struct CatWindow {
    panel: Retained<NSPanel>,
    layer: Retained<CALayer>,
    shown: u32,
    pos: (i32, i32),
    interactive: bool,
    cache: Vec<(u16, Retained<NSImage>)>,
}
struct App {
    world: World,
    windows: [CatWindow; 2],
    on: [bool; 2],
    size: u32,
    last: Instant,
    interval: f64,
    timer: Option<Retained<NSTimer>>,
    top: f64,
    status_item: Retained<NSStatusItem>,
    delegate: Retained<Delegate>,
    snapshot: Option<(String, Instant)>,
}
thread_local! { static APP: RefCell<Option<App>> = const { RefCell::new(None) } }
fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}
fn press_cat(i: usize) {
    with_app(|a| {
        let p = a.pointer();
        a.world.press(i, p.0, p.1);
        a.set_interval(1. / 60.)
    });
}

define_class!(
    #[unsafe(super(NSObject))] #[thread_kind = MainThreadOnly] #[name = "PetCursorDelegate"]
    struct Delegate;
    unsafe impl NSObjectProtocol for Delegate {}
    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationDidFinishLaunching:))] fn did_finish_launching(&self, _n: &NSNotification) { launch(self) }
    }
    impl Delegate {
        #[unsafe(method(tick:))] fn tick(&self, _t: &NSTimer) { with_app(|a| a.tick()); }
        #[unsafe(method(screensChanged:))] fn screens_changed(&self, _n: &NSNotification) { with_app(|a| a.screens()); }
        #[unsafe(method(toggleCat:))] fn toggle_cat(&self, m: &NSMenuItem) { let i = m.tag() as usize; with_app(|a| { a.on[i] = !a.on[i]; defaults().setBool_forKey(a.on[i], &NSString::from_str(KEYS[i])); a.apply_settings() }); }
        #[unsafe(method(changeSize:))] fn change_size(&self, m: &NSMenuItem) { let s = m.tag(); with_app(|a| { a.size = s as u32; defaults().setInteger_forKey(s, ns_string!("size")); a.apply_settings() }); }
        #[unsafe(method(toggleLogin:))] fn toggle_login(&self, _m: &NSMenuItem) { unsafe {
            if !has_login_api() { return } let s = SMAppService::mainAppService();
            let r = if s.status() == SMAppServiceStatus::Enabled { s.unregisterAndReturnError() } else { s.registerAndReturnError() };
            if let Err(e) = r { eprintln!("petcursor: cannot change start at login: {}", e.localizedDescription()) }
        } with_app(|a| a.menu()); }
    }
);
fn defaults() -> Retained<NSUserDefaults> {
    NSUserDefaults::standardUserDefaults()
}
fn has_login_api() -> bool {
    objc2::runtime::AnyClass::get(c"SMAppService").is_some()
}

impl CatWindow {
    fn new(mtm: MainThreadMarker, i: usize) -> CatWindow {
        unsafe {
            let r = CGRect::new(CGPoint::new(0., 0.), CGSize::new(10., 10.));
            let p = NSPanel::initWithContentRect_styleMask_backing_defer(
                NSPanel::alloc(mtm),
                r,
                NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
                NSBackingStoreType::Buffered,
                false,
            );
            p.setOpaque(false);
            p.setBackgroundColor(Some(&NSColor::clearColor()));
            p.setHasShadow(false);
            p.setLevel(NSStatusWindowLevel);
            p.setIgnoresMouseEvents(true);
            p.setHidesOnDeactivate(false);
            p.setReleasedWhenClosed(false);
            p.setCollectionBehavior(
                NSWindowCollectionBehavior::CanJoinAllSpaces
                    | NSWindowCollectionBehavior::FullScreenAuxiliary
                    | NSWindowCollectionBehavior::Stationary
                    | NSWindowCollectionBehavior::IgnoresCycle,
            );
            let v = CatContentView::alloc(mtm).set_ivars(i);
            let v: Retained<CatContentView> = msg_send![super(v), initWithFrame: r];
            v.setWantsLayer(true);
            p.setContentView(Some(&v));
            let layer = CALayer::new();
            v.layer().unwrap().addSublayer(&layer);
            CatWindow { panel: p, layer, shown: u32::MAX, pos: (i32::MIN, 0), interactive: false, cache: Vec::new() }
        }
    }
    fn draw(&mut self, cat: usize, h: &CatView, size: f64, top: f64) {
        let side = size * WINDOW_SCALE;
        let key = h.frame as u32 * 2 + h.mirrored as u32;
        if key != self.shown {
            self.shown = key;
            if let Some(i) = self.cache.iter().position(|k| k.0 == h.frame) {
                let k = self.cache.remove(i);
                self.cache.push(k)
            } else {
                if self.cache.len() >= CACHE_LEN {
                    self.cache.remove(0);
                }
                let d = NSData::with_bytes(FRAMES[cat][h.frame as usize]);
                let Some(im) = NSImage::initWithData(NSImage::alloc(), &d) else { return };
                self.cache.push((h.frame, im));
            }
            let (anchor, s) = anchor_and_scale(frame_name(h.frame as usize).0);
            let im: &AnyObject = &self.cache.last().unwrap().1;
            unsafe {
                CATransaction::begin();
                CATransaction::setDisableActions(true);
                self.layer.setTransform(CATransform3DIdentity);
                self.layer.setBounds(CGRect::new(CGPoint::new(0., 0.), CGSize::new(size, size)));
                self.layer.setAnchorPoint(CGPoint::new(0.5, 1. - anchor));
                self.layer.setPosition(CGPoint::new(side / 2., side / 2. + size * (0.5 - anchor)));
                self.layer.setContents(Some(im));
                self.layer.setTransform(CATransform3D::new_scale(if h.mirrored { -s } else { s }, s, 1.));
                CATransaction::commit();
            }
        }
        // Cocoa measures y from the bottom, the brain from the top
        if (h.x, h.y) != self.pos {
            self.pos = (h.x, h.y);
            self.panel.setFrameOrigin(CGPoint::new(h.x as CGFloat - side / 2., top - h.y as CGFloat - side / 2.))
        }
        if h.interactive != self.interactive {
            self.interactive = h.interactive;
            self.panel.setIgnoresMouseEvents(!h.interactive)
        }
    }
}
impl App {
    fn pointer(&self) -> (f64, f64) {
        let p = NSEvent::mouseLocation();
        (p.x, self.top - p.y)
    }
    fn screens(&mut self) {
        let s = NSScreen::screens(MainThreadMarker::new().unwrap());
        if s.is_empty() {
            return;
        }
        let f = s.objectAtIndex(0).frame();
        self.top = f.origin.y + f.size.height;
        let top = self.top;
        let g = |r: CGRect| [r.origin.x, top - r.origin.y - r.size.height, r.size.width, r.size.height];
        let l: Vec<[f64; 8]> = s
            .iter()
            .map(|s| {
                let (a, b) = (g(s.frame()), g(s.visibleFrame()));
                [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]]
            })
            .collect();
        self.world.set_screens(&l);
    }
    fn apply_settings(&mut self) {
        let size = self.size as f64;
        self.world.configure(size, REST_DISTANCE, self.on);
        for i in 0..2 {
            let c = &mut self.windows[i];
            c.shown = u32::MAX;
            c.pos = (i32::MIN, 0);
            c.panel.setContentSize(CGSize::new(size * WINDOW_SCALE, size * WINDOW_SCALE));
            if self.on[i] {
                c.panel.orderFrontRegardless()
            } else {
                c.panel.orderOut(None)
            }
        }
        self.menu();
        self.set_interval(1. / 60.);
    }
    fn set_interval(&mut self, t: f64) {
        if t == self.interval {
            return;
        }
        self.interval = t;
        unsafe {
            if let Some(x) = self.timer.take() {
                x.invalidate()
            }
            let x = NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(t, &self.delegate, sel!(tick:), None, true);
            x.setTolerance(t / 10.);
            NSRunLoop::mainRunLoop().addTimer_forMode(&x, NSRunLoopCommonModes);
            self.timer = Some(x);
        }
    }
    fn tick(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f64();
        self.last = now;
        let p = self.pointer();
        let r = self.world.step(dt, p.0, p.1, NSEvent::pressedMouseButtons() & 1 == 1);
        for i in 0..2 {
            if r.cats[i].enabled {
                self.windows[i].draw(i, &r.cats[i], self.size as f64, self.top)
            }
        }
        // PETCURSOR_SNAPSHOT=name: after 4 seconds save both cat windows to name-0.png and
        // name-1.png, then quit. CI checks the drawing this way, without screen recording rights.
        if let Some((f, t)) = &self.snapshot {
            if t.elapsed().as_secs() >= 4 {
                snapshot(self, f);
                std::process::exit(0)
            }
        }
        self.set_interval(if r.all_asleep || self.on == [false; 2] { 0.1 } else { 1. / 60. });
    }
    fn menu(&self) {
        unsafe {
            let mtm = MainThreadMarker::new().unwrap();
            let m = NSMenu::new(mtm);
            let item = |t: &str, s: objc2::runtime::Sel, tag: usize, on: bool| {
                let x =
                    NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &NSString::from_str(t), Some(s), ns_string!(""));
                x.setTarget(Some(&self.delegate));
                x.setTag(tag as isize);
                x.setState(if on { NSControlStateValueOn } else { NSControlStateValueOff });
                m.addItem(&x);
            };
            let separator = || m.addItem(&NSMenuItem::separatorItem(mtm));
            item("Ginger cat", sel!(toggleCat:), 0, self.on[0]);
            item("Calico cat", sel!(toggleCat:), 1, self.on[1]);
            separator();
            for (t, s) in SIZES {
                item(t, sel!(changeSize:), s as usize, s == self.size)
            }
            separator();
            if has_login_api() {
                item("Start at login", sel!(toggleLogin:), 0, SMAppService::mainAppService().status() == SMAppServiceStatus::Enabled)
            }
            m.addItem(&NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(mtm),
                ns_string!("Quit"),
                Some(sel!(terminate:)),
                ns_string!("q"),
            ));
            self.status_item.setMenu(Some(&m));
        }
    }
}
fn launch(d: &Delegate) {
    unsafe {
        let mtm = MainThreadMarker::new().unwrap();
        let df = defaults();
        let doc = |k: &str| {
            let k = NSString::from_str(k);
            df.objectForKey(&k).is_none() || df.boolForKey(&k)
        };
        let size = df.integerForKey(ns_string!("size")) as u32;
        let status_item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
        if let Some(b) = status_item.button(mtm) {
            b.setTitle(ns_string!("🐱"))
        }
        let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.as_millis() as u64);
        let mut a = App {
            world: World::new(seed),
            windows: [CatWindow::new(mtm, 0), CatWindow::new(mtm, 1)],
            on: [doc(KEYS[0]), doc(KEYS[1])],
            size: if (48..=256).contains(&size) { size } else { 96 },
            last: Instant::now(),
            interval: 0.,
            timer: None,
            top: 0.,
            status_item,
            delegate: Retained::retain(d as *const _ as *mut Delegate).unwrap(),
            snapshot: std::env::var("PETCURSOR_SNAPSHOT").ok().map(|f| (f, Instant::now())),
        };
        NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
            d,
            sel!(screensChanged:),
            Some(NSApplicationDidChangeScreenParametersNotification),
            None,
        );
        a.screens();
        a.apply_settings();
        APP.with(|x| *x.borrow_mut() = Some(a));
    }
}
fn snapshot(a: &App, f: &str) {
    for (i, window) in a.windows.iter().enumerate() {
        let v = window.panel.contentView().unwrap();
        let b = v.bounds();
        let Some(r) = v.bitmapImageRepForCachingDisplayInRect(b) else { continue };
        if let Some(g) = NSGraphicsContext::graphicsContextWithBitmapImageRep(&r) {
            v.layer().unwrap().renderInContext(&g.CGContext())
        }
        if let Some(d) = unsafe { r.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) } {
            d.writeToFile_atomically(&NSString::from_str(&format!("{f}-{i}.png")), true);
        }
    }
}

pub fn run() {
    let mtm = MainThreadMarker::new().unwrap();
    let app = NSApplication::sharedApplication(mtm);
    let d: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(mtm), init] };
    app.setDelegate(Some(ProtocolObject::from_ref(&*d)));
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    app.run();
}

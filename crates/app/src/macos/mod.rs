// SPDX-License-Identifier: GPL-3.0-or-later
//! macOS: one transparent floating panel per pet. Clicks pass through, except on the
//! pet's body.
mod window;

use crate::{artist::*, settings::*, KEEP, WINDOW_SCALE};
use objc2::{
    define_class, msg_send,
    rc::Retained,
    runtime::{AnyClass, AnyObject, NSObject, ProtocolObject, Sel},
    sel, DefinedClass, MainThreadMarker, MainThreadOnly,
};
use objc2_app_kit::*;
use objc2_core_foundation::{CFData, CFRetained, CGFloat, CGPoint, CGRect, CGSize};
use objc2_core_graphics::*;
use objc2_foundation::*;
use objc2_quartz_core::*;
use objc2_service_management::{SMAppService, SMAppServiceStatus};
use petcursor_brain::{anchor_and_scale, frame_name, PetView, World, MAX_PETS};
use std::{cell::RefCell, time::Instant};
use window::SettingsWindow;

const FAST: f64 = 1. / 60.;
const SLOW: f64 = 0.1;

define_class!(
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "PetCursorView"]
    #[ivars = usize]
    struct PetContentView;

    impl PetContentView {
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _event: &NSEvent) {
            with_app(|a| {
                let (x, y) = a.pointer();
                a.world.press(*self.ivars(), x, y);
                a.set_interval(FAST);
            });
        }
    }
);

/// A layer that shows one image, and only makes a new one when that changes
struct Picture {
    layer: Retained<CALayer>,
    images: Vec<(u16, bool, CFRetained<CGImage>)>,
}

impl Picture {
    fn new() -> Picture {
        Picture { layer: CALayer::new(), images: Vec::new() }
    }

    /// Shows a frame in a box of the given size around the middle of a square
    fn show(&mut self, artist: &mut Artist, frame: usize, mirrored: bool, size: f64, side: f64) {
        let key = frame as u16;
        if let Some(i) = self.images.iter().position(|k| k.0 == key) {
            let hit = self.images.remove(i);
            self.images.push(hit);
        } else {
            let (pixels, flipped) = artist.image(frame);
            let Some(image) = cg_image(&pixels) else { return };
            if self.images.len() >= KEEP {
                self.images.remove(0);
            }
            self.images.push((key, flipped, image));
        }
        let (_, flipped, image) = self.images.last().unwrap();
        let (anchor, scale) = anchor_and_scale(frame_name(frame).0);
        let across = if mirrored != *flipped { -scale } else { scale };
        let image: &AnyObject = image.as_ref();
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        self.layer.setTransform(unsafe { CATransform3DIdentity });
        self.layer.setBounds(CGRect::new(CGPoint::new(0., 0.), CGSize::new(size, size)));
        self.layer.setAnchorPoint(CGPoint::new(0.5, 1. - anchor));
        self.layer.setPosition(CGPoint::new(side / 2., side / 2. + size * (0.5 - anchor)));
        unsafe { self.layer.setContents(Some(image)) };
        self.layer.setTransform(CATransform3D::new_scale(across, scale, 1.));
        CATransaction::commit();
    }
}

fn cg_image(rgba: &[u8]) -> Option<CFRetained<CGImage>> {
    let data = CFData::from_bytes(rgba);
    let provider = CGDataProvider::with_cf_data(Some(&data))?;
    let space = CGColorSpace::new_device_rgb()?;
    let info = CGBitmapInfo(CGImageAlphaInfo::Last.0);
    let n = IMAGE_SIZE;
    unsafe {
        CGImage::new(
            n,
            n,
            8,
            32,
            n * 4,
            Some(&space),
            info,
            Some(&provider),
            std::ptr::null(),
            true,
            CGColorRenderingIntent::RenderingIntentDefault,
        )
    }
}

struct PetWindow {
    panel: Retained<NSPanel>,
    artist: Artist,
    picture: Picture,
    size: f64,
    shown: Option<(u16, bool)>,
    at: Option<(i32, i32)>,
    interactive: bool,
}

impl PetWindow {
    fn new(mtm: MainThreadMarker, i: usize, pet: &PetSettings) -> PetWindow {
        let r = CGRect::new(CGPoint::new(0., 0.), CGSize::new(10., 10.));
        let panel = NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            r,
            NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel,
            NSBackingStoreType::Buffered,
            false,
        );
        panel.setOpaque(false);
        panel.setBackgroundColor(Some(&NSColor::clearColor()));
        panel.setHasShadow(false);
        panel.setLevel(NSStatusWindowLevel);
        panel.setIgnoresMouseEvents(true);
        panel.setHidesOnDeactivate(false);
        unsafe { panel.setReleasedWhenClosed(false) };
        panel.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        let view = PetContentView::alloc(mtm).set_ivars(i);
        let view: Retained<PetContentView> = unsafe { msg_send![super(view), initWithFrame: r] };
        view.setWantsLayer(true);
        panel.setContentView(Some(&view));
        let picture = Picture::new();
        view.layer().unwrap().addSublayer(&picture.layer);
        PetWindow { panel, artist: Artist::new(pet.look, 2), picture, size: 0., shown: None, at: None, interactive: false }
    }

    fn set_pet(&mut self, pet: &PetSettings) {
        if self.artist.set_look(pet.look) {
            self.picture.images.clear();
            self.shown = None;
        }
        if self.size != pet.size as f64 {
            self.size = pet.size as f64;
            self.panel.setContentSize(CGSize::new(self.size * WINDOW_SCALE, self.size * WINDOW_SCALE));
            (self.shown, self.at) = (None, None);
        }
    }

    fn draw(&mut self, v: &PetView, top: f64) {
        let side = self.size * WINDOW_SCALE;
        if self.shown != Some((v.frame, v.mirrored)) {
            self.shown = Some((v.frame, v.mirrored));
            self.picture.show(&mut self.artist, v.frame as usize, v.mirrored, self.size, side);
        }
        // Cocoa measures y from the bottom, the brain from the top
        if self.at != Some((v.x, v.y)) {
            self.at = Some((v.x, v.y));
            self.panel.setFrameOrigin(CGPoint::new(v.x as CGFloat - side / 2., top - v.y as CGFloat - side / 2.));
        }
        if v.interactive != self.interactive {
            self.interactive = v.interactive;
            self.panel.setIgnoresMouseEvents(!v.interactive);
        }
        if !self.panel.isVisible() {
            self.panel.orderFrontRegardless();
        }
    }
}

struct App {
    settings: Settings,
    /// Changed since it was last saved
    unsaved: Option<Instant>,
    world: World,
    windows: Vec<PetWindow>,
    settings_window: Option<SettingsWindow>,
    last: Instant,
    interval: f64,
    timer: Option<Retained<NSTimer>>,
    /// Height of the main screen, from which Cocoa's y is measured up
    top: f64,
    status_item: Retained<NSStatusItem>,
    delegate: Retained<Delegate>,
    snapshot: Option<(String, Instant)>,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Does nothing when called from inside another call, as AppKit sometimes does
fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PetCursorDelegate"]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _: &NSNotification) {
            launch(self);
        }

        #[unsafe(method(applicationWillTerminate:))]
        fn will_terminate(&self, _: &NSNotification) {
            with_app(|a| a.save_now());
        }

        /// Opening the app again shows its settings
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn reopen(&self, _: &NSApplication, _: bool) -> bool {
            with_app(|a| a.open_settings());
            true
        }
    }

    impl Delegate {
        #[unsafe(method(tick:))]
        fn tick(&self, _: &NSTimer) {
            with_app(|a| a.tick());
            let due = |a: &mut App| a.snapshot.as_ref().is_some_and(|s| s.1.elapsed().as_secs() >= 4);
            if with_app(due) == Some(true) {
                rehearse();
            }
        }

        #[unsafe(method(previewTick:))]
        fn preview_tick(&self, _: &NSTimer) {
            with_app(|a| {
                if let Some(w) = &mut a.settings_window {
                    w.preview_tick();
                }
            });
        }

        #[unsafe(method(screensChanged:))]
        fn screens_changed(&self, _: &NSNotification) {
            with_app(|a| a.read_screens());
        }

        #[unsafe(method(openSettings:))]
        fn open_settings(&self, _: &AnyObject) {
            with_app(|a| a.open_settings());
        }

        #[unsafe(method(togglePet:))]
        fn toggle_pet(&self, item: &NSMenuItem) {
            with_app(|a| {
                let i = item.tag() as usize;
                if let Some(p) = a.settings.pets.get_mut(i) {
                    p.shown = !p.shown;
                    a.changed();
                }
            });
        }

        #[unsafe(method(toggleLogin:))]
        fn toggle_login(&self, _: &AnyObject) {
            if let Some(service) = login_service() {
                let result = unsafe {
                    if service.status() == SMAppServiceStatus::Enabled {
                        service.unregisterAndReturnError()
                    } else {
                        service.registerAndReturnError()
                    }
                };
                if let Err(e) = result {
                    eprintln!("petcursor: cannot change start at login: {}", e.localizedDescription());
                }
            }
            with_app(|a| a.refresh());
        }

        #[unsafe(method(fieldChanged:))]
        fn field_changed(&self, control: &NSControl) {
            with_app(|a| {
                let Some(w) = &a.settings_window else { return };
                let (field, _) = FIELDS[control.tag() as usize];
                let Some(value) = w.value_of(field) else { return };
                let before = a.settings.clone();
                field.set(&mut a.settings, w.selected, value);
                if a.settings != before {
                    a.changed();
                }
            });
        }

        #[unsafe(method(selectPet:))]
        fn select_pet(&self, tabs: &NSSegmentedControl) {
            with_app(|a| {
                if let Some(w) = &mut a.settings_window {
                    w.selected = tabs.selectedSegment().max(0) as usize;
                }
                a.refresh();
            });
        }

        #[unsafe(method(addPet:))]
        fn add_pet(&self, _: &AnyObject) {
            with_app(|a| {
                let new = a.settings.add();
                if let Some(w) = &mut a.settings_window {
                    w.selected = new;
                }
                a.changed();
            });
        }

        #[unsafe(method(removePet:))]
        fn remove_pet(&self, _: &AnyObject) {
            with_app(|a| {
                let Some(w) = &mut a.settings_window else { return };
                if w.selected < a.settings.pets.len() {
                    a.settings.pets.remove(w.selected);
                    w.selected = w.selected.min(a.settings.pets.len().saturating_sub(1));
                    a.changed();
                }
            });
        }
    }
);

/// Start at login needs macOS 13
fn login_service() -> Option<Retained<SMAppService>> {
    AnyClass::get(c"SMAppService").map(|_| unsafe { SMAppService::mainAppService() })
}
fn starts_at_login() -> bool {
    login_service().is_some_and(|s| unsafe { s.status() } == SMAppServiceStatus::Enabled)
}

fn timer(delegate: &Delegate, seconds: f64, action: Sel) -> Retained<NSTimer> {
    unsafe {
        let t = NSTimer::timerWithTimeInterval_target_selector_userInfo_repeats(seconds, delegate, action, None, true);
        t.setTolerance(seconds / 10.);
        NSRunLoop::mainRunLoop().addTimer_forMode(&t, NSRunLoopCommonModes);
        t
    }
}

impl App {
    fn pointer(&self) -> (f64, f64) {
        let p = NSEvent::mouseLocation();
        (p.x, self.top - p.y)
    }

    fn read_screens(&mut self) {
        let screens = NSScreen::screens(MainThreadMarker::new().unwrap());
        let Some(main) = screens.firstObject() else { return };
        self.top = main.frame().origin.y + main.frame().size.height;
        let turned = |r: CGRect| [r.origin.x, self.top - r.origin.y - r.size.height, r.size.width, r.size.height];
        let list: Vec<[f64; 8]> = screens
            .iter()
            .map(|s| {
                let (a, b) = (turned(s.frame()), turned(s.visibleFrame()));
                [a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]]
            })
            .collect();
        self.world.set_screens(&list);
    }

    /// After every change of the settings
    fn changed(&mut self) {
        self.unsaved = Some(Instant::now());
        self.apply();
        self.refresh();
    }

    fn apply(&mut self) {
        let mtm = MainThreadMarker::new().unwrap();
        self.world.configure(&self.settings.for_brain(1.), self.settings.distance as f64);
        let mut count = 0;
        for (n, (_, pet)) in self.settings.visible().enumerate() {
            if n == self.windows.len() {
                self.windows.push(PetWindow::new(mtm, n, pet));
            }
            self.windows[n].set_pet(pet);
            count += 1;
        }
        for w in &self.windows[count..] {
            w.panel.orderOut(None);
        }
        debug_assert!(count <= MAX_PETS);
        self.set_interval(FAST);
    }

    fn refresh(&mut self) {
        self.make_menu();
        if let Some(w) = &mut self.settings_window {
            w.refresh(&self.settings, starts_at_login());
        }
    }

    fn save_now(&mut self) {
        if self.unsaved.take().is_some() {
            if let Err(e) = self.settings.save() {
                eprintln!("petcursor: cannot save the settings: {e}");
            }
        }
    }

    fn open_settings(&mut self) {
        let mtm = MainThreadMarker::new().unwrap();
        if self.settings_window.is_none() {
            self.settings_window = Some(SettingsWindow::new(mtm, &self.delegate, login_service().is_some()));
        }
        self.refresh();
        self.settings_window.as_ref().unwrap().open(mtm);
    }

    fn set_interval(&mut self, seconds: f64) {
        if seconds != self.interval {
            self.interval = seconds;
            if let Some(t) = self.timer.replace(timer(&self.delegate, seconds, sel!(tick:))) {
                t.invalidate();
            }
        }
    }

    fn tick(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f64();
        self.last = now;
        let (x, y) = self.pointer();
        let step = self.world.step(dt, x, y, NSEvent::pressedMouseButtons() & 1 == 1);
        for (window, view) in self.windows.iter_mut().zip(&step.pets) {
            window.draw(view, self.top);
        }
        // A slider changes the settings many times in a row
        if self.unsaved.is_some_and(|t| t.elapsed().as_secs() >= 1) {
            self.save_now();
        }
        self.set_interval(if step.all_asleep { SLOW } else { FAST });
    }

    fn make_menu(&self) {
        let mtm = MainThreadMarker::new().unwrap();
        let menu = NSMenu::new(mtm);
        let add = |title: &str, action: Sel, key: &str, tag: usize, on: bool| {
            let (title, key) = (NSString::from_str(title), NSString::from_str(key));
            let item = unsafe { NSMenuItem::initWithTitle_action_keyEquivalent(NSMenuItem::alloc(mtm), &title, Some(action), &key) };
            if action != sel!(terminate:) {
                unsafe { item.setTarget(Some(&self.delegate)) };
            }
            item.setTag(tag as isize);
            item.setState(if on { NSControlStateValueOn } else { NSControlStateValueOff });
            menu.addItem(&item);
        };
        for (i, p) in self.settings.pets.iter().enumerate() {
            add(&p.name, sel!(togglePet:), "", i, p.shown);
        }
        if !self.settings.pets.is_empty() {
            menu.addItem(&NSMenuItem::separatorItem(mtm));
        }
        add("Settings…", sel!(openSettings:), ",", 0, false);
        if login_service().is_some() {
            add("Start at login", sel!(toggleLogin:), "", 0, starts_at_login());
        }
        menu.addItem(&NSMenuItem::separatorItem(mtm));
        add("Quit PetCursor", sel!(terminate:), "q", 0, false);
        self.status_item.setMenu(Some(&menu));
    }

    /// Saves pictures of every pet and of the settings window
    fn take_snapshot(&mut self) {
        let (name, _) = self.snapshot.take().unwrap();
        let save = |bitmap: &NSBitmapImageRep, what: &str| {
            let png = unsafe { bitmap.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new()) };
            if let Some(png) = png {
                png.writeToFile_atomically(&NSString::from_str(&format!("{name}-{what}.png")), true);
            }
        };
        for (i, w) in self.windows.iter().filter(|w| w.panel.isVisible()).enumerate() {
            let view = w.panel.contentView().unwrap();
            let Some(bitmap) = view.bitmapImageRepForCachingDisplayInRect(view.bounds()) else { continue };
            if let Some(g) = NSGraphicsContext::graphicsContextWithBitmapImageRep(&bitmap) {
                view.layer().unwrap().renderInContext(&g.CGContext());
            }
            save(&bitmap, &i.to_string());
        }
        let view = self.settings_window.as_ref().unwrap().content();
        if let Some(bitmap) = view.bitmapImageRepForCachingDisplayInRect(view.bounds()) {
            view.cacheDisplayInRect_toBitmapImageRep(view.bounds(), &bitmap);
            save(&bitmap, "settings");
        }
        std::process::exit(0);
    }
}

/// PETCURSOR_SNAPSHOT=name: after 4 seconds this works the settings window like a user
/// would, saves pictures to name-0.png, name-settings.png and so on, and quits. CI runs
/// it, because it needs neither a user nor the right to record the screen. It only works
/// with PETCURSOR_CONFIG, a folder for its settings, so that it never touches yours.
fn rehearse() {
    with_app(|a| a.open_settings());
    let window = |f: fn(&SettingsWindow) -> Retained<NSControl>| with_app(|a| f(a.settings_window.as_ref().unwrap())).unwrap();
    let pets = || with_app(|a| a.settings.pets.clone()).unwrap();
    let before = pets().len();
    unsafe {
        window(|w| w.remove_button()).performClick(None);
        assert_eq!(pets().len(), before - 1, "remove a pet");
        window(|w| w.add_button()).performClick(None);
        assert_eq!(pets().len(), before, "add a pet");
        for (field, value) in [(Field::Preset, 8), (Field::Place, 1), (Field::Size, 140)] {
            let control = with_app(|a| a.settings_window.as_ref().unwrap().control(field, value)).unwrap();
            control.sendAction_to(control.action(), control.target().as_deref());
        }
    }
    let pet = pets().pop().unwrap();
    assert_eq!((pet.look, pet.size), (petcursor_art::PRESETS[8].1, 140), "change a pet");
    assert_ne!(pet.place, petcursor_brain::Place::Around, "move a pet");
    // Let the windows follow
    with_app(|a| {
        a.tick();
        a.save_now();
        assert_eq!(Settings::load(), a.settings, "save the settings");
        a.take_snapshot();
    });
}

fn launch(delegate: &Delegate) {
    let mtm = MainThreadMarker::new().unwrap();
    let status_item = NSStatusBar::systemStatusBar().statusItemWithLength(NSVariableStatusItemLength);
    if let Some(button) = status_item.button(mtm) {
        button.setTitle(ns_string!("🐱"));
    }
    let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(1, |t| t.as_millis() as u64);
    let mut app = App {
        settings: Settings::load(),
        unsaved: None,
        world: World::new(seed),
        windows: Vec::new(),
        settings_window: None,
        last: Instant::now(),
        interval: 0.,
        timer: None,
        top: 0.,
        status_item,
        delegate: unsafe { Retained::retain(delegate as *const _ as *mut Delegate) }.unwrap(),
        snapshot: snapshot_name().map(|name| (name, Instant::now())),
    };
    unsafe {
        NSNotificationCenter::defaultCenter().addObserver_selector_name_object(
            delegate,
            sel!(screensChanged:),
            Some(NSApplicationDidChangeScreenParametersNotification),
            None,
        );
    }
    app.read_screens();
    app.apply();
    app.refresh();
    // Without pets there would be nothing to see
    if app.settings.visible().next().is_none() {
        app.open_settings();
    }
    APP.with(|a| *a.borrow_mut() = Some(app));
}

pub fn run() {
    let mtm = MainThreadMarker::new().unwrap();
    let app = NSApplication::sharedApplication(mtm);
    let delegate: Retained<Delegate> = unsafe { msg_send![Delegate::alloc(mtm), init] };
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    app.run();
}

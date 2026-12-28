// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings window, with a control for every entry of `FIELDS`
use super::*;

const WIDTH: f64 = 640.;
const MARGIN: f64 = 20.;
const ROW: f64 = 32.;
/// The left column, with the preview
const LEFT: f64 = 208.;
const LABEL: f64 = 124.;

enum Widget {
    Text(Retained<NSTextField>),
    Check(Retained<NSButton>),
    Choice(Retained<NSPopUpButton>),
    Color(Retained<NSColorWell>),
    Slider(Retained<NSSlider>, Retained<NSTextField>),
}

pub struct SettingsWindow {
    window: Retained<NSWindow>,
    tabs: Retained<NSSegmentedControl>,
    add: Retained<NSButton>,
    remove: Retained<NSButton>,
    login: Retained<NSButton>,
    widgets: Vec<Widget>,
    preview: Retained<NSView>,
    picture: Picture,
    artist: Artist,
    ticks: usize,
    _timer: Retained<NSTimer>,
    pub selected: usize,
}

fn rect(x: f64, y: f64, w: f64, h: f64) -> CGRect {
    CGRect::new(CGPoint::new(x, y), CGSize::new(w, h))
}

fn label(mtm: MainThreadMarker, text: &str) -> Retained<NSTextField> {
    NSTextField::labelWithString(&NSString::from_str(text), mtm)
}

impl SettingsWindow {
    pub fn new(mtm: MainThreadMarker, delegate: &Delegate, can_start_at_login: bool) -> SettingsWindow {
        let height = MARGIN * 2. + ROW * FIELDS.len() as f64 + 44.;
        let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::Miniaturizable;
        let window = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                rect(0., 0., WIDTH, height),
                style,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        unsafe { window.setReleasedWhenClosed(false) };
        window.setTitle(ns_string!("PetCursor Settings"));
        window.center();
        let content = window.contentView().unwrap();
        // Rows are counted from the top, Cocoa counts from the bottom
        let put = |view: &NSView, x: f64, top: f64, w: f64, h: f64| {
            view.setFrame(rect(x, height - top - h, w, h));
            content.addSubview(view);
        };
        let button = |title: &str, action: Sel| unsafe {
            NSButton::buttonWithTitle_target_action(&NSString::from_str(title), Some(delegate), Some(action), mtm)
        };

        let tabs = NSSegmentedControl::new(mtm);
        unsafe {
            tabs.setTarget(Some(delegate));
            tabs.setAction(Some(sel!(selectPet:)));
        }
        put(&tabs, MARGIN, MARGIN, WIDTH - MARGIN * 2., 26.);

        let top = MARGIN + 44.;
        let preview = NSView::new(mtm);
        preview.setWantsLayer(true);
        if let Some(layer) = preview.layer() {
            layer.setCornerRadius(12.);
            layer.setMasksToBounds(true);
            layer.setBackgroundColor(Some(&NSColor::colorWithSRGBRed_green_blue_alpha(0.58, 0.70, 0.82, 1.).CGColor()));
        }
        put(&preview, MARGIN, top, LEFT, LEFT);
        let picture = Picture::new();
        preview.layer().unwrap().addSublayer(&picture.layer);

        let add = button("Add a pet", sel!(addPet:));
        put(&add, MARGIN - 6., top + LEFT + 14., LEFT + 12., 28.);
        let remove = button("Remove this pet", sel!(removePet:));
        put(&remove, MARGIN - 6., top + LEFT + 46., LEFT + 12., 28.);
        let login = unsafe {
            NSButton::checkboxWithTitle_target_action(ns_string!("Start at login"), Some(delegate), Some(sel!(toggleLogin:)), mtm)
        };
        put(&login, MARGIN, height - MARGIN - 24., LEFT, 22.);
        login.setHidden(!can_start_at_login);

        let x = MARGIN + LEFT + 28.;
        let wide = WIDTH - MARGIN - x - LABEL - 10.;
        let mut widgets = Vec::new();
        for (i, (field, title)) in FIELDS.iter().enumerate() {
            let y = top + ROW * i as f64;
            let caption = label(mtm, title);
            caption.setAlignment(NSTextAlignment::Right);
            put(&caption, x, y + 5., LABEL, 18.);
            let x = x + LABEL + 10.;
            let connect = |c: &NSControl| unsafe {
                c.setTarget(Some(delegate));
                c.setAction(Some(sel!(fieldChanged:)));
                c.setTag(i as isize);
            };
            widgets.push(match field.control() {
                Control::Text => {
                    let w = NSTextField::textFieldWithString(ns_string!(""), mtm);
                    w.cell().unwrap().setSendsActionOnEndEditing(true);
                    connect(&w);
                    put(&w, x, y + 3., wide, 22.);
                    Widget::Text(w)
                }
                Control::Check => {
                    let w = unsafe { NSButton::checkboxWithTitle_target_action(ns_string!(""), None, None, mtm) };
                    connect(&w);
                    put(&w, x, y + 3., 24., 22.);
                    Widget::Check(w)
                }
                Control::Choice(titles) => {
                    let w = NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(mtm), rect(0., 0., 1., 1.), false);
                    titles.iter().for_each(|t| w.addItemWithTitle(&NSString::from_str(t)));
                    connect(&w);
                    put(&w, x - 3., y + 1., wide + 6., 26.);
                    Widget::Choice(w)
                }
                Control::Color => {
                    let w = NSColorWell::new(mtm);
                    connect(&w);
                    put(&w, x, y + 2., 52., 24.);
                    Widget::Color(w)
                }
                Control::Slider(from, to) => {
                    let w = unsafe {
                        NSSlider::sliderWithValue_minValue_maxValue_target_action(from as f64, from as f64, to as f64, None, None, mtm)
                    };
                    connect(&w);
                    put(&w, x, y + 3., wide - 44., 22.);
                    let number = label(mtm, "");
                    number.setAlignment(NSTextAlignment::Right);
                    put(&number, x + wide - 40., y + 5., 40., 18.);
                    Widget::Slider(w, number)
                }
            });
        }
        let _timer = timer(delegate, PREVIEW_TICK as f64 / 1000., sel!(previewTick:));
        let artist = Artist::new(petcursor_art::PRESETS[0].1, 2);
        SettingsWindow { window, tabs, add, remove, login, widgets, preview, picture, artist, ticks: 0, _timer, selected: 0 }
    }

    pub fn open(&self, mtm: MainThreadMarker) {
        #[allow(deprecated)]
        NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
        self.window.makeKeyAndOrderFront(None);
    }

    pub fn content(&self) -> Retained<NSView> {
        self.window.contentView().unwrap()
    }

    pub fn add_button(&self) -> Retained<NSControl> {
        self.add.clone().into_super()
    }

    pub fn remove_button(&self) -> Retained<NSControl> {
        self.remove.clone().into_super()
    }

    /// Sets a choice or a slider as the user would, and returns the control
    pub fn control(&self, field: Field, value: isize) -> Retained<NSControl> {
        match &self.widgets[FIELDS.iter().position(|f| f.0 == field).unwrap()] {
            Widget::Choice(w) => {
                w.selectItemAtIndex(value);
                w.clone().into_super().into_super()
            }
            Widget::Slider(w, _) => {
                w.setDoubleValue(value as f64);
                w.clone().into_super()
            }
            _ => unreachable!(),
        }
    }

    /// Shows the settings of the selected pet
    pub fn refresh(&mut self, s: &Settings, login: bool) {
        self.selected = self.selected.min(s.pets.len().saturating_sub(1));
        self.tabs.setSegmentCount(s.pets.len() as isize);
        for (i, p) in s.pets.iter().enumerate() {
            self.tabs.setLabel_forSegment(&NSString::from_str(&p.name), i as isize);
            self.tabs.setSelected_forSegment(i == self.selected, i as isize);
        }
        self.add.setEnabled(s.can_add());
        self.remove.setEnabled(!s.pets.is_empty());
        self.login.setState(if login { NSControlStateValueOn } else { NSControlStateValueOff });
        for (widget, (field, _)) in self.widgets.iter().zip(FIELDS) {
            let enabled = field.enabled(s, self.selected);
            let value = field.get(s, self.selected);
            match (widget, value) {
                (Widget::Text(w), v) => {
                    w.setEnabled(enabled);
                    let text = if let Some(Value::Text(t)) = v { t } else { String::new() };
                    w.setStringValue(&NSString::from_str(&text));
                }
                (Widget::Check(w), v) => {
                    w.setEnabled(enabled);
                    w.setState(if v == Some(Value::Check(true)) { NSControlStateValueOn } else { NSControlStateValueOff });
                }
                (Widget::Choice(w), v) => {
                    w.setEnabled(enabled);
                    let index = if let Some(Value::Choice(Some(i))) = v { i as isize } else { -1 };
                    w.selectItemAtIndex(index);
                }
                (Widget::Color(w), v) => {
                    w.setEnabled(enabled);
                    if let Some(Value::Color(c)) = v {
                        let [r, g, b] = c.map(|v| v as f64 / 255.);
                        w.setColor(&NSColor::colorWithSRGBRed_green_blue_alpha(r, g, b, 1.));
                    }
                }
                (Widget::Slider(w, number), v) => {
                    w.setEnabled(enabled);
                    if let Some(Value::Slider(n)) = v {
                        w.setDoubleValue(n as f64);
                        number.setStringValue(&NSString::from_str(&n.to_string()));
                    }
                }
            }
        }
        match s.pets.get(self.selected) {
            Some(p) => {
                self.picture.layer.setHidden(false);
                if self.artist.set_look(p.look) {
                    self.picture.images.clear();
                }
                self.show_preview();
            }
            None => self.picture.layer.setHidden(true),
        }
    }

    fn show_preview(&mut self) {
        self.picture.show(&mut self.artist, preview_frame(self.ticks), false, 176., self.preview.bounds().size.width);
    }

    pub fn preview_tick(&mut self) {
        if self.window.isVisible() {
            self.ticks += 1;
            self.show_preview();
        }
    }

    /// What the user has set
    pub fn value_of(&self, field: Field) -> Option<Value> {
        let i = FIELDS.iter().position(|f| f.0 == field)?;
        Some(match &self.widgets[i] {
            Widget::Text(w) => Value::Text(w.stringValue().to_string()),
            Widget::Check(w) => Value::Check(w.state() == NSControlStateValueOn),
            Widget::Choice(w) => Value::Choice(usize::try_from(w.indexOfSelectedItem()).ok()),
            Widget::Color(w) => {
                let c = w.color().colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())?;
                Value::Color([c.redComponent(), c.greenComponent(), c.blueComponent()].map(|v| (v * 255.).round() as u8))
            }
            Widget::Slider(w, _) => Value::Slider(w.doubleValue().round() as u32),
        })
    }
}

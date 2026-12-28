// SPDX-License-Identifier: GPL-3.0-or-later
//! The pets for the GNOME extension. GNOME Shell runs only JavaScript, but that can run
//! WebAssembly, so the extension uses the same code as the other programs.
//!
//! JavaScript asks for room with `input`, writes text or numbers there, and calls a
//! function. Results are read from `output`. gnome/petcursor@chronnie/core.js hides that.
use petcursor_art::PRESETS;
use petcursor_brain::{anchor_and_scale, frame_name, World, MAX_PETS};
use petcursor_pets::{
    artist::{preview_frame, Artist, IMAGE_SIZE},
    settings::*,
};
use std::cell::RefCell;

struct State {
    input: Vec<u8>,
    output: Vec<u8>,
    settings: Settings,
    world: World,
    /// One for every pet in the settings
    artists: Vec<Artist>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        input: Vec::new(),
        output: Vec::new(),
        settings: Settings::default(),
        world: World::new(1),
        artists: Vec::new(),
    });
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

impl State {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.input).into_owned()
    }
    fn numbers(&self) -> Vec<f64> {
        self.input.chunks(8).filter_map(|c| Some(f64::from_le_bytes(c.try_into().ok()?))).collect()
    }
    fn answer(&mut self, text: String) -> usize {
        self.output = text.into_bytes();
        self.output.len()
    }
}

/// Room for `size` bytes
#[no_mangle]
pub extern "C" fn input(size: usize) -> *mut u8 {
    with(|s| {
        s.input.clear();
        s.input.resize(size, 0);
        s.input.as_mut_ptr()
    })
}
#[no_mangle]
pub extern "C" fn output() -> *const u8 {
    with(|s| s.output.as_ptr())
}

// ---- settings ----

/// The text of the settings file, or nothing for the default
#[no_mangle]
pub extern "C" fn load() {
    with(|s| s.settings = if s.input.is_empty() { Settings::default() } else { Settings::parse(&s.text()) })
}
#[no_mangle]
pub extern "C" fn save() -> usize {
    with(|s| s.answer(s.settings.text()))
}
#[no_mangle]
pub extern "C" fn pet_count() -> usize {
    with(|s| s.settings.pets.len())
}
#[no_mangle]
pub extern "C" fn can_add() -> bool {
    with(|s| s.settings.can_add())
}
#[no_mangle]
pub extern "C" fn add() -> usize {
    with(|s| s.settings.add())
}
#[no_mangle]
pub extern "C" fn remove(pet: usize) {
    with(|s| {
        if pet < s.settings.pets.len() {
            s.settings.pets.remove(pet);
        }
    })
}

/// A line for every field: label, kind and what there is to choose from, between tabs
#[no_mangle]
pub extern "C" fn fields() -> usize {
    let line = |(field, label): &(Field, &str)| match field.control() {
        Control::Text => format!("{label}\ttext"),
        Control::Check => format!("{label}\tcheck"),
        Control::Color => format!("{label}\tcolor"),
        Control::Choice(titles) => format!("{label}\tchoice\t{}", titles.join("\t")),
        Control::Slider(from, to) => format!("{label}\tslider\t{from}\t{to}"),
    };
    with(|s| s.answer(FIELDS.iter().map(line).collect::<Vec<_>>().join("\n")))
}
/// The value as text: 0 or 1 for a check, the index of a choice, red,green,blue for a color
#[no_mangle]
pub extern "C" fn get(field: usize, pet: usize) -> usize {
    with(|s| {
        let text = match FIELDS.get(field).and_then(|f| f.0.get(&s.settings, pet)) {
            Some(Value::Text(t)) => t,
            Some(Value::Check(on)) => (on as u8).to_string(),
            Some(Value::Choice(i)) => i.to_string(),
            Some(Value::Color([r, g, b])) => format!("{r},{g},{b}"),
            Some(Value::Slider(n)) => n.to_string(),
            None => String::new(),
        };
        s.answer(text)
    })
}
#[no_mangle]
pub extern "C" fn set(field: usize, pet: usize) {
    with(|s| {
        let text = s.text();
        let Some((field, _)) = FIELDS.get(field) else { return };
        let value = match field.control() {
            Control::Text => Some(Value::Text(text)),
            Control::Check => Some(Value::Check(text == "1")),
            Control::Choice(_) => text.parse().ok().map(Value::Choice),
            Control::Color => {
                let parts: Vec<u8> = text.split(',').filter_map(|p| p.parse().ok()).collect();
                <[u8; 3]>::try_from(parts).ok().map(Value::Color)
            }
            Control::Slider(..) => text.parse().ok().map(Value::Slider),
        };
        if let Some(value) = value {
            field.set(&mut s.settings, pet, value);
        }
    })
}
#[no_mangle]
pub extern "C" fn enabled(field: usize, pet: usize) -> bool {
    with(|s| FIELDS.get(field).is_some_and(|f| f.0.enabled(&s.settings, pet)))
}

// ---- pets on the screen ----

#[no_mangle]
pub extern "C" fn seed(seed: f64) {
    with(|s| s.world = World::new(seed as u64))
}
/// Eight numbers for every screen, see `World::set_screens`
#[no_mangle]
pub extern "C" fn screens() {
    with(|s| {
        let list: Vec<[f64; 8]> = s.numbers().chunks(8).filter_map(|c| c.try_into().ok()).collect();
        s.world.set_screens(&list);
    })
}
/// Brings the pets in line with the settings. Returns a bit for every pet in the
/// settings whose images have changed.
#[no_mangle]
pub extern "C" fn apply(scale: f64) -> u32 {
    with(|s| {
        s.world.configure(&s.settings.for_brain(scale), s.settings.distance as f64 * scale);
        let mut changed = 0;
        s.artists.truncate(s.settings.pets.len());
        for (i, p) in s.settings.pets.iter().enumerate().take(MAX_PETS) {
            match s.artists.get_mut(i) {
                Some(a) => changed |= (a.set_look(p.look) as u32) << i,
                None => {
                    s.artists.push(Artist::new(p.look));
                    changed |= 1 << i;
                }
            }
        }
        changed
    })
}
#[no_mangle]
pub extern "C" fn press(pet: usize, x: f64, y: f64) {
    with(|s| s.world.press(pet, x, y))
}
/// Seven 32 bit numbers for every pet on the screen: its place in the settings, frame,
/// mirrored, x, y, interactive, size. Then one for whether all are asleep.
#[no_mangle]
pub extern "C" fn step(dt: f64, x: f64, y: f64, down: bool, scale: f64) -> usize {
    with(|s| {
        let step = s.world.step(dt, x, y, down);
        s.output.clear();
        for ((i, p), v) in s.settings.visible().zip(&step.pets) {
            let size = (p.size as f64 * scale).round() as i32;
            for n in [i as i32, v.frame as i32, v.mirrored as i32, v.x, v.y, v.interactive as i32, size] {
                s.output.extend(n.to_le_bytes());
            }
        }
        s.output.extend((step.all_asleep as i32).to_le_bytes());
        s.output.len()
    })
}

/// Draws a frame of a pet into the output, as RGBA. Returns whether to mirror it.
#[no_mangle]
pub extern "C" fn draw(pet: usize, frame: usize) -> bool {
    with(|s| {
        let look = s.settings.pets.get(pet).map_or(PRESETS[0].1, |p| p.look);
        while s.artists.len() <= pet.min(MAX_PETS - 1) {
            s.artists.push(Artist::new(look));
        }
        let artist = &mut s.artists[pet.min(MAX_PETS - 1)];
        artist.set_look(look);
        let (pixels, mirrored) = artist.image(frame);
        s.output = pixels.iter().flat_map(|p| p.to_le_bytes()).collect();
        mirrored
    })
}
#[no_mangle]
pub extern "C" fn image_size() -> usize {
    IMAGE_SIZE
}
#[no_mangle]
pub extern "C" fn frame_anchor(frame: usize) -> f64 {
    anchor_and_scale(frame_name(frame).0).0
}
#[no_mangle]
pub extern "C" fn frame_scale(frame: usize) -> f64 {
    anchor_and_scale(frame_name(frame).0).1
}
#[no_mangle]
pub extern "C" fn preview(tick: usize) -> usize {
    preview_frame(tick)
}

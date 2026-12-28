// SPDX-License-Identifier: GPL-3.0-or-later
//! The settings, how they are stored, and what the settings window shows. Every program
//! draws the same list of controls, each with those of its own system.
use petcursor_art::{Ears, Look, Pattern, Rgb, Species, PRESETS};
use petcursor_brain::{Pet, Place, MAX_PETS};
use std::{fs, path::PathBuf};

pub const SIZES: (u32, u32) = (48, 192);
pub const DISTANCES: (u32, u32) = (80, 320);
const NAME_LENGTH: usize = 24;

#[derive(Clone, Debug, PartialEq)]
pub struct PetSettings {
    pub name: String,
    pub shown: bool,
    pub look: Look,
    pub size: u32,
    pub place: Place,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub pets: Vec<PetSettings>,
    /// How far from the pointer the pets sit down
    pub distance: u32,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { pets: vec![PetSettings::preset(0), PetSettings::preset(1)], distance: 150 }
    }
}

impl PetSettings {
    fn preset(i: usize) -> PetSettings {
        PetSettings { name: PRESETS[i].0.into(), shown: true, look: PRESETS[i].1, size: 96, place: Place::Around }
    }
}

/// Names for the file, and titles for the window
const PLACES: [(&str, &str, Place); 9] = [
    ("around", "Around the pointer", Place::Around),
    ("left", "Left of the pointer", Place::Left),
    ("right", "Right of the pointer", Place::Right),
    ("above", "Above the pointer", Place::Above),
    ("below", "Below the pointer", Place::Below),
    ("top-left", "Lives in the top left corner", Place::TopLeft),
    ("top-right", "Lives in the top right corner", Place::TopRight),
    ("bottom-left", "Lives in the bottom left corner", Place::BottomLeft),
    ("bottom-right", "Lives in the bottom right corner", Place::BottomRight),
];
const SPECIES: [(&str, &str, Species); 2] = [("cat", "Cat", Species::Cat), ("dog", "Dog", Species::Dog)];
const PATTERNS: [(&str, &str, Pattern); 3] =
    [("tabby", "Stripes", Pattern::Tabby), ("solid", "One color", Pattern::Solid), ("patches", "Patches", Pattern::Patches)];
const EARS: [(&str, &str, Ears); 3] =
    [("upright", "Upright", Ears::Upright), ("folded", "Folded", Ears::Folded), ("floppy", "Floppy", Ears::Floppy)];

type Choices<T> = [(&'static str, &'static str, T)];
fn key_of<T: PartialEq>(list: &Choices<T>, value: T) -> &'static str {
    list.iter().find(|c| c.2 == value).map_or("", |c| c.0)
}
fn index_of<T: PartialEq>(list: &Choices<T>, value: T) -> usize {
    list.iter().position(|c| c.2 == value).unwrap_or(0)
}
fn titles<T>(list: &Choices<T>) -> Vec<&'static str> {
    list.iter().map(|c| c.1).collect()
}

// ---- the file ----

/// Where to save pictures of the rehearsal; see `rehearse`
pub fn snapshot_name() -> Option<String> {
    std::env::var_os("PETCURSOR_CONFIG").and(std::env::var("PETCURSOR_SNAPSHOT").ok())
}

fn hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}
fn from_hex(s: &str) -> Option<Rgb> {
    let n = u32::from_str_radix(s.strip_prefix('#').filter(|s| s.len() == 6)?, 16).ok()?;
    Some([(n >> 16) as u8, (n >> 8) as u8, n as u8])
}

impl Settings {
    fn path() -> Option<PathBuf> {
        if let Some(folder) = std::env::var_os("PETCURSOR_CONFIG") {
            return Some(PathBuf::from(folder).join("settings.txt"));
        }
        #[cfg(windows)]
        let folder = PathBuf::from(std::env::var_os("APPDATA")?);
        #[cfg(not(windows))]
        let folder = PathBuf::from(std::env::var_os("HOME")?).join("Library/Application Support");
        Some(folder.join("PetCursor/settings.txt"))
    }

    pub fn load() -> Settings {
        Self::path().and_then(|p| fs::read_to_string(p).ok()).map_or_else(Settings::default, |s| Settings::parse(&s))
    }

    /// Writes a new file first, so that a crash cannot leave half of one
    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::path().ok_or(std::io::ErrorKind::NotFound)?;
        fs::create_dir_all(path.parent().unwrap())?;
        let new = path.with_extension("new");
        fs::write(&new, self.text())?;
        fs::rename(new, path)
    }

    /// What the file contains
    pub fn text(&self) -> String {
        let mut out = format!("# PetCursor settings\ndistance = {}\n", self.distance);
        for p in &self.pets {
            let l = &p.look;
            out += &format!(
                "\n[pet]\nname = {}\nshown = {}\nspecies = {}\npattern = {}\nears = {}\nmain = {}\nsecond = {}\nlight = {}\nroundness = {}\nsize = {}\nplace = {}\n",
                p.name,
                p.shown,
                key_of(&SPECIES, l.species),
                key_of(&PATTERNS, l.pattern),
                key_of(&EARS, l.ears),
                hex(l.main),
                hex(l.second),
                hex(l.light),
                l.roundness,
                p.size,
                key_of(&PLACES, p.place),
            );
        }
        out
    }

    /// Skips whatever it does not understand
    pub fn parse(text: &str) -> Settings {
        let mut s = Settings { pets: Vec::new(), ..Settings::default() };
        for line in text.lines().map(str::trim) {
            if line == "[pet]" {
                if s.pets.len() == MAX_PETS {
                    break;
                }
                s.pets.push(PetSettings::preset(0));
                continue;
            }
            let Some((key, value)) = line.split_once('=').map(|(k, v)| (k.trim(), v.trim())) else { continue };
            let Some(p) = s.pets.last_mut() else {
                if let ("distance", Ok(n)) = (key, value.parse::<u32>()) {
                    s.distance = n.clamp(DISTANCES.0, DISTANCES.1);
                }
                continue;
            };
            fn pick<T: Copy>(list: &Choices<T>, value: &str, to: &mut T) {
                if let Some(c) = list.iter().find(|c| c.0 == value) {
                    *to = c.2
                }
            }
            let number = |to: &mut u32, range: (u32, u32)| {
                if let Ok(n) = value.parse::<u32>() {
                    *to = n.clamp(range.0, range.1)
                }
            };
            let color = |to: &mut Rgb| *to = from_hex(value).unwrap_or(*to);
            match key {
                "name" => p.name = clean_name(value),
                "shown" => p.shown = value != "false",
                "species" => pick(&SPECIES, value, &mut p.look.species),
                "pattern" => pick(&PATTERNS, value, &mut p.look.pattern),
                "ears" => pick(&EARS, value, &mut p.look.ears),
                "place" => pick(&PLACES, value, &mut p.place),
                "main" => color(&mut p.look.main),
                "second" => color(&mut p.look.second),
                "light" => color(&mut p.look.light),
                "size" => number(&mut p.size, SIZES),
                "roundness" => {
                    let mut n = p.look.roundness as u32;
                    number(&mut n, (0, 100));
                    p.look.roundness = n as u8
                }
                _ => {}
            }
        }
        s
    }

    /// The pets on the screen, with their place in the list
    pub fn visible(&self) -> impl Iterator<Item = (usize, &PetSettings)> {
        self.pets.iter().enumerate().filter(|p| p.1.shown)
    }

    /// For the brain; `scale` is the number of pixels in a point
    pub fn for_brain(&self, scale: f64) -> Vec<Pet> {
        self.visible().map(|(_, p)| Pet { size: (p.size as f64 * scale).round(), place: p.place }).collect()
    }

    pub fn can_add(&self) -> bool {
        self.pets.len() < MAX_PETS
    }

    /// Adds a pet that looks different from the others, and returns its place in the list
    pub fn add(&mut self) -> usize {
        // A dog first, because there are two cats to begin with
        let order = [6, 7, 1, 0, 8, 2];
        let new = order.into_iter().find(|&i| self.pets.iter().all(|p| p.look != PRESETS[i].1)).unwrap_or(0);
        if self.can_add() {
            self.pets.push(PetSettings::preset(new));
        }
        self.pets.len() - 1
    }
}

fn clean_name(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).take(NAME_LENGTH).collect::<String>().trim().to_string()
}

// ---- the window ----

/// A control of the settings window that changes the selected pet, or all of them
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Name,
    Shown,
    Preset,
    Species,
    Pattern,
    Ears,
    Main,
    Second,
    Light,
    Roundness,
    Size,
    Place,
    Distance,
}

pub enum Control {
    Text,
    Check,
    Choice(Vec<&'static str>),
    Color,
    Slider(u32, u32),
}

/// The first choice of `Field::Preset`, for looks that are not a preset. Choosing it
/// changes nothing.
const OWN_LOOK: &str = "Your own";

/// From top to bottom, with their labels
pub const FIELDS: [(Field, &str); 13] = [
    (Field::Name, "Name"),
    (Field::Shown, "Show on the screen"),
    (Field::Preset, "Look"),
    (Field::Species, "Animal"),
    (Field::Pattern, "Coat"),
    (Field::Main, "Main color"),
    (Field::Second, "Second color"),
    (Field::Light, "Belly and paws"),
    (Field::Ears, "Ears"),
    (Field::Roundness, "Round face"),
    (Field::Size, "Size"),
    (Field::Place, "Place"),
    (Field::Distance, "Distance (all pets)"),
];

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Check(bool),
    Choice(usize),
    Color(Rgb),
    Slider(u32),
}

impl Field {
    pub fn control(self) -> Control {
        match self {
            Field::Name => Control::Text,
            Field::Shown => Control::Check,
            Field::Preset => Control::Choice([OWN_LOOK].into_iter().chain(PRESETS.iter().map(|p| p.0)).collect()),
            Field::Species => Control::Choice(titles(&SPECIES)),
            Field::Pattern => Control::Choice(titles(&PATTERNS)),
            Field::Ears => Control::Choice(titles(&EARS)),
            Field::Place => Control::Choice(titles(&PLACES)),
            Field::Main | Field::Second | Field::Light => Control::Color,
            Field::Roundness => Control::Slider(0, 100),
            Field::Size => Control::Slider(SIZES.0, SIZES.1),
            Field::Distance => Control::Slider(DISTANCES.0, DISTANCES.1),
        }
    }

    /// None if there is no such pet
    pub fn get(self, s: &Settings, pet: usize) -> Option<Value> {
        if self == Field::Distance {
            return Some(Value::Slider(s.distance));
        }
        let p = s.pets.get(pet)?;
        Some(match self {
            Field::Name => Value::Text(p.name.clone()),
            Field::Shown => Value::Check(p.shown),
            Field::Preset => Value::Choice(PRESETS.iter().position(|q| q.1 == p.look).map_or(0, |i| i + 1)),
            Field::Species => Value::Choice(index_of(&SPECIES, p.look.species)),
            Field::Pattern => Value::Choice(index_of(&PATTERNS, p.look.pattern)),
            Field::Ears => Value::Choice(index_of(&EARS, p.look.ears)),
            Field::Place => Value::Choice(index_of(&PLACES, p.place)),
            Field::Main => Value::Color(p.look.main),
            Field::Second => Value::Color(p.look.second),
            Field::Light => Value::Color(p.look.light),
            Field::Roundness => Value::Slider(p.look.roundness as u32),
            Field::Size => Value::Slider(p.size),
            Field::Distance => return None,
        })
    }

    pub fn set(self, s: &mut Settings, pet: usize, value: Value) {
        if let (Field::Distance, Value::Slider(n)) = (self, &value) {
            s.distance = (*n).clamp(DISTANCES.0, DISTANCES.1);
            return;
        }
        let Some(p) = s.pets.get_mut(pet) else { return };
        match (self, value) {
            (Field::Name, Value::Text(t)) => p.name = clean_name(&t),
            (Field::Shown, Value::Check(on)) => p.shown = on,
            (Field::Preset, Value::Choice(i)) if (1..=PRESETS.len()).contains(&i) => {
                let i = i - 1;
                // A pet named after its look gets the new name, one with its own name keeps it
                if p.name.is_empty() || PRESETS.iter().any(|q| q.0 == p.name) {
                    p.name = PRESETS[i].0.into();
                }
                p.look = PRESETS[i].1;
            }
            (Field::Species, Value::Choice(i)) if i < SPECIES.len() => p.look.species = SPECIES[i].2,
            (Field::Pattern, Value::Choice(i)) if i < PATTERNS.len() => p.look.pattern = PATTERNS[i].2,
            (Field::Ears, Value::Choice(i)) if i < EARS.len() => p.look.ears = EARS[i].2,
            (Field::Place, Value::Choice(i)) if i < PLACES.len() => p.place = PLACES[i].2,
            (Field::Main, Value::Color(c)) => p.look.main = c,
            (Field::Second, Value::Color(c)) => p.look.second = c,
            (Field::Light, Value::Color(c)) => p.look.light = c,
            (Field::Roundness, Value::Slider(n)) => p.look.roundness = n.min(100) as u8,
            (Field::Size, Value::Slider(n)) => p.size = n.clamp(SIZES.0, SIZES.1),
            _ => {}
        }
    }

    /// Whether it makes a difference for this pet
    pub fn enabled(self, s: &Settings, pet: usize) -> bool {
        if self == Field::Distance {
            return true;
        }
        let Some(p) = s.pets.get(pet) else { return false };
        self != Field::Second || p.look.pattern == Pattern::Patches || p.look.ears == Ears::Floppy
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_comes_back_the_same() {
        let mut s = Settings::default();
        s.add();
        assert!(!s.can_add());
        assert_eq!(s.pets[2].look.species, Species::Dog);
        for (i, (field, _)) in FIELDS.iter().enumerate() {
            let value = match field.control() {
                Control::Text => Value::Text("Miu = Mèo [1] #".into()),
                Control::Check => Value::Check(false),
                Control::Choice(c) => Value::Choice(c.len() - 1),
                Control::Color => Value::Color([i as u8, 200, 7]),
                Control::Slider(a, b) => Value::Slider((a + b) / 2),
            };
            field.set(&mut s, 1, value.clone());
            assert_eq!(field.get(&s, 1), Some(value), "{field:?}");
        }
        assert_eq!(Settings::parse(&s.text()), s);
        assert_eq!(s.visible().map(|p| p.0).collect::<Vec<_>>(), [0, 2]);
    }

    #[test]
    fn a_broken_file_does_no_harm() {
        assert_eq!(Settings::parse("").pets.len(), 0);
        let s =
            Settings::parse("distance = 9999\nx\n[pet]\nsize = -4\nmain = #12\nears = big\nroundness = 300\n[pet]\n[pet]\n[pet]\n[pet]");
        assert_eq!((s.distance, s.pets.len()), (DISTANCES.1, MAX_PETS));
        assert_eq!(s.pets[0], PetSettings { look: Look { roundness: 100, ..PRESETS[0].1 }, ..PetSettings::preset(0) });
    }

    #[test]
    fn names_follow_the_look() {
        let mut s = Settings::default();
        Field::Preset.set(&mut s, 0, Value::Choice(8));
        assert_eq!(s.pets[0].name, "Corgi");
        Field::Name.set(&mut s, 0, Value::Text("Rex\n".into()));
        Field::Preset.set(&mut s, 0, Value::Choice(3));
        assert_eq!(s.pets[0].name, "Rex");
    }
}

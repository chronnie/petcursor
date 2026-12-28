// SPDX-License-Identifier: GPL-3.0-or-later
//! The pets and the screens they live on. No dependencies and no system calls: the
//! programs feed in time and the pointer, and draw what comes out.
pub mod cat;
pub mod companion;
use cat::*;
use companion::Other;
pub use companion::Place;

pub const MAX_PETS: usize = 3;

/// What the brain has to know about a pet
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pet {
    pub size: f64,
    pub place: Place,
}

/// How to show one pet right now
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct PetView {
    pub mirrored: bool,
    /// The pointer is on the pet's body, so its window should take clicks
    pub interactive: bool,
    pub frame: u16,
    /// Center of the pet
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Step {
    pub pets: Vec<PetView>,
    /// Nothing moves, so the next step may come later
    pub all_asleep: bool,
}

struct Slot {
    pet: Pet,
    /// Runs straight at the pointer
    leader: bool,
    cat: Cat,
    /// Waits for a pet that it would push into a corner: where the pointer was, and for
    /// how long it goes on waiting
    waiting: Option<(Pt, f64)>,
}

pub struct World {
    screens: Screens,
    rest_distance: f64,
    seed: u64,
    slots: Vec<Slot>,
}

/// The part of the pet's box that takes clicks
const HIT_SIZE: f64 = 0.4;

impl World {
    pub fn new(seed: u64) -> World {
        let screens = Screens { list: vec![[0., 0., 1280., 720., 0., 0., 1280., 720.]] };
        World { screens, rest_distance: 150., seed: seed % 2147483646 + 1, slots: Vec::new() }
    }

    /// Full area then work area of every screen, the main one first
    pub fn set_screens(&mut self, list: &[[f64; 8]]) {
        if !list.is_empty() {
            self.screens.list = list.to_vec();
        }
    }

    /// The pets, in order: each keeps away from those before it. One that stays the same
    /// goes on with what it does, and one that changes stays where it is.
    pub fn configure(&mut self, pets: &[Pet], rest_distance: f64) {
        let moved = rest_distance != self.rest_distance;
        self.rest_distance = rest_distance;
        self.slots.truncate(pets.len().min(MAX_PETS));
        for (i, &pet) in pets.iter().take(MAX_PETS).enumerate() {
            let leader = i == 0 && pet.place == Place::Around;
            let old = self.slots.get(i);
            if !moved && old.is_some_and(|s| s.pet == pet && s.leader == leader) {
                continue;
            }
            let main = self.screens.list[0];
            let b = self.screens.at(main[0] + 1., main[1] + 1., pet.size);
            let start = match i {
                0 => Pt { x: (b.left + b.right) / 2., y: (b.top + b.bottom) / 2. },
                1 => Pt { x: b.right, y: b.bottom },
                _ => Pt { x: b.left, y: b.bottom },
            };
            let p = old.map_or(start, |s| s.cat.p);
            let rng = Rng((self.seed + i as u64 * 7919) % 2147483646 + 1);
            let cat = match leader {
                true => Cat::new(pet.size, rest_distance, p, rng),
                false => Cat::companion(pet.size, rest_distance, pet.place, p, rng),
            };
            let slot = Slot { pet, leader, cat, waiting: None };
            match self.slots.get_mut(i) {
                Some(s) => *s = slot,
                None => self.slots.push(slot),
            }
        }
    }

    /// The left button went down on a pet; its release is seen by `step`
    pub fn press(&mut self, pet: usize, x: f64, y: f64) {
        if let Some(s) = self.slots.get_mut(pet) {
            s.cat.press(Pt { x, y });
        }
    }

    pub fn step(&mut self, dt: f64, x: f64, y: f64, button_down: bool) -> Step {
        let pointer = Pt { x, y };
        let before: Vec<Pt> = self.slots.iter().map(|s| s.cat.p).collect();
        let mut out = Step { pets: Vec::with_capacity(self.slots.len()), all_asleep: true };
        let mut others: Vec<Other> = Vec::with_capacity(self.slots.len());
        for slot in &mut self.slots {
            let c = &mut slot.cat;
            let half = slot.pet.size * HIT_SIZE / 2.;
            let over = |c: &Cat| (x - c.p.x).abs() < half && (y - c.p.y).abs() < half;
            if c.pressing && !button_down {
                c.release(pointer, &self.screens);
            }
            let hovered = c.state == State::SulkSleep && over(c);
            if let Some((at, left)) = &mut slot.waiting {
                *left -= dt;
                if *left <= 0. || dist(*at, pointer) > 30. || c.pressing {
                    slot.waiting = None;
                }
            }
            // While it waits, it sits where it is, as if the pointer were next to it
            let goal = match slot.waiting {
                Some(_) => Pt { x: c.p.x + if c.left { -1. } else { 1. }, y: c.p.y },
                None => pointer,
            };
            if slot.leader {
                c.tick(dt, goal, hovered, &self.screens);
            } else {
                c.step(dt, goal, hovered, &others, &self.screens);
            }
            others.push(c.as_other());
        }
        self.prevent_jumps(&before, pointer);
        for slot in &self.slots {
            let c = &slot.cat;
            let half = slot.pet.size * HIT_SIZE / 2.;
            let over = |c: &Cat| (x - c.p.x).abs() < half && (y - c.p.y).abs() < half;
            if c.state != State::Sleep || c.pressing {
                out.all_asleep = false;
            }
            let first: usize = SPRITES[..c.sprite].iter().map(|s| s.1).sum();
            out.pets.push(PetView {
                mirrored: c.mirrored(),
                interactive: over(c) || c.pressing,
                frame: (first + c.frame) as u16,
                x: (c.p.x + 0.5).floor() as i32,
                y: (c.p.y + 0.5).floor() as i32,
            });
        }
        out
    }

    /// To keep its distance, a pet in a corner may have to jump over the one that comes at
    /// it. Then that one waits instead, unless the user moves it.
    fn prevent_jumps(&mut self, before: &[Pt], pointer: Pt) {
        let calm = |c: &Cat| !matches!(c.state, State::Held | State::Thrown | State::Landed | State::Avoid | State::SulkSleep);
        // Undoing one jump can cause the next one
        for _ in 0..MAX_PETS {
            let jumped = |i: &usize| calm(&self.slots[*i].cat) && dist(self.slots[*i].cat.p, before[*i]) > self.slots[*i].pet.size * 0.25;
            let Some(i) = (0..self.slots.len()).find(jumped) else { return };
            // It stays where it was, and so do those that are too close to that, and those
            // that are too close to where they were
            let mut back = vec![i];
            let mut next = 0;
            while let Some(&b) = back.get(next) {
                next += 1;
                for k in 0..self.slots.len() {
                    let reach = (self.slots[k].pet.size + self.slots[b].pet.size) / 2. * companion::NEAREST;
                    if !back.contains(&k) && dist(self.slots[k].cat.p, before[b]) < reach {
                        back.push(k);
                    }
                }
            }
            if back.iter().any(|&k| !calm(&self.slots[k].cat)) {
                return;
            }
            for k in back {
                self.slots[k].cat.p = before[k];
                self.slots[k].waiting = Some((pointer, 2.));
            }
        }
    }

    /// How far the two closest pets are from overlapping, in pixels
    pub fn smallest_gap(&self) -> f64 {
        let mut gap = f64::INFINITY;
        for (i, a) in self.slots.iter().enumerate() {
            for b in &self.slots[..i] {
                gap = gap.min(dist(a.cat.p, b.cat.p) - (a.pet.size + b.pet.size) / 2.);
            }
        }
        gap
    }
}

pub fn frame_count() -> usize {
    SPRITES.iter().map(|s| s.1).sum()
}

/// The sprite a frame belongs to, and its index there
pub fn frame_name(mut i: usize) -> (&'static str, usize) {
    for (name, count) in SPRITES {
        if i < count {
            return (name, i);
        }
        i -= count;
    }
    ("groom", 0)
}

/// The sprites were drawn at slightly different scales. Returns the height, as a
/// part of the frame, that stays in place when scaling (the paws on the ground, or
/// the scruff of a held cat), and the scale. Same values as assets/scales.json.
pub fn anchor_and_scale(sprite: &str) -> (f64, f64) {
    let scale = match sprite {
        "sleep" | "stretch" => 1.06,
        "sad" | "pet" => 1.17,
        "held" => 1.03,
        "right" | "left" | "up-left" | "up-right" => 1.1,
        "down-right" | "down-left" => 1.05,
        "south-southeast" | "south-southwest" | "sleep-ear" => 1.13,
        "down" => 1.22,
        "up" => 1.08,
        "swipe" | "roll" => 1.2,
        "tumble" => 1.16,
        "jump" => 1.18,
        "turn" => 1.24,
        "happy-pet" => 1.12,
        "hunt" => 1.48,
        _ => 1.0,
    };
    (if sprite == "held" { 0.5 - HELD_OFFSET / BASE_SIZE } else { 300. / 384. }, scale)
}

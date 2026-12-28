// SPDX-License-Identifier: GPL-3.0-or-later
//! Both cats and the screens they live on. No dependencies and no system calls:
//! the shells feed in time and the pointer, and draw what comes out.
pub mod cat;
use cat::*;

/// How to show one cat right now
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct CatView {
    pub enabled: bool,
    pub mirrored: bool,
    /// The pointer is on the cat's body, so its window should take clicks
    pub interactive: bool,
    pub frame: u16,
    /// Center of the cat
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Step {
    /// Ginger, then calico
    pub cats: [CatView; 2],
    /// Nothing moves, so the next step may come later
    pub all_asleep: bool,
}

pub struct World {
    screens: Screens,
    rest_distance: f64,
    seed: u64,
    cats: [Option<Cat>; 2],
}

/// The part of the cat's box that takes clicks
const HIT_SIZE: f64 = 0.4;

impl World {
    pub fn new(seed: u64) -> World {
        let screens = Screens { list: vec![[0., 0., 1280., 720., 0., 0., 1280., 720.]], size: 96. };
        World { screens, rest_distance: 150., seed: seed % 2147483646 + 1, cats: [None, None] }
    }

    /// Full area then work area of every screen, the main one first
    pub fn set_screens(&mut self, list: &[[f64; 8]]) {
        if !list.is_empty() {
            self.screens.list = list.to_vec();
        }
    }

    pub fn configure(&mut self, size: f64, rest_distance: f64, enabled: [bool; 2]) {
        let changed = size != self.screens.size || rest_distance != self.rest_distance;
        self.screens.size = size;
        self.rest_distance = rest_distance;
        for (i, slot) in self.cats.iter_mut().enumerate() {
            if !enabled[i] {
                *slot = None;
            } else if changed || slot.is_none() {
                let main = self.screens.list[0];
                let b = self.screens.at(main[0] + 1., main[1] + 1.);
                let rng = Rng((self.seed + i as u64 * 7919) % 2147483646 + 1);
                let center = Pt { x: (b.left + b.right) / 2., y: (b.top + b.bottom) / 2. };
                let corner = Pt { x: b.right, y: b.bottom };
                *slot = Some(if i == 0 {
                    Cat::ginger(size, rest_distance, center, rng)
                } else {
                    Cat::calico(size, rest_distance, corner, rng)
                });
            }
        }
    }

    /// The left button went down on a cat; its release is seen by `step`
    pub fn press(&mut self, cat: usize, x: f64, y: f64) {
        if let Some(c) = self.cats.get_mut(cat).and_then(|c| c.as_mut()) {
            c.press(Pt { x, y });
        }
    }

    pub fn step(&mut self, dt: f64, x: f64, y: f64, button_down: bool) -> Step {
        let pointer = Pt { x, y };
        let half = self.screens.size * HIT_SIZE / 2.;
        let mut out = Step { all_asleep: true, ..Default::default() };
        for i in 0..2 {
            let ginger = if i == 1 { self.cats[0].as_ref().map(|c| (c.p, c.stop())) } else { None };
            let Some(c) = self.cats[i].as_mut() else { continue };
            let over = |c: &Cat| (x - c.p.x).abs() < half && (y - c.p.y).abs() < half;
            if c.pressing && !button_down {
                c.release(pointer, &self.screens);
            }
            let hovered = c.state == State::SulkSleep && over(c);
            if i == 0 {
                c.tick(dt, pointer, hovered, &self.screens);
            } else {
                c.step(dt, pointer, hovered, ginger, &self.screens);
            }
            if c.state != State::Sleep || c.pressing {
                out.all_asleep = false;
            }
            let first: usize = SPRITES[..c.sprite].iter().map(|s| s.1).sum();
            out.cats[i] = CatView {
                enabled: true,
                mirrored: c.mirrored(),
                interactive: over(c) || c.pressing,
                frame: (first + c.frame) as u16,
                x: (c.p.x + 0.5).floor() as i32,
                y: (c.p.y + 0.5).floor() as i32,
            };
        }
        out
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

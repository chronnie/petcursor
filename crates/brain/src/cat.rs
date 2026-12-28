// SPDX-License-Identifier: GPL-3.0-or-later
//! How the cats behave. A port of catBrain.js from Eye and Mouse Extended
//! (c) alexeylovchikov, and of calicoBrain.js from this repository.
//! Coordinates have their origin at the top left, with y pointing down.
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pt {
    pub x: f64,
    pub y: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct Bounds {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

const DIRS: [(f64, usize); 12] = [
    (0., 5),
    (45., 6),
    (67.5, 7),
    (90., 8),
    (112.5, 9),
    (135., 10),
    (180., 11),
    (225., 12),
    (247.5, 13),
    (270., 14),
    (292.5, 15),
    (315., 16),
];
pub const SPRITES: [(&str, usize); 26] = [
    ("groom", 8),
    ("sleep", 2),
    ("sad", 2),
    ("held", 2),
    ("pet", 8),
    ("right", 4),
    ("down-right", 4),
    ("south-southeast", 4),
    ("down", 4),
    ("south-southwest", 4),
    ("down-left", 4),
    ("left", 4),
    ("up-left", 4),
    ("north-northwest", 4),
    ("up", 4),
    ("north-northeast", 4),
    ("up-right", 4),
    ("swipe", 8),
    ("tumble", 8),
    ("roll", 8),
    ("jump", 8),
    ("sleep-ear", 5),
    ("stretch", 12),
    ("turn", 8),
    ("happy-pet", 8),
    ("hunt", 14),
];
const GROOM: usize = 0;
const SLEEP: usize = 1;
const SAD: usize = 2;
const HELD: usize = 3;
const PET: usize = 4;
const SWIPE: usize = 17;
const TUMBLE: usize = 18;
const SLEEP_EAR: usize = 21;
const STRETCH: usize = 22;
const TURN: usize = 23;
const HAPPY: usize = 24;
const HUNT: usize = 25;
const REACTIONS: [[f64; 8]; 4] = [
    [0.10, 0.10, 0.15, 0.08, 0.08, 0.09, 0.12, 0.16],
    [0.11, 0.10, 0.22, 0.14, 0.10, 0.10, 0.24, 0.16],
    [0.10, 0.12, 0.13, 0.12, 0.22, 0.12, 0.12, 0.15],
    [0.09, 0.10, 0.13, 0.09, 0.15, 0.09, 0.12, 0.13],
];
const D_EAR: [f64; 5] = [0.12, 0.09, 0.18, 0.13, 0.14];
const D_STRETCH: [f64; 12] = [0.13, 0.13, 0.13, 0.15, 0.15, 0.15, 0.16, 0.22, 0.15, 0.13, 0.12, 0.14];
const D_TURN: [f64; 8] = [0.055; 8];
const D_HAPPY: [f64; 8] = [0.15, 0.15, 0.13, 0.18, 0.18, 0.18, 0.16, 0.22];
const POUNCE: [f64; 7] = [0.075, 0.075, 0.09, 0.09, 0.08, 0.10, 0.15];
pub const BASE_SIZE: f64 = 128.;
pub const HELD_OFFSET: f64 = 28.;
const WAKE_MARGIN: f64 = 28.;
const GROOM_TIME: f64 = 8. * 2. / 4.;
const FLEE_SECONDS: f64 = 0.65;
const SAD_SECONDS: f64 = 2.5;
const PET_ORDER: [usize; 11] = [0, 1, 2, 3, 4, 2, 3, 4, 5, 6, 7];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum State {
    Run,
    Groom,
    Sleep,
    Held,
    Thrown,
    Landed,
    Avoid,
    SulkSleep,
    Pet,
    Reaction,
    Hunt,
    Pounce,
    Ambient(usize),
}
use State::*;

pub struct Rng(pub u64);
impl Rng {
    // A Lehmer generator: good enough to pick tricks, and reproducible in tests
    pub fn roll(&mut self) -> f64 {
        self.0 = self.0 * 16807 % 2147483647;
        self.0 as f64 / 2147483647.
    }
}

fn hyp(a: f64, b: f64) -> f64 {
    a.hypot(b)
}
pub fn dist(a: Pt, b: Pt) -> f64 {
    hyp(a.x - b.x, a.y - b.y)
}
fn deg_wrap(d: f64) -> f64 {
    ((d + 180.) % 360. + 360.) % 360. - 180.
}
fn angle_diff(a: f64, b: f64) -> f64 {
    deg_wrap(a - b).abs()
}
fn clamp(v: f64, a: f64, b: f64) -> f64 {
    v.max(a).min(b)
}
fn wrap(a: f64) -> f64 {
    a.sin().atan2(a.cos())
}
fn inside(p: Pt, b: &Bounds) -> bool {
    p.x >= b.left && p.x <= b.right && p.y >= b.top && p.y <= b.bottom
}
fn around(c: Pt, r: f64, a: f64) -> Pt {
    Pt { x: c.x + r * a.cos(), y: c.y + r * a.sin() }
}
fn direction_for(dx: f64, dy: f64) -> usize {
    let a = (dy.atan2(dx) * 180. / PI + 360.) % 360.;
    let mut best = DIRS[0];
    for d in DIRS {
        if angle_diff(a, d.0) < angle_diff(a, best.0) {
            best = d
        }
    }
    best.1
}

/// Each screen is its full area (x, y, width, height), then its work area in the same form
pub struct Screens {
    pub list: Vec<[f64; 8]>,
    pub size: f64,
}
impl Screens {
    pub fn at(&self, x: f64, y: f64) -> Bounds {
        let m = self.list.iter().find(|r| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]).unwrap_or(&self.list[0]);
        let h = self.size / 2.;
        Bounds { left: m[4] + h, top: m[5] + h, right: (m[4] + h).max(m[4] + m[6] - h), bottom: (m[5] + h).max(m[5] + m[7] - h) }
    }
}

struct Lap {
    cursor: Pt,
    radius: f64,
    turned: f64,
    time: f64,
    dir: f64,
    angle: f64,
}
/// What only the calico cat has
struct Calico {
    ring: f64,
    sep: f64,
    buffer: f64,
    real: Pt,
    side: f64,
    lap: Option<Lap>,
    lap_decided: bool,
    stuck: f64,
    stuck_from: Option<Pt>,
    settled: Option<(Pt, Pt)>,
}

pub struct Cat {
    k: f64,
    stop: f64,
    pub p: Pt,
    pub state: State,
    pub sprite: usize,
    pub frame: usize,
    dir: usize,
    left: bool,
    phase: f64,
    rest: f64,
    reaction: usize,
    reaction_t: f64,
    last_reaction: Option<usize>,
    avoid_t: f64,
    pet_t: f64,
    escape: Option<usize>,
    last_escape: Option<usize>,
    pub pressing: bool,
    press_t: f64,
    drag: Pt,
    vel: Pt,
    throw_t: f64,
    streak: u32,
    floor: f64,
    sh_origin: Option<Pt>,
    sh_extreme: f64,
    sh_dir: f64,
    sh_strokes: u32,
    sh_t: f64,
    amb_t: f64,
    amb_mirror: bool,
    amb_cool: f64,
    ear_cool: f64,
    sample: Option<Pt>,
    still: f64,
    run_t: f64,
    heading: Option<f64>,
    grace: f64,
    hunt: Pt,
    po_from: Pt,
    po_to: Pt,
    pub rng: Rng,
    calico: Option<Calico>,
}

impl Cat {
    pub fn ginger(size: f64, stop: f64, p: Pt, rng: Rng) -> Cat {
        Cat {
            k: size / BASE_SIZE,
            stop,
            p,
            state: Run,
            sprite: 5,
            frame: 0,
            dir: 5,
            left: false,
            phase: 0.,
            rest: 0.,
            reaction: 0,
            reaction_t: 0.,
            last_reaction: None,
            avoid_t: 0.,
            pet_t: 0.,
            escape: None,
            last_escape: None,
            pressing: false,
            press_t: 0.,
            drag: Pt::default(),
            vel: Pt::default(),
            throw_t: 0.,
            streak: 0,
            floor: 0.,
            sh_origin: None,
            sh_extreme: 0.,
            sh_dir: 0.,
            sh_strokes: 0,
            sh_t: 0.,
            amb_t: 0.,
            amb_mirror: false,
            amb_cool: 0.,
            ear_cool: 0.,
            sample: None,
            still: 0.,
            run_t: 0.,
            heading: None,
            grace: 0.,
            hunt: p,
            po_from: p,
            po_to: p,
            rng,
            calico: None,
        }
    }
    pub fn calico(size: f64, ring: f64, p: Pt, rng: Rng) -> Cat {
        let mut c = Cat::ginger(size, 8. * size / BASE_SIZE, p, rng);
        c.calico = Some(Calico {
            ring: ring.max(size * 0.6),
            sep: size * 1.15,
            buffer: size * 1.4,
            real: p,
            side: 1.,
            lap: None,
            lap_decided: false,
            stuck: 0.,
            stuck_from: None,
            settled: None,
        });
        c
    }
    pub fn mirrored(&self) -> bool {
        match self.state {
            Ambient(_) | Hunt | Pounce => self.amb_mirror,
            SulkSleep => self.sprite != SAD && self.left,
            Groom | Sleep => self.left,
            _ => false,
        }
    }
    fn show(&mut self, s: usize, f: usize) {
        self.sprite = s;
        self.frame = f
    }
    fn reset_shake(&mut self, c: Option<Pt>) {
        self.sh_origin = c;
        self.sh_extreme = c.map_or(0., |c| c.x);
        self.sh_dir = 0.;
        self.sh_strokes = 0;
        self.sh_t = 0.
    }

    fn shook(&mut self, cursor: Pt, distance: f64, dt: f64) -> bool {
        // The calico runs to a seat, not to the pointer, so look at the real pointer
        let (cursor, distance) = match &self.calico {
            Some(t) => (t.real, dist(t.real, self.p)),
            None => (cursor, distance),
        };
        if distance > 72. * self.k {
            self.reset_shake(None);
            return false;
        }
        self.sh_t += dt;
        match self.sh_origin {
            Some(o) if self.sh_t <= 1.1 && (cursor.y - o.y).abs() <= 28. * self.k => {}
            _ => {
                self.reset_shake(Some(cursor));
                return false;
            }
        }
        let d = cursor.x - self.sh_extreme;
        if self.sh_dir != 0. && d * self.sh_dir >= 0. {
            self.sh_extreme = cursor.x
        } else if d.abs() >= 15. * self.k {
            self.sh_dir = if d > 0. { 1. } else { -1. };
            self.sh_extreme = cursor.x;
            self.sh_strokes += 1
        }
        self.sh_strokes >= 4
    }

    fn flee(&mut self, cursor: Pt, dt: f64, sc: &Screens) -> bool {
        let b = sc.at(self.p.x, self.p.y);
        let here = (self.p.x - cursor.x).powi(2) + (self.p.y - cursor.y).powi(2);
        let step = 440. * self.k * dt;
        let mut opt: [Option<(f64, Pt)>; 12] = [None; 12];
        for (i, (a, _)) in DIRS.iter().enumerate() {
            let r = a * PI / 180.;
            let q = Pt { x: clamp(self.p.x + step * r.cos(), b.left, b.right), y: clamp(self.p.y + step * r.sin(), b.top, b.bottom) };
            let d = (q.x - cursor.x).powi(2) + (q.y - cursor.y).powi(2);
            if d > here && dist(q, self.p) > step / 2. {
                opt[i] = Some((d, q))
            }
        }
        if opt.iter().all(|o| o.is_none()) {
            self.escape = None;
            return false;
        }
        if self.escape.is_none_or(|e| opt[e].is_none()) {
            let far = opt.iter().flatten().fold(f64::NEG_INFINITY, |m, o| m.max(o.0));
            let gain = (far - here) * 0.35;
            let safe: Vec<usize> = (0..12).filter(|&i| opt[i].is_some_and(|o| o.0 - here >= gain)).collect();
            let alt: Vec<usize> = match self.last_escape {
                None => safe.clone(),
                Some(l) => safe.iter().copied().filter(|&i| angle_diff(DIRS[i].0, DIRS[l].0) >= 45.).collect(),
            };
            let ch = if alt.is_empty() { safe } else { alt };
            let e = ch[(self.rng.roll() * ch.len() as f64) as usize];
            self.escape = Some(e);
            self.last_escape = Some(e);
        }
        let q = opt[self.escape.unwrap()].unwrap().1;
        self.dir = direction_for(q.x - self.p.x, q.y - self.p.y);
        self.p = q;
        self.phase = (self.phase + dt * 15.) % 4.;
        self.show(self.dir, self.phase as usize);
        true
    }

    fn follow_held(&mut self, c: Pt, dt: f64) {
        if dt > 0. {
            self.vel.x = self.vel.x * 0.65 + (c.x - self.drag.x) / dt * 0.35;
            self.vel.y = self.vel.y * 0.65 + (c.y - self.drag.y) / dt * 0.35;
        }
        self.drag = c;
        self.p = Pt { x: c.x, y: c.y + HELD_OFFSET * self.k };
        let t = (self.press_t - 0.32).max(0.);
        self.show(HELD, (t * 5.) as usize % 2);
    }

    fn update_throw(&mut self, dt: f64, sc: &Screens) {
        self.throw_t += dt;
        if self.state == Thrown {
            let b = sc.at(self.p.x, self.p.y);
            self.vel.y += 1350. * self.k * dt;
            let (nx, ny) = (self.p.x + self.vel.x * dt, self.p.y + self.vel.y * dt);
            self.p.x = clamp(nx, b.left, b.right);
            self.p.y = self.floor.min(b.top.max(ny));
            self.show(TUMBLE, 4 + ((self.throw_t * 7.) as usize).min(1));
            if ny >= self.floor && self.vel.y >= 0. {
                self.state = Landed;
                self.throw_t = 0.;
                self.show(TUMBLE, 6)
            }
        } else if self.throw_t >= 0.35 {
            self.state = if self.streak >= 2 { SulkSleep } else { Avoid };
            self.avoid_t = if self.state == SulkSleep { 0. } else { FLEE_SECONDS };
            self.escape = None;
            self.show(SAD, 0);
        } else {
            self.show(TUMBLE, 6 + (self.throw_t >= 0.24) as usize)
        }
    }

    fn start_ambient(&mut self, s: usize, m: bool) {
        self.state = if s == HUNT { Hunt } else { Ambient(s) };
        self.amb_t = 0.;
        self.amb_mirror = m;
        self.show(s, 0)
    }
    fn end_ambient(&mut self) {
        self.state = Groom;
        self.rest = 0.;
        self.amb_cool = 6.;
        self.show(GROOM, 0)
    }

    fn tick_ambient(&mut self, dt: f64, c: Pt, sc: &Screens) -> bool {
        let k = self.k;
        match self.state {
            Hunt => {
                self.amb_t += dt;
                let mv = dist(c, self.hunt);
                if mv >= 11. * k {
                    if mv > 120. * k || dist(c, self.p) > 190. * k {
                        self.end_ambient();
                        return false;
                    }
                    self.state = Pounce;
                    self.amb_t = 0.;
                    self.po_from = self.p;
                    self.po_to = self.hunt;
                    self.show(HUNT, 7);
                    return true;
                }
                let f = if self.amb_t < 0.44 {
                    let (dx, dy) = (self.hunt.x - self.p.x, self.hunt.y - self.p.y);
                    let d = hyp(dx, dy);
                    let st = (46. * k * dt).min(d - 26. * k);
                    if st > 0. {
                        let b = sc.at(self.p.x, self.p.y);
                        self.p = Pt { x: clamp(self.p.x + dx * st / d, b.left, b.right), y: clamp(self.p.y + dy * st / d, b.top, b.bottom) }
                    }
                    ((self.amb_t / 0.44 * 4.) as usize).min(3)
                } else if self.amb_t < 0.44 + 1.4 {
                    4 + ((self.amb_t - 0.44) * 8.) as usize % 3
                } else {
                    self.end_ambient();
                    return false;
                };
                self.show(HUNT, f);
                true
            }
            Pounce => {
                self.amb_t += dt;
                let mut rem = self.amb_t;
                for (i, d) in POUNCE.iter().enumerate() {
                    if rem < *d {
                        let g = clamp((self.amb_t - 0.075) / 0.335, 0., 1.);
                        let (a, t) = (self.po_from, self.po_to);
                        let b = sc.at(a.x, a.y);
                        self.p = Pt {
                            x: clamp(a.x + (t.x - a.x) * g, b.left, b.right),
                            y: clamp(a.y + (t.y - a.y) * g - 22. * k * 4. * g * (1. - g), b.top, b.bottom),
                        };
                        self.show(HUNT, 7 + i);
                        return true;
                    }
                    rem -= d;
                }
                self.end_ambient();
                false
            }
            Ambient(s) => {
                self.amb_t += dt;
                let mut rem = self.amb_t;
                let ds: &[f64] = match s {
                    SLEEP_EAR => &D_EAR,
                    STRETCH => &D_STRETCH,
                    TURN => &D_TURN,
                    _ => &D_HAPPY,
                };
                for (i, d) in ds.iter().enumerate() {
                    if rem < *d {
                        self.show(s, i);
                        return true;
                    }
                    rem -= d
                }
                match s {
                    SLEEP_EAR => {
                        self.state = Sleep;
                        self.show(SLEEP, 0)
                    }
                    TURN | STRETCH => {
                        self.state = Run;
                        self.run_t = 0.;
                        self.heading = None;
                        self.grace = 0.
                    }
                    _ => self.end_ambient(),
                }
                false
            }
            _ => false,
        }
    }

    fn ambient_event(&mut self, dt: f64, c: Pt, dx: f64, dy: f64, distance: f64, sc: &Screens) -> bool {
        let k = self.k;
        self.amb_cool = (self.amb_cool - dt).max(0.);
        self.ear_cool = (self.ear_cool - dt).max(0.);
        let speed = match self.sample {
            Some(p) if dt > 0. => dist(c, p) / dt,
            _ => 0.,
        };
        self.sample = Some(c);
        self.still = if speed <= 5. * k { self.still + dt } else { 0. };
        if self.tick_ambient(dt, c, sc) {
            return true;
        }
        if self.state == Sleep {
            let wake = self.stop + WAKE_MARGIN * k;
            if distance > wake && self.rest - GROOM_TIME >= 10. {
                self.start_ambient(STRETCH, dx < 0.);
                return true;
            }
            if distance <= wake && 20. * k <= speed && self.ear_cool == 0. {
                self.ear_cool = 4.;
                self.start_ambient(SLEEP_EAR, self.left);
                return true;
            }
        }
        if self.state == Groom && self.amb_cool == 0. && self.still >= 0.75 && 24. * k <= distance && distance <= self.stop + 14. * k {
            self.hunt = c;
            self.start_ambient(HUNT, dx < 0.);
            return true;
        }
        if self.state == Run || (self.state == Groom && self.grace > 0.) {
            let target = dy.atan2(dx) * 180. / PI;
            let h = *self.heading.get_or_insert(target);
            if self.run_t >= 0.10 && distance > self.stop + 8. * k && angle_diff(h, target) >= 110. {
                self.start_ambient(TURN, (h * PI / 180.).cos() < 0.);
                return true;
            }
            if self.state == Run && distance > self.stop {
                self.run_t += dt;
                self.grace = 0.24;
                self.heading = Some(h + clamp(deg_wrap(target - h), -220. * dt, 220. * dt));
            } else {
                self.grace -= dt
            }
        } else {
            self.run_t = 0.;
            self.heading = None;
            self.grace = 0.
        }
        false
    }

    fn tick_sulk(&mut self, dt: f64, hovered: bool) {
        self.avoid_t += dt;
        if self.avoid_t < SAD_SECONDS {
            self.show(SAD, (self.avoid_t % 2.4 >= 2.25) as usize);
            return;
        }
        let mut t = self.avoid_t - SAD_SECONDS;
        let s = (t / 0.15) as usize;
        if s < 4 {
            self.show(STRETCH, 3 - s);
            return;
        }
        t -= 4. * 0.15;
        if hovered {
            self.show(SLEEP_EAR, 3)
        } else {
            self.show(SLEEP, (t * 1.6) as usize % 2)
        }
    }

    pub fn tick(&mut self, dt: f64, cursor: Pt, hovered: bool, sc: &Screens) {
        let dt = dt.min(if self.state == Sleep { 0.5 } else { 0.05 });
        let k = self.k;
        if self.pressing {
            self.press_t += dt;
            if self.press_t >= 0.32 {
                if self.state != Held {
                    self.state = Held;
                    self.reset_shake(None)
                }
                self.follow_held(cursor, dt)
            }
            return;
        }
        match self.state {
            Thrown | Landed => {
                self.update_throw(dt, sc);
                return;
            }
            SulkSleep => {
                self.tick_sulk(dt, hovered);
                return;
            }
            _ => {}
        }
        if self.state == Pet {
            self.pet_t += dt;
            let f = (self.pet_t / 0.18) as usize;
            if f < PET_ORDER.len() {
                self.show(PET, PET_ORDER[f]);
                return;
            }
            self.state = Run;
        }
        let (dx, dy) = (cursor.x - self.p.x, cursor.y - self.p.y);
        let distance = hyp(dx, dy);
        if self.state != Avoid && self.shook(cursor, distance, dt) {
            self.state = Avoid;
            self.avoid_t = 0.;
            self.escape = None;
            self.reset_shake(None)
        }
        if self.state == Avoid {
            self.avoid_t += dt;
            let start = FLEE_SECONDS + SAD_SECONDS;
            if self.avoid_t < start + 60. {
                let should = self.avoid_t < FLEE_SECONDS || (self.avoid_t >= start && distance < 175. * k);
                if !should {
                    self.escape = None
                }
                if !should || !self.flee(cursor, dt, sc) {
                    self.show(SAD, (self.avoid_t % 2.4 >= 2.25) as usize)
                }
                return;
            }
            self.state = Run;
            self.streak = 0;
        }
        if self.state == Reaction {
            self.reaction_t += dt;
            let mut rem = self.reaction_t;
            let s = SWIPE + self.reaction;
            for (f, d) in REACTIONS[self.reaction].iter().enumerate() {
                if rem < *d {
                    self.show(s, f);
                    return;
                }
                rem -= d
            }
            if rem < 1.0 {
                self.show(s, 7);
                return;
            }
            self.state = Run;
        }
        if self.ambient_event(dt, cursor, dx, dy, distance, sc) {
            return;
        }
        if self.state != Run && distance > self.stop + WAKE_MARGIN * k {
            self.state = Run
        }
        if self.state == Run {
            let rem = distance - self.stop;
            let step = (340. * k * dt).min(rem.max(0.));
            if step > 0. {
                self.dir = direction_for(dx, dy);
                if dx.abs() > 4. * k {
                    self.left = dx < 0.
                }
                self.p.x += dx / distance * step;
                self.p.y += dy / distance * step;
            }
            if step >= rem {
                self.state = Groom;
                self.rest = 0.;
                self.show(GROOM, 0)
            } else {
                self.phase = (self.phase + dt * 12.) % 4.;
                self.show(self.dir, self.phase as usize)
            }
        } else {
            self.rest += dt;
            if self.rest >= GROOM_TIME {
                self.state = Sleep;
                self.show(SLEEP, ((self.rest - GROOM_TIME) * 1.6) as usize % 2)
            } else {
                self.show(GROOM, (self.rest * 4.) as usize % 8)
            }
        }
    }

    pub fn press(&mut self, c: Pt) {
        if matches!(self.state, Thrown | Landed | Pet | Ambient(HAPPY)) {
            return;
        }
        self.pressing = true;
        self.press_t = 0.;
        self.drag = c;
        self.vel = Pt::default();
    }

    pub fn release(&mut self, c: Pt, sc: &Screens) {
        if !self.pressing {
            return;
        }
        self.pressing = false;
        let k = self.k;
        if self.state == Held {
            if c != self.drag {
                self.follow_held(c, 0.016)
            }
            let b = sc.at(self.p.x, self.p.y);
            self.vel = Pt { x: clamp(self.vel.x, -840. * k, 840. * k), y: clamp(self.vel.y, -490. * k, 340. * k) };
            self.floor = clamp(self.p.y + 105. * k, b.top, b.bottom);
            self.throw_t = 0.;
            self.streak += 1;
            self.state = Thrown;
            self.show(TUMBLE, 4);
            return;
        }
        if self.state == SulkSleep && self.sprite != SAD {
            self.streak = 0;
            self.avoid_t = 0.;
            self.reset_shake(None);
            self.start_ambient(STRETCH, self.left);
            return;
        }
        if matches!(self.state, Avoid | SulkSleep) {
            if self.sprite == SAD {
                self.streak = 0;
                self.state = Pet;
                self.pet_t = 0.;
                self.avoid_t = 0.;
                self.escape = None;
                self.reset_shake(None);
                self.show(PET, 0)
            }
            return;
        }
        if self.state == Groom && (c.x - self.p.x).abs() < 34. * k && c.y < self.p.y - 3. * k {
            self.start_ambient(HAPPY, self.left);
            return;
        }
        if self.state == Reaction && self.reaction_t < REACTIONS[self.reaction].iter().sum::<f64>() {
            return;
        }
        let names: Vec<usize> = (0..4).filter(|&i| Some(i) != self.last_reaction).collect();
        self.reaction = names[(self.rng.roll() * names.len() as f64) as usize];
        self.last_reaction = Some(self.reaction);
        self.reaction_t = 0.;
        self.state = Reaction;
        self.show(SWIPE + self.reaction, 0);
    }

    // ---- calico only ----
    fn seat(&mut self, c: Pt, other: Option<(Pt, f64)>, sc: &Screens) -> Pt {
        let p = self.p;
        let t = self.calico.as_mut().unwrap();
        let b = sc.at(c.x, c.y);
        let own = (p.y - c.y).atan2(p.x - c.x);
        let rest = other.map(|(o, stop)| {
            let d = dist(o, c);
            let q = if d > 0. { around(c, d.min(stop), (o.y - c.y).atan2(o.x - c.x)) } else { c };
            Pt { x: clamp(q.x, b.left, b.right), y: clamp(q.y, b.top, b.bottom) }
        });
        if let Some(r) = rest {
            let df = wrap(own - (r.y - c.y).atan2(r.x - c.x));
            if df.abs() > 0.15 {
                t.side = df.signum()
            }
        }
        let (mut best, mut best_gap) = (c, -1.);
        for i in 0..=12 {
            for s in [t.side, -t.side].into_iter().take(if i == 0 { 1 } else { 2 }) {
                let q = around(c, t.ring, own + s * i as f64 * (PI / 12.));
                let fits = inside(q, &b);
                let q = Pt { x: clamp(q.x, b.left, b.right), y: clamp(q.y, b.top, b.bottom) };
                let gap = rest.map_or(f64::INFINITY, |r| dist(q, r));
                if fits && gap >= t.buffer {
                    return q;
                }
                if gap > best_gap {
                    best = q;
                    best_gap = gap
                }
            }
        }
        best
    }

    fn maybe_lap(&mut self, c: Pt, other: Option<(Pt, f64)>, sc: &Screens) {
        let (state, rest, p) = (self.state, self.rest, self.p);
        let t = self.calico.as_mut().unwrap();
        if state != Groom {
            t.lap_decided = false;
            return;
        }
        if t.lap_decided || rest < 2.5 {
            return;
        }
        t.lap_decided = true;
        let r = t.ring.max(other.map_or(0., |o| dist(o.0, c)) + t.buffer * 1.05);
        let b = sc.at(c.x, c.y);
        let fits = c.x - r >= b.left && c.x + r <= b.right && c.y - r >= b.top && c.y + r <= b.bottom;
        if !fits || r > t.ring * 2.5 || self.rng.roll() >= 0.4 {
            return;
        }
        let dir = if self.rng.roll() < 0.5 { -1. } else { 1. };
        t.lap = Some(Lap { cursor: c, radius: r, turned: 0., time: 0., dir, angle: (p.y - c.y).atan2(p.x - c.x) });
    }

    fn lap_target(&mut self, dt: f64, c: Pt) -> Option<Pt> {
        let (p, st) = (self.p, self.state);
        let t = self.calico.as_mut().unwrap();
        let l = t.lap.as_mut()?;
        let a = (p.y - c.y).atan2(p.x - c.x);
        l.turned += wrap(a - l.angle) * l.dir;
        l.angle = a;
        l.time += dt;
        if l.turned >= 2. * PI || l.time > 20. || dist(c, l.cursor) > 40. || !matches!(st, Run | Groom | Ambient(TURN)) {
            t.lap = None;
            return None;
        }
        Some(around(c, l.radius, a + l.dir * 0.55))
    }

    fn edge_of(&self, o: Pt, r: f64, sc: &Screens) -> Option<Pt> {
        let own = (self.p.y - o.y).atan2(self.p.x - o.x);
        let side = self.calico.as_ref().unwrap().side;
        for i in 0..=36 {
            for s in [side, -side].into_iter().take(if i == 0 { 1 } else { 2 }) {
                let q = around(o, r, own + s * i as f64 * PI / 36.);
                // It may be on the next screen
                if inside(q, &sc.at(q.x, q.y)) {
                    return Some(q);
                }
            }
        }
        None
    }

    fn keep_apart(&mut self, dt: f64, o: Pt, sc: &Screens) {
        let (sep, buffer) = {
            let t = self.calico.as_ref().unwrap();
            (t.sep, t.buffer)
        };
        let gap = dist(self.p, o);
        if gap >= buffer {
            return;
        }
        if let Some(q) = self.edge_of(o, buffer, sc) {
            let d = dist(self.p, q);
            let mv = d.min(620. * self.k * dt.min(0.05) * (buffer - gap) / (buffer - sep));
            if d > 0. {
                self.p.x += (q.x - self.p.x) * mv / d;
                self.p.y += (q.y - self.p.y) * mv / d
            }
        }
        if dist(self.p, o) < sep {
            if let Some(q) = self.edge_of(o, sep, sc) {
                self.p = q
            }
        }
        if matches!(self.state, Groom | Sleep | Ambient(SLEEP_EAR)) && gap < sep {
            self.state = Run
        }
    }

    fn check_stuck(&mut self, dt: f64, c: Pt, other: Option<Pt>) {
        let (p, run, k) = (self.p, self.state == Run, self.k);
        let t = self.calico.as_mut().unwrap();
        if let Some((sc, so)) = t.settled {
            if dist(c, sc) > 30. || other.is_none_or(|o| dist(o, so) > 30.) {
                t.settled = None
            }
        }
        match t.stuck_from {
            Some(a) if run && dist(p, a) <= 12. * k => {}
            _ => {
                t.stuck_from = Some(p);
                t.stuck = 0.;
                return;
            }
        }
        t.stuck += dt;
        if t.stuck > 0.35 {
            if let Some(o) = other {
                t.settled = Some((c, o));
                t.stuck = 0.;
                t.lap = None
            }
        }
    }

    /// One step of the calico; `other` is where the ginger cat is and how far from the pointer it stops
    pub fn step(&mut self, dt: f64, c: Pt, hovered: bool, other: Option<(Pt, f64)>, sc: &Screens) {
        self.calico.as_mut().unwrap().real = c;
        if self.pressing || matches!(self.state, Held | Thrown | Landed | Avoid | SulkSleep) {
            self.calico.as_mut().unwrap().lap = None;
            self.tick(dt, c, hovered, sc);
            if let Some((o, _)) = other {
                if !self.pressing && matches!(self.state, Avoid | SulkSleep) {
                    self.keep_apart(dt, o, sc)
                }
            }
            return;
        }
        self.maybe_lap(c, other, sc);
        let target = match self.lap_target(dt, c) {
            Some(t) => t,
            None if self.calico.as_ref().unwrap().settled.is_some() => self.p,
            None => self.seat(c, other, sc),
        };
        self.tick(dt, target, hovered, sc);
        if let Some((o, _)) = other {
            self.keep_apart(dt, o, sc)
        }
        self.check_stuck(dt, c, other.map(|o| o.0));
        if matches!(self.state, Groom | Sleep) {
            self.left = c.x < self.p.x
        }
    }
    pub fn stop(&self) -> f64 {
        self.stop
    }
}

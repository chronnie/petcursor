// SPDX-License-Identifier: GPL-3.0-or-later
//! A pet that has company, or a place of its own. Instead of running straight at the
//! pointer it runs to a seat, and it stays away from the pets before it in the list.
use crate::cat::{State::*, *};
use std::f64::consts::PI;

/// The distance pets always keep, as a part of their size
pub(crate) const NEAREST: f64 = 1.15;

/// Where a pet likes to be
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Place {
    /// Anywhere around the pointer
    #[default]
    Around,
    Left,
    Right,
    Above,
    Below,
    /// Lives in a corner of the main screen, and only comes out when the pointer is near
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}
impl Place {
    fn angle(self) -> Option<f64> {
        match self {
            Place::Right => Some(0.),
            Place::Below => Some(PI / 2.),
            Place::Left => Some(PI),
            Place::Above => Some(-PI / 2.),
            _ => None,
        }
    }
    /// Which side and which end of the screen it lives at
    fn corner(self) -> Option<(bool, bool)> {
        match self {
            Place::TopLeft => Some((false, false)),
            Place::TopRight => Some((true, false)),
            Place::BottomLeft => Some((false, true)),
            Place::BottomRight => Some((true, true)),
            _ => None,
        }
    }
}

/// What a pet knows about another one
#[derive(Clone, Copy, Debug)]
pub struct Other {
    pub p: Pt,
    pub size: f64,
    /// How far from the pointer it sits down
    pub stop: f64,
    /// Where it rests, if that is not next to the pointer
    pub home: Option<Pt>,
}

struct Lap {
    cursor: Pt,
    radius: f64,
    turned: f64,
    time: f64,
    dir: f64,
    angle: f64,
}

pub(crate) struct Companion {
    place: Place,
    /// Distance from the pointer to the seat
    ring: f64,
    pub(crate) real: Pt,
    side: f64,
    lap: Option<Lap>,
    lap_decided: bool,
    stuck: f64,
    stuck_from: Option<Pt>,
    /// Sat down where it was, with the pointer and the others like this
    settled: Option<(Pt, Vec<Pt>)>,
    /// Came out of its corner
    out: bool,
    home: Option<Pt>,
}

impl Cat {
    pub fn companion(size: f64, ring: f64, place: Place, p: Pt, rng: Rng) -> Cat {
        let mut c = Cat::new(size, 8. * size / BASE_SIZE, p, rng);
        c.companion = Some(Companion {
            place,
            ring: ring.max(size * 0.6),
            real: p,
            side: 1.,
            lap: None,
            lap_decided: false,
            stuck: 0.,
            stuck_from: None,
            settled: None,
            out: false,
            home: None,
        });
        c
    }

    fn me(&mut self) -> &mut Companion {
        self.companion.as_mut().unwrap()
    }

    /// As the pets after this one see it
    pub fn as_other(&self) -> Other {
        let (stop, home) = match &self.companion {
            Some(c) => (c.ring, c.home.filter(|_| !c.out)),
            None => (self.stop, None),
        };
        Other { p: self.p, size: self.size, stop, home }
    }

    /// The distance it never goes below, and the one where it starts to step aside
    fn gaps(&self, o: &Other) -> (f64, f64) {
        let size = (self.size + o.size) / 2.;
        (size * NEAREST, size * 1.4)
    }

    /// The nearest free seat around the pointer
    fn seat(&mut self, c: Pt, others: &[Other], sc: &Screens) -> Pt {
        let p = self.p;
        let b = sc.at(c.x, c.y, self.size);
        let own = (p.y - c.y).atan2(p.x - c.x);
        let rests: Vec<(Pt, f64)> = others
            .iter()
            .map(|o| {
                let d = dist(o.p, c);
                let q = match o.home {
                    Some(home) => home,
                    None if d > 0. => around(c, d.min(o.stop), (o.p.y - c.y).atan2(o.p.x - c.x)),
                    None => c,
                };
                (Pt { x: clamp(q.x, b.left, b.right), y: clamp(q.y, b.top, b.bottom) }, self.gaps(o).1)
            })
            .collect();
        let t = self.me();
        // Go around the others on the side it is already on
        let turn = |r: &(Pt, f64)| wrap(own - (r.0.y - c.y).atan2(r.0.x - c.x));
        if let Some(df) = rests.iter().map(turn).min_by(|a, b| a.abs().total_cmp(&b.abs())) {
            if df.abs() > 0.15 {
                t.side = df.signum()
            }
        }
        let first = t.place.angle().unwrap_or(own);
        let (mut best, mut best_gap) = (c, f64::NEG_INFINITY);
        for i in 0..=12 {
            for s in [t.side, -t.side].into_iter().take(if i == 0 { 1 } else { 2 }) {
                let q = around(c, t.ring, first + s * i as f64 * (PI / 12.));
                let fits = inside(q, &b);
                let q = Pt { x: clamp(q.x, b.left, b.right), y: clamp(q.y, b.top, b.bottom) };
                let gap = rests.iter().map(|r| dist(q, r.0) - r.1).fold(f64::INFINITY, f64::min);
                if fits && gap >= 0. {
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

    /// The pointer came to it, so it lets itself be touched instead of running to its seat
    fn stays(&self, c: Pt, others: &[Other]) -> bool {
        let t = self.companion.as_ref().unwrap();
        dist(self.p, c) <= t.ring
            && (t.place == Place::Around || self.state != Run)
            && others.iter().all(|o| dist(self.p, o.p) >= self.gaps(o).0)
    }

    /// Its spot in the corner, next to those who live there already. None when it is out.
    fn at_home(&mut self, c: Pt, others: &[Other], sc: &Screens) -> Option<Pt> {
        let (right, bottom) = self.me().place.corner()?;
        let main = sc.list[0];
        let b = sc.at(main[0] + 1., main[1] + 1., self.size);
        let step = self.size * 0.25 * if right { -1. } else { 1. };
        let spot = |i: usize| Pt { x: if right { b.right } else { b.left } + step * i as f64, y: if bottom { b.bottom } else { b.top } };
        let free =
            |q: &Pt| inside(*q, &b) && others.iter().filter_map(|o| Some((o.home?, self.gaps(o).1))).all(|(h, gap)| dist(*q, h) >= gap);
        let home = (0..200).map(spot).find(free).unwrap_or_else(|| spot(0));
        let (p, size) = (self.p, self.size);
        let t = self.me();
        // It comes out for a pointer that is near its home, or right on top of it, but not
        // for one that it passes on the way home
        let away = dist(c, home);
        t.out = if t.out { away < size * 3. + 200. } else { away < size * 1.8 + 120. || dist(c, p) < size * 0.5 };
        t.home = Some(home);
        (!t.out).then_some(home)
    }

    /// Now and then it runs around the pointer
    fn maybe_lap(&mut self, c: Pt, others: &[Other], sc: &Screens) {
        let (state, rest, p) = (self.state, self.rest, self.p);
        let beyond = others.iter().map(|o| dist(o.p, c) + self.gaps(o).1 * 1.05).fold(0., f64::max);
        let b = sc.at(c.x, c.y, self.size);
        let t = self.companion.as_mut().unwrap();
        if state != Groom {
            t.lap_decided = false;
            return;
        }
        if t.lap_decided || rest < 2.5 || t.place != Place::Around {
            return;
        }
        t.lap_decided = true;
        let r = t.ring.max(beyond);
        let fits = c.x - r >= b.left && c.x + r <= b.right && c.y - r >= b.top && c.y + r <= b.bottom;
        if !fits || r > t.ring * 2.5 || self.rng.roll() >= 0.4 {
            return;
        }
        let dir = if self.rng.roll() < 0.5 { -1. } else { 1. };
        t.lap = Some(Lap { cursor: c, radius: r, turned: 0., time: 0., dir, angle: (p.y - c.y).atan2(p.x - c.x) });
    }

    fn lap_target(&mut self, dt: f64, c: Pt) -> Option<Pt> {
        let (p, st) = (self.p, self.state);
        let t = self.me();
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

    /// The nearest point on a screen that is exactly `r` away from `others[n]`, and not
    /// too close to the rest of them
    fn edge_of(&self, others: &[Other], n: usize, r: f64, sc: &Screens) -> Option<Pt> {
        let o = others[n].p;
        let own = (self.p.y - o.y).atan2(self.p.x - o.x);
        let side = self.companion.as_ref().unwrap().side;
        for i in 0..=36 {
            for s in [side, -side].into_iter().take(if i == 0 { 1 } else { 2 }) {
                let q = around(o, r, own + s * i as f64 * PI / 36.);
                let free = |(k, other): (usize, &Other)| k == n || dist(q, other.p) >= self.gaps(other).0;
                // It may be on the next screen
                if inside(q, &sc.at(q.x, q.y, self.size)) && others.iter().enumerate().all(free) {
                    return Some(q);
                }
            }
        }
        None
    }

    fn keep_apart(&mut self, dt: f64, others: &[Other], sc: &Screens) {
        let mut pushed = false;
        for (n, o) in others.iter().enumerate() {
            let (sep, buffer) = self.gaps(o);
            let gap = dist(self.p, o.p);
            if gap >= buffer {
                continue;
            }
            if let Some(q) = self.edge_of(others, n, buffer, sc) {
                let d = dist(self.p, q);
                let mv = d.min(620. * self.k * dt.min(0.05) * (buffer - gap) / (buffer - sep));
                if d > 0. {
                    self.p.x += (q.x - self.p.x) * mv / d;
                    self.p.y += (q.y - self.p.y) * mv / d
                }
            }
            pushed |= gap < sep;
        }
        for (n, o) in others.iter().enumerate() {
            if dist(self.p, o.p) < self.gaps(o).0 {
                if let Some(q) = self.edge_of(others, n, self.gaps(o).0, sc) {
                    self.p = q
                }
            }
        }
        if pushed && matches!(self.state, Groom | Sleep | Ambient(SLEEP_EAR)) {
            self.state = Run
        }
    }

    /// When it runs without getting anywhere, because another pet is in the way, it sits
    /// down right there until something moves
    fn check_stuck(&mut self, dt: f64, c: Pt, others: &[Other]) {
        let (p, run, k) = (self.p, self.state == Run, self.k);
        let t = self.me();
        if let Some((at, spots)) = &t.settled {
            let moved = |(o, q): (&Other, &Pt)| dist(o.p, *q) > 30.;
            if dist(c, *at) > 30. || others.len() != spots.len() || others.iter().zip(spots).any(moved) {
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
        if t.stuck > 0.35 && !others.is_empty() {
            t.settled = Some((c, others.iter().map(|o| o.p).collect()));
            t.stuck = 0.;
            t.lap = None
        }
    }

    /// One step. `others` are the pets it has to keep away from.
    pub fn step(&mut self, dt: f64, c: Pt, hovered: bool, others: &[Other], sc: &Screens) {
        self.me().real = c;
        if self.pressing || matches!(self.state, Held | Thrown | Landed | Avoid | SulkSleep) {
            self.me().lap = None;
            self.tick(dt, c, hovered, sc);
            if !self.pressing && matches!(self.state, Avoid | SulkSleep) {
                self.keep_apart(dt, others, sc)
            }
            return;
        }
        let home = self.at_home(c, others, sc);
        self.maybe_lap(c, others, sc);
        let target = match self.lap_target(dt, c) {
            Some(t) => t,
            None if self.me().settled.is_some() => self.p,
            None if home.is_none() && self.stays(c, others) => self.p,
            None => home.unwrap_or_else(|| self.seat(c, others, sc)),
        };
        self.tick(dt, target, hovered, sc);
        self.keep_apart(dt, others, sc);
        self.check_stuck(dt, c, others);
        if matches!(self.state, Groom | Sleep) {
            self.left = c.x < self.p.x
        }
    }
}

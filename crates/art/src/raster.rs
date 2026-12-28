// SPDX-License-Identifier: GPL-3.0-or-later
//! The few drawing tools the pets need, on 192x192 images.
use std::ops::{Add, Mul, Sub};

pub const N: usize = 192;
/// Pixels per unit of the 240x240 grid of the marks
pub const UNIT: f32 = 0.8;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V(pub f32, pub f32);
impl Add for V {
    type Output = V;
    fn add(self, o: V) -> V {
        V(self.0 + o.0, self.1 + o.1)
    }
}
impl Sub for V {
    type Output = V;
    fn sub(self, o: V) -> V {
        V(self.0 - o.0, self.1 - o.1)
    }
}
impl Mul<f32> for V {
    type Output = V;
    fn mul(self, k: f32) -> V {
        V(self.0 * k, self.1 * k)
    }
}
impl V {
    pub fn len(self) -> f32 {
        self.0.hypot(self.1)
    }
    pub fn unit(self) -> V {
        self * (1. / self.len().max(1e-6))
    }
    pub fn dot(self, o: V) -> f32 {
        self.0 * o.0 + self.1 * o.1
    }
}

pub type Color = [f32; 3];
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}
pub fn smooth(x: f32, a: f32, b: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn segment_distance(p: V, a: V, b: V) -> f32 {
    let d = b - a;
    let t = ((p - a).dot(d) / d.dot(d).max(1e-6)).clamp(0., 1.);
    (p - a - d * t).len()
}
/// Points of a cubic curve
pub fn curve(a: V, b: V, c: V, d: V) -> impl Iterator<Item = V> {
    (0..=14).map(move |i| {
        let t = i as f32 / 14.;
        let s = 1. - t;
        a * (s * s * s) + b * (3. * t * s * s) + c * (3. * t * t * s) + d * (t * t * t)
    })
}
/// Points of a quadratic curve
pub fn arc(a: V, b: V, c: V) -> impl Iterator<Item = V> {
    curve(a, a + (b - a) * (2. / 3.), c + (b - c) * (2. / 3.), c)
}

#[derive(Clone)]
pub struct Mask(pub Vec<bool>);
impl Mask {
    pub fn new(f: impl Fn(usize) -> bool) -> Mask {
        Mask((0..N * N).map(f).collect())
    }
    fn neighbors(&self, i: usize) -> [bool; 4] {
        let (x, y) = (i % N, i / N);
        [x > 0 && self.0[i - 1], x < N - 1 && self.0[i + 1], y > 0 && self.0[i - N], y < N - 1 && self.0[i + N]]
    }
    pub fn grow(&self, times: usize) -> Mask {
        (0..times).fold(self.clone(), |m, _| Mask::new(|i| m.0[i] || m.neighbors(i).contains(&true)))
    }
    pub fn shrink(&self, times: usize) -> Mask {
        (0..times).fold(self.clone(), |m, _| Mask::new(|i| m.0[i] && !m.neighbors(i).contains(&false)))
    }
    /// Whether a pixel or one next to it is in the mask
    pub fn grow_one(&self, i: usize) -> bool {
        self.0[i] || self.neighbors(i).contains(&true)
    }
    /// The connected parts, also over corners
    pub fn parts(&self) -> Vec<Vec<usize>> {
        let mut seen = vec![false; N * N];
        let mut parts = Vec::new();
        for start in 0..N * N {
            if !self.0[start] || seen[start] {
                continue;
            }
            seen[start] = true;
            let mut part = vec![start];
            let mut next = 0;
            while next < part.len() {
                let (x, y) = ((part[next] % N) as i32, (part[next] / N) as i32);
                next += 1;
                for (dx, dy) in [(-1, -1), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                    let (u, v) = (x + dx, y + dy);
                    if u < 0 || v < 0 || u >= N as i32 || v >= N as i32 {
                        continue;
                    }
                    let j = v as usize * N + u as usize;
                    if self.0[j] && !seen[j] {
                        seen[j] = true;
                        part.push(j);
                    }
                }
            }
            parts.push(part);
        }
        parts
    }
    /// Soft edges, about one pixel wide
    pub fn soft(&self) -> Vec<f32> {
        (0..N * N).map(|i| self.0[i] as u8 as f32 * 0.6 + self.neighbors(i).iter().filter(|n| **n).count() as f32 * 0.1).collect()
    }
}

/// Straight RGBA, 0 to 255. Positions are given on the 240x240 grid.
#[derive(Clone)]
pub struct Canvas {
    pub px: Vec<[f32; 4]>,
    /// How much of each pixel was drawn over since this was last cleared
    pub drawn: Vec<f32>,
}

/// Center of a pixel on the grid
pub fn place(i: usize) -> V {
    V(((i % N) as f32 + 0.5) / UNIT, ((i / N) as f32 + 0.5) / UNIT)
}

impl Canvas {
    pub fn new(rgba: &[u8]) -> Canvas {
        let px = rgba.as_chunks::<4>().0.iter().map(|p| std::array::from_fn(|k| p[k] as f32)).collect();
        Canvas { px, drawn: vec![0.; N * N] }
    }
    pub fn bytes(&self) -> Vec<u8> {
        self.px.iter().flat_map(|p| p.map(|v| v.round().clamp(0., 255.) as u8)).collect()
    }
    fn blend(&mut self, i: usize, color: Color, a: f32) {
        let p = &mut self.px[i];
        let below = p[3] / 255. * (1. - a);
        let alpha = a + below;
        if alpha > 0. {
            for k in 0..3 {
                p[k] = (color[k] * a + p[k] * below) / alpha;
            }
        }
        p[3] = alpha * 255.;
        self.drawn[i] = self.drawn[i].max(a);
    }
    pub fn fill(&mut self, points: &[V], color: Color) {
        self.fill_with(points, |_| color);
    }
    pub fn fill_with(&mut self, points: &[V], color: impl Fn(V) -> Color) {
        for (i, a) in polygon(points, 0.) {
            self.blend(i, color(place(i)), a);
        }
    }
    pub fn line(&mut self, points: &[V], width: f32, color: Color) {
        for i in bounds(points, width) {
            let p = place(i);
            let d = points.windows(2).map(|w| segment_distance(p, w[0], w[1])).fold(f32::INFINITY, f32::min);
            let a = ((width / 2. - d) * UNIT + 0.5).clamp(0., 1.);
            if a > 0. {
                self.blend(i, color, a);
            }
        }
    }
    /// A filled shape with an outline all around
    pub fn shape(&mut self, mut points: Vec<V>, color: Color, ink: Color, width: f32) {
        self.fill(&points, color);
        points.push(points[0]);
        self.line(&points, width, ink);
    }
    pub fn ellipse(&mut self, center: V, rx: f32, ry: f32, color: Color) {
        let points: Vec<V> =
            (0..28).map(|i| i as f32 / 28. * std::f32::consts::TAU).map(|a| center + V(rx * a.cos(), ry * a.sin())).collect();
        self.fill(&points, color);
    }
    /// Moves pixels: `from` says where on the grid each point gets its color
    pub fn warp(&self, from: impl Fn(V) -> V) -> Canvas {
        let at = |x: i32, y: i32| -> [f32; 4] {
            if x < 0 || y < 0 || x >= N as i32 || y >= N as i32 {
                return [0.; 4];
            }
            let p = self.px[y as usize * N + x as usize];
            [p[0] * p[3] / 255., p[1] * p[3] / 255., p[2] * p[3] / 255., p[3]]
        };
        // Catmull-Rom, which keeps lines crisp
        let weights = |t: f32| {
            [((-0.5 * t + 1.) * t - 0.5) * t, (1.5 * t - 2.5) * t * t + 1., ((-1.5 * t + 2.) * t + 0.5) * t, (0.5 * t - 0.5) * t * t]
        };
        let px = (0..N * N)
            .map(|i| {
                let p = place(i);
                let q = from(p);
                if (q - p).len() < 1e-3 {
                    return self.px[i];
                }
                let (x, y) = (q.0 * UNIT - 0.5, q.1 * UNIT - 0.5);
                let (wx, wy) = (weights(x - x.floor()), weights(y - y.floor()));
                let mut s = [0f32; 4];
                for (r, wy) in wy.iter().enumerate() {
                    for (c, wx) in wx.iter().enumerate() {
                        let v = at(x.floor() as i32 + c as i32 - 1, y.floor() as i32 + r as i32 - 1);
                        for k in 0..4 {
                            s[k] += v[k] * wx * wy;
                        }
                    }
                }
                let a = s[3].clamp(0., 255.);
                if a < 1. {
                    return [0.; 4];
                }
                [(s[0] * 255. / a).clamp(0., 255.), (s[1] * 255. / a).clamp(0., 255.), (s[2] * 255. / a).clamp(0., 255.), a]
            })
            .collect();
        Canvas { px, drawn: self.drawn.clone() }
    }
}

fn bounds(points: &[V], margin: f32) -> impl Iterator<Item = usize> {
    let fold = |f: fn(f32, f32) -> f32, start: f32, get: fn(&V) -> f32| points.iter().map(get).fold(start, f);
    let clip = |v: f32| (v * UNIT).clamp(0., N as f32) as usize;
    let (x0, x1) = (clip(fold(f32::min, 1e9, |p| p.0) - margin - 2.), clip(fold(f32::max, -1e9, |p| p.0) + margin + 3.));
    let (y0, y1) = (clip(fold(f32::min, 1e9, |p| p.1) - margin - 2.), clip(fold(f32::max, -1e9, |p| p.1) + margin + 3.));
    (y0..y1).flat_map(move |y| (x0..x1).map(move |x| y * N + x))
}

/// The pixels a polygon covers, and how much of each. `grow` makes it larger all around.
pub fn polygon(points: &[V], grow: f32) -> Vec<(usize, f32)> {
    let edges = || (0..points.len()).map(|i| (points[i], points[(i + 1) % points.len()]));
    bounds(points, grow)
        .filter_map(|i| {
            let p = place(i);
            let mut inside = false;
            let mut d = f32::INFINITY;
            for (a, b) in edges() {
                d = d.min(segment_distance(p, a, b));
                if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
                    inside = !inside;
                }
            }
            let a = (((if inside { d } else { -d }) + grow) * UNIT + 0.5).clamp(0., 1.);
            (a > 0.).then_some((i, a))
        })
        .collect()
}

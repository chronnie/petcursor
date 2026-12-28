// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws every pet from the images of one ginger cat: colors, patterns, ears, a rounder
//! face, and dogs. No dependencies and no system calls.
//!
//! The ginger cat was drawn by alexeylovchikov for Eye and Mouse Extended, GPL-3.0.
mod marks;
pub mod png;
mod raster;
use raster::*;

pub type Rgb = [u8; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Species {
    Cat,
    Dog,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pattern {
    /// Darker stripes
    Tabby,
    /// One color
    Solid,
    /// Patches of the main and the second color on the light one
    Patches,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ears {
    Upright,
    /// Folded forward, like a Scottish Fold
    Folded,
    /// Hanging down, like a puppy
    Floppy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub species: Species,
    pub pattern: Pattern,
    pub ears: Ears,
    pub main: Rgb,
    /// The dark patches, and the color of floppy ears
    pub second: Rgb,
    /// Belly, paws and muzzle
    pub light: Rgb,
    /// From 0, as drawn, to 100, almost a circle
    pub roundness: u8,
}

const GINGER: Rgb = [226, 128, 38];
const CREAM: Rgb = [250, 218, 178];
const SNOW: Rgb = [255, 251, 245];

const fn look(species: Species, pattern: Pattern, ears: Ears, main: Rgb, second: Rgb, light: Rgb, roundness: u8) -> Look {
    Look { species, pattern, ears, main, second, light, roundness }
}

/// Ready-made looks, by name
pub const PRESETS: [(&str, Look); 12] = {
    use {Ears::*, Pattern::*, Species::*};
    [
        ("Ginger cat", look(Cat, Tabby, Upright, GINGER, [84, 74, 80], CREAM, 0)),
        ("Calico cat", look(Cat, Patches, Folded, GINGER, [84, 75, 82], SNOW, 100)),
        ("Black cat", look(Cat, Solid, Upright, [78, 74, 86], [58, 54, 64], [104, 100, 114], 30)),
        ("White cat", look(Cat, Solid, Upright, [246, 243, 238], [214, 208, 204], SNOW, 50)),
        ("Gray tabby cat", look(Cat, Tabby, Upright, [158, 163, 172], [96, 100, 110], [240, 241, 243], 30)),
        ("Blue fold cat", look(Cat, Solid, Folded, [134, 146, 164], [104, 114, 132], [176, 186, 200], 100)),
        ("Golden puppy", look(Dog, Solid, Floppy, [228, 176, 106], [156, 100, 56], [255, 243, 222], 40)),
        ("Corgi", look(Dog, Solid, Upright, [222, 138, 62], [168, 92, 40], SNOW, 30)),
        ("Beagle", look(Dog, Patches, Floppy, [198, 124, 66], [74, 62, 62], SNOW, 40)),
        ("Husky", look(Dog, Solid, Upright, [112, 120, 134], [78, 84, 96], [246, 248, 250], 20)),
        ("Chocolate puppy", look(Dog, Solid, Floppy, [140, 92, 66], [98, 60, 44], [214, 170, 136], 50)),
        ("White puppy", look(Dog, Solid, Floppy, [244, 238, 230], [176, 134, 100], SNOW, 50)),
    ]
};

const INK: Color = [52., 26., 20.];
/// Seen from behind: no face
const BACK: [&str; 3] = ["north-northeast", "up", "up-right"];

struct Marks {
    head: V,
    shoulder: V,
    rump: V,
    tail: [V; 3],
    /// Tip, left base, right base
    ears: Vec<[V; 3]>,
    nose: Option<V>,
    nose_hidden: bool,
}

fn marks(sprite: &str, index: usize) -> Option<Marks> {
    let line = marks::MARKS.iter().find(|m| m.0 == sprite)?.1.lines().nth(index)?;
    let mut parts = line.split('|').map(|p| p.split_whitespace().filter_map(|n| n.parse::<f32>().ok()).collect::<Vec<_>>());
    let points = |v: &[f32]| v.as_chunks::<2>().0.iter().map(|c| V(c[0], c[1])).collect::<Vec<_>>();
    let body = points(&parts.next()?);
    let ears = points(&parts.next()?).as_chunks::<3>().0.iter().map(|e| [e[0], e[1], e[2]]).collect();
    let nose = parts.next()?;
    let &[head, shoulder, rump, base, middle, tip] = body.as_slice() else { return None };
    Some(Marks {
        head,
        shoulder,
        rump,
        tail: [base, middle, tip],
        ears,
        nose: points(&nose).first().copied(),
        nose_hidden: nose.len() == 3,
    })
}

/// The sprites facing left are the ones facing right, mirrored
pub fn drawn_as(sprite: &str) -> (&str, bool) {
    match sprite {
        "left" => ("right", true),
        "down-left" => ("down-right", true),
        "up-left" => ("up-right", true),
        "north-northwest" => ("north-northeast", true),
        "south-southwest" => ("south-southeast", true),
        other => (other, false),
    }
}

struct Pose<'a> {
    sprite: &'a str,
    index: usize,
    marks: Marks,
    /// The crouching cat was drawn smaller
    scale: f32,
    /// 1 when the pet looks right, -1 when left
    facing: f32,
    /// From 0, seen from the front, to 1, from the side
    side: f32,
}

/// Draws one image. `sprite` is one of those `drawn_as` returns, and `source` its image of
/// the ginger cat, 192x192 RGBA pixels.
pub fn draw(sprite: &str, index: usize, source: &[u8], look: &Look) -> Vec<u8> {
    let Some(marks) = marks(sprite, index) else { return source.to_vec() };
    if source.len() != N * N * 4 || *look == PRESETS[0].1 {
        return source.to_vec();
    }
    let scale = match sprite {
        "hunt" => 0.72,
        "turn" => 0.92,
        _ => 1.,
    };
    let ahead = marks.nose.map_or(0., |n| n.0 - marks.head.0) / scale;
    let facing = if sprite == "turn" && index >= 5 { -1. } else { 1. };
    let pose = Pose { sprite, index, scale, facing, side: smooth(ahead.abs(), 11., 22.), marks };

    let original = Canvas::new(source);
    let mut c = original.clone();
    let hand = matches!(sprite, "pet" | "happy-pet").then(|| find_hand(&original, &pose));
    if let Some(hand) = &hand {
        fill_in(&mut c, hand, |i| !hand.0[i]);
    }
    recolor(&mut c, &pose, look);
    match look.ears {
        Ears::Upright => {}
        Ears::Folded => fold_ears(&mut c, &original, &pose, look),
        Ears::Floppy => cut_ears(&mut c, &original, &pose, look),
    }
    let round = look.roundness.min(100) as f32 / 100.;
    let face = Face { pose: &pose, round };
    c = c.warp(|p| face.source(p));
    if look.species == Species::Dog {
        c = muzzle(c, &pose, &face);
    }
    if look.ears == Ears::Floppy {
        hang_ears(&mut c, &pose, look, &face);
    }
    // The hand that pets is always in front, and never changes
    if let Some(hand) = hand {
        (0..N * N).filter(|&i| hand.0[i] && original.px[i][3] > 0.).for_each(|i| c.px[i] = original.px[i]);
    }
    c.bytes()
}

fn color(c: Rgb) -> Color {
    c.map(|v| v as f32)
}
fn shade(c: Color, k: Color) -> Color {
    std::array::from_fn(|i| c[i] * k[i])
}

fn recolor(c: &mut Canvas, pose: &Pose, look: &Look) {
    let (m, s) = (&pose.marks, pose.scale);
    let (main, second, light) = (color(look.main), color(look.second), color(look.light));
    let value = |p: &[f32; 4]| p[0].max(p[1]).max(p[2]) / 255.;

    // Amber eyes: next to a pupil, which is a dark blob and not just a line
    let near_eyes = |p: V| {
        let d = p - m.head;
        d.len() < 36. * s && d.1 > -24. * s && m.nose.is_some_and(|n| (p - n).1 < 3. * s && (p - n).len() < 40. * s)
    };
    let dark = Mask::new(|i| value(&c.px[i]) < 0.26 && c.px[i][3] > 200. && near_eyes(place(i)));
    let pupils = dark.shrink(1).grow(1).shrink(1);
    let (cores, pupils) = (pupils.grow(2), pupils.grow(5));
    let amber = |p: &[f32; 4]| p[1] > p[0] * 0.60 && p[2] < 112. && p[0] > 125.;
    let amber = Mask::new(|i| pupils.0[i] && near_eyes(place(i)) && amber(&c.px[i]));
    let mut iris = Mask(vec![false; N * N]);
    // Where fur and muzzle meet there are such colors too, but not next to a pupil
    for part in amber.parts().iter().filter(|p| p.len() >= 6 && p.iter().any(|&i| cores.0[i])) {
        part.iter().for_each(|&i| iris.0[i] = true);
    }
    let iris = iris.soft();
    // The white of the eyes would only stand out as wrong on a dark face
    let dark_face = look.light.iter().map(|v| *v as f32).sum::<f32>() < 480.;
    let white = Mask::new(|i| dark_face && pupils.0[i] && near_eyes(place(i)) && c.px[i][1] > 224.).soft();

    let blob = |p: V, center: V, r: f32, phase: f32| {
        let d = p - center;
        let a = d.1.atan2(d.0);
        let r = r * (1. + 0.13 * (3. * a + phase).sin() + 0.07 * (5. * a + 2. * phase).sin());
        1. - smooth(d.len(), r - 1.5, r + 1.5)
    };
    for i in 0..N * N {
        let eye = (iris[i].max(white[i]) * 1.3).min(1.);
        let p = c.px[i];
        if p[3] == 0. {
            continue;
        }
        let [r, g, b, _] = p;
        let old = [r, g, b];
        let v = value(&p);
        let pink = smooth((r - g) - 1.5 * (g - b), 12., 38.) * smooth(r, 165., 195.) * smooth(b, 34., 52.);
        let pale = smooth(b, 95., 140.) * (1. - pink) * (1. - eye);
        let fur = smooth(v, 0.30, 0.50) * (1. - pink) * (1. - pale) * (1. - eye);
        // 0 in a stripe, 1 between them
        let k = smooth(v, 0.50, 0.84);
        let tabby = |c: Color| if look.main == GINGER { old } else { mix(shade(c, [0.60, 0.56, 0.56]), c, k) };
        let new = match look.pattern {
            Pattern::Tabby => tabby(main),
            Pattern::Solid => mix(shade(main, [0.95, 0.945, 0.945]), main, k),
            Pattern::Patches => {
                let at = place(i);
                let d = at - m.head;
                let head = V(d.0 / (42. * s), d.1 / if d.1 < 0. { 60. * s } else { 31. * s }).len();
                let head = 1. - smooth(head, 0.96, 1.04);
                let tail = segment_distance(at, m.tail[0], m.tail[1]).min(segment_distance(at, m.tail[1], m.tail[2]));
                let tail = (1. - smooth(tail, 14. * s + 1., 17. * s + 1.)) * (1. - head);
                let front = smooth(pose.facing * d.0 + 3. * (d.1 / 6.).sin(), -3., 3.);
                let rest = (1. - head) * (1. - tail);
                let shoulder = blob(at, m.shoulder, 19. * s, 0.7) * rest;
                let rump = blob(at, m.rump, 25. * s, 2.1) * rest * (1. - shoulder);
                let (a, b) = (head * front + rump, head * (1. - front) + tail + shoulder);
                let rest = (1. - a - b).max(0.);
                let (x, y, z) =
                    (tabby(main), mix(shade(second, [0.5, 0.48, 0.5]), second, k), mix(shade(light, [0.85, 0.83, 0.82]), light, k));
                std::array::from_fn(|n| x[n] * a + y[n] * b + z[n] * rest)
            }
        };
        let new = mix(old, new, fur);
        // The pale parts keep their shading
        let tone = ((r + g + b) / 646.).clamp(0.55, 1.04);
        let new = mix(new, light.map(|v| (v * (0.35 + 0.65 * tone)).min(255.)), pale);
        c.px[i][..3].copy_from_slice(&new);
    }
}

/// Color of the fur at the left (0) or the right (1) ear
fn ear_color(look: &Look, pose: &Pose, ear: usize) -> Color {
    let front = (ear == 1) == (pose.facing > 0.);
    match (look.ears, look.pattern) {
        (Ears::Floppy, _) => color(look.second),
        (_, Pattern::Patches) if !front => color(look.second),
        _ => color(look.main),
    }
}

/// An ear with its axes: up along the ear, and across from left to right
struct Ear {
    tip: V,
    left: V,
    right: V,
    base: V,
    up: V,
    across: V,
    height: f32,
}
fn ears(m: &Marks) -> Vec<Ear> {
    let ear = |&[tip, left, right]: &[V; 3]| {
        let base = (left + right) * 0.5;
        Ear { tip, left, right, base, up: (tip - base).unit(), across: (right - left).unit(), height: (tip - base).len() }
    };
    m.ears.iter().map(ear).collect()
}

/// Something other than the sky is behind the ears
fn is_covered(pose: &Pose, original: &Canvas, ears: &[Ear]) -> bool {
    let solid = |p: V| {
        let at = |v: f32| (v * UNIT).clamp(0., N as f32 - 1.) as usize;
        original.px[at(p.1) * N + at(p.0)][3] > 128.
    };
    match pose.sprite {
        "down" | "south-southeast" | "sleep" | "sleep-ear" => true,
        // The tail, next to a tip
        "jump" => ears.iter().any(|e| [-1., 1.].iter().any(|s| solid(e.tip + e.across * (e.height * 0.55 * s) + e.up * 2.))),
        // Still curled up
        "stretch" => pose.index <= 3,
        _ => false,
    }
}

/// Removes the ears above `cut`, a part of their height. Returns what was erased.
fn erase_ears(c: &mut Canvas, original: &Canvas, pose: &Pose, ears: &[Ear], cut: f32) -> Mask {
    let covered = is_covered(pose, original, ears);
    let m = if covered { 6.5 } else { 7. };
    let mut gone = Mask(vec![false; N * N]);
    let mut above = gone.clone();
    for e in ears {
        let (l, r) = (e.left + (e.tip - e.left) * cut - e.across * 1.6, e.right + (e.tip - e.right) * cut + e.across * 1.6);
        let tip = e.tip + e.up * 4.;
        let shape = [
            l - e.across * m,
            l - e.across * m + (e.tip - l) * 0.6,
            tip - e.across * (m * 0.8),
            tip + e.across * (m * 0.8),
            r + e.across * m + (e.tip - r) * 0.6,
            r + e.across * m,
        ];
        polygon(&shape, 0.6).iter().for_each(|p| gone.0[p.0] = true);
        let (a, b) = (l - e.across * 9., r + e.across * 9.);
        polygon(&[a, a + e.up * 60., b + e.up * 60., b], 0.6).iter().for_each(|p| above.0[p.0] = true);
        polygon(&[e.left - e.across * 8., e.tip, e.right + e.across * 8.], 3.).iter().for_each(|p| above.0[p.0] = true);
    }
    if !covered {
        (0..N * N).filter(|&i| gone.0[i]).for_each(|i| c.px[i] = [0.; 4]);
        return gone;
    }
    // Fill with the nearest color from outside of the ears and the head
    let head = |p: V| (p - pose.marks.head).len() < 36. * pose.scale;
    let near = gone.grow(3);
    let ink = Mask::new(|i| near.0[i] && original.px[i][3] > 40. && original.px[i][..3].iter().all(|v| *v < 95.)).grow(1);
    fill_in(c, &gone, |i| {
        let a = original.px[i][3];
        !above.0[i] && !ink.0[i] && !head(place(i)) && (a <= 5. || a >= 250.)
    });
    if matches!(pose.sprite, "down" | "south-southeast" | "jump") {
        redraw_tail(c, pose, &gone);
    } else {
        redraw_back(c, &gone, ears);
    }
    gone
}

const CLEAR: [f32; 4] = [0.; 4];
fn opaque(c: Color) -> [f32; 4] {
    [c[0], c[1], c[2], 255.]
}

/// The tail behind the head, where the ears covered it
fn redraw_tail(c: &mut Canvas, pose: &Pose, gone: &Mask) {
    let [base, middle, tip] = pose.marks.tail;
    let axis = |p: V| segment_distance(p, base, middle).min(segment_distance(p, middle, tip));
    let bright = |i: usize| c.px[i][3] > 250. && c.px[i][0].max(c.px[i][1]).max(c.px[i][2]) > 60.;
    // Its color, from what can still be seen of the lower half
    let mut seen: Vec<[f32; 4]> =
        (0..N * N).filter(|&i| !gone.0[i] && bright(i) && segment_distance(place(i), base, middle) < 11.).map(|i| c.px[i]).collect();
    seen.sort_by(|a, b| (a[0] + a[1] + a[2]).total_cmp(&(b[0] + b[1] + b[2])));
    let Some(&fur) = seen.get(seen.len() / 2) else { return };
    for i in (0..N * N).filter(|&i| gone.0[i]) {
        let p = place(i);
        let d = axis(p);
        if d < 11.5 {
            c.px[i] = fur;
        } else if d < 14. {
            c.px[i] = opaque(INK);
        } else if pose.sprite == "down" || p.0 > pose.marks.head.0 - 12. {
            c.px[i] = CLEAR;
        } else if c.px[i][3] > 0. && c.px[i][..3].iter().all(|v| *v < 95.) {
            // The outline of the head spread here
            c.px[i] = fur;
        }
    }
}

/// The back behind the head of a curled up pet: it goes on down to the head
fn redraw_back(c: &mut Canvas, gone: &Mask, ears: &[Ear]) {
    let Some(x0) = (0..N).find(|&x| (0..N).any(|y| gone.0[y * N + x])) else { return };
    let x0 = x0.saturating_sub(2);
    let Some(y0) = (0..N).find(|&y| c.px[y * N + x0][3] > 128.) else { return };
    let end = ears[0].right * UNIT;
    let (start, end) = (V(x0 as f32, y0 as f32), V(end.0.max(x0 as f32 + 4.), end.1.max(y0 as f32 + 4.)));
    // It starts as steep as the back is there
    let top = |x: usize| (0..N).find(|&y| c.px[y * N + x][3] > 128.).unwrap_or(y0) as f32;
    let (width, height) = (end.0 - start.0, end.1 - start.1);
    let slope = ((start.1 - top(x0.saturating_sub(8))) / 8.).clamp(0., height / width);
    let line = |x: usize| {
        let d = (x as f32 - start.0).max(0.);
        start.1 + slope * d + (height - slope * width) * (d / width).powi(2)
    };
    let fur = (y0 + 4..N).map(|y| c.px[y * N + x0]).find(|p| p[..3].iter().any(|v| *v > 90.));
    for i in (0..N * N).filter(|&i| gone.0[i]) {
        let below = (i / N) as f32 - line(i % N);
        if below < 0. || i % N > end.0 as usize {
            c.px[i] = CLEAR;
        } else if below < 2.2 {
            c.px[i] = opaque(INK);
        } else if let Some(fur) = fur.filter(|_| c.px[i][3] < 250. || c.px[i][..3].iter().all(|v| *v < 80.)) {
            c.px[i] = fur;
        }
    }
}

/// From behind at an angle the ears leave a gap in the skull
fn close_skull(c: &mut Canvas, pose: &Pose, look: &Look, ears: &[Ear]) {
    let (a, b) = (&ears[0], &ears[1]);
    let top: Vec<V> = curve(a.left, a.left + (a.tip - a.left) * 0.62, b.right + (b.tip - b.right) * 0.42, b.right).collect();
    let mut points = top.clone();
    points.extend([b.left + V(-13., 6.), a.right + V(-15., 24.), a.left + V(6., 10.)]);
    let fur = if look.pattern == Pattern::Patches && pose.facing > 0. { look.second } else { look.main };
    c.fill(&points, color(fur));
    c.line(&top, 2.4, INK);
}

/// Drops what is left of an old outline next to the cut
fn tidy(c: &mut Canvas, gone: &Mask, covered: bool) {
    let near = gone.grow(3);
    let solid = Mask::new(|i| c.px[i][3] > 60.);
    let mut drop = Mask(vec![false; N * N]);
    for part in solid.parts() {
        if part.len() < 70 && part.iter().any(|&i| near.0[i]) {
            part.iter().for_each(|&i| drop.0[i] = true);
        }
    }
    let kept = solid.shrink(1).grow(2);
    let thick = if covered { solid.shrink(2).grow(2) } else { kept.clone() };
    for i in 0..N * N {
        if near.0[i] && solid.0[i] && c.drawn[i] < 0.05 && (!kept.0[i] || !thick.0[i]) {
            drop.0[i] = true;
        }
    }
    // Together with the faint pixels around it
    let around = drop.grow(1);
    for i in 0..N * N {
        if drop.0[i] || (around.0[i] && !solid.0[i] && c.drawn[i] < 0.05) {
            c.px[i] = [0.; 4];
        }
    }
}

fn fold_ears(c: &mut Canvas, original: &Canvas, pose: &Pose, look: &Look) {
    let mut ears: Vec<(usize, Ear)> = ears(&pose.marks).into_iter().enumerate().collect();
    if ears.is_empty() {
        return;
    }
    let back = BACK.contains(&pose.sprite);
    let cut = if back { 0.20 } else { 0.40 };
    let list: Vec<Ear> = self::ears(&pose.marks);
    let gone = erase_ears(c, original, pose, &list, cut);
    c.drawn.fill(0.);
    let line = if pose.sprite == "hunt" { 2. } else { 2.4 };
    if pose.sprite == "up-right" {
        close_skull(c, pose, look, &list);
    }
    // The smaller, farther ear first
    ears.sort_by(|a, b| (a.1.right - a.1.left).len().total_cmp(&(b.1.right - b.1.left).len()));
    for (n, e) in &ears {
        let l = e.left + (e.tip - e.left) * cut - e.across * 1.6;
        let r = e.right + (e.tip - e.right) * cut + e.across * 1.6;
        let middle = (l + r) * 0.5;
        let fur = ear_color(look, pose, *n);
        if back {
            let top: Vec<V> = arc(l, middle + e.up * (e.height * 0.42), r).collect();
            let (lb, rb) = (e.left - e.up * (e.height * 0.02), e.right - e.up * (e.height * 0.02));
            let left: Vec<V> = arc(lb, (l + e.left) * 0.5 - e.across * 1.2, l).collect();
            let right: Vec<V> = arc(r, (r + e.right) * 0.5 + e.across * 1.2, rb).collect();
            let outline: Vec<V> = left.into_iter().chain(top).chain(right).collect();
            let mut points = outline.clone();
            points.extend(arc(rb, e.base - e.up * (e.height * 0.12), lb));
            c.fill(&points, shade(fur, [0.72, 0.6, 0.6]));
            c.line(&outline, line, INK);
            continue;
        }
        let width = (r - l).len();
        let to_face = e.across * (pose.marks.head - middle).dot(e.across).signum();
        let tip = middle - e.up * (e.height * 0.50) + to_face * (e.height * 0.06);
        let top: Vec<V> = arc(l, middle + e.up * (e.height * 0.20), r).collect();
        let mut points = top.clone();
        points.extend(arc(r, r - e.up * (e.height * 0.30) - e.across * (width * 0.02), tip));
        points.extend(arc(tip, l - e.up * (e.height * 0.30) + e.across * (width * 0.02), l));
        c.fill(&points, fur);
        // A light edge along the fold
        let mut band = top;
        band.extend(arc(r, middle - e.up * (e.height * 0.02), l));
        c.fill(&band, fur.map(|v| (v * 1.13).min(255.)));
        points.push(points[0]);
        c.line(&points, line, INK);
    }
    tidy(c, &gone, is_covered(pose, original, &list));
}

/// Takes the upright ears off and closes the skull, for ears that hang
fn cut_ears(c: &mut Canvas, original: &Canvas, pose: &Pose, look: &Look) {
    let ears = ears(&pose.marks);
    if ears.is_empty() {
        return;
    }
    let gone = erase_ears(c, original, pose, &ears, 0.12);
    c.drawn.fill(0.);
    if pose.sprite == "up-right" {
        close_skull(c, pose, look, &ears);
        return tidy(c, &gone, false);
    }
    if pose.side > 0.5 {
        // One line over the head, from ear to ear
        let (a, b) = (&ears[0], &ears[1]);
        let top: Vec<V> = curve(a.left, a.left + (a.tip - a.left) * 0.42, b.right + (b.tip - b.right) * 0.42, b.right).collect();
        for (i, pixel) in c.px.iter_mut().enumerate() {
            let p = place(i);
            let x = (p.0 - a.left.0) / (b.right.0 - a.left.0).max(1.);
            let at = top[(x.clamp(0., 1.) * 14.) as usize];
            // What is left of the ears above it
            if (0. ..=1.).contains(&x) && p.1 < at.1 - 2. && p.1 > at.1 - 50. && (gone.grow_one(i) || p.1 < a.left.1.min(b.right.1) - 1.) {
                *pixel = CLEAR;
            }
        }
        let mut points = top.clone();
        points.extend([b.right - b.up * 7., b.left - b.up * 7., a.right - a.up * 9., a.left - a.up * 5.]);
        let (main, second) = (color(look.main), color(look.second));
        // Patches: the same halves as the rest of the head
        let front = |p: V| if look.pattern == Pattern::Patches { smooth(pose.facing * (p.0 - pose.marks.head.0), -3., 3.) } else { 1. };
        c.fill_with(&points, |p| mix(second, main, front(p)));
        c.line(&top, 2.4, INK);
        return tidy(c, &gone, is_covered(pose, original, &ears));
    }
    for (n, e) in ears.iter().enumerate() {
        let front = (n == 1) == (pose.facing > 0.);
        let fur = if look.pattern == Pattern::Patches && !front { color(look.second) } else { color(look.main) };
        let top: Vec<V> = curve(e.left, e.left + (e.tip - e.left) * 0.24, e.right + (e.tip - e.right) * 0.24, e.right).collect();
        let mut points = top.clone();
        points.extend([e.right - e.up * 6., e.left - e.up * 6.]);
        c.fill(&points, fur);
        c.line(&top, 2.4, INK);
    }
    tidy(c, &gone, is_covered(pose, original, &ears));
}

/// The ears hang from where the upright ones stood
fn hang_ears(c: &mut Canvas, pose: &Pose, look: &Look, face: &Face) {
    let ears = ears(&pose.marks);
    if ears.is_empty() {
        return;
    }
    let (s, f) = (pose.scale, pose.facing);
    let fur = ear_color(look, pose, 0);
    let line = 2.3 * s.max(0.85);
    let back = BACK.contains(&pose.sprite);
    let near = if f > 0. { 0 } else { 1 };
    let mut put = |points: Vec<V>, color: Color| c.shape(points.into_iter().map(|p| face.image(p)).collect(), color, INK, line);
    if pose.side > 0.5 {
        // From the side: a small one behind, a big one in front
        let far = &ears[1 - near];
        let p = far.base + V(2. * f, 1.) * s;
        let v = |x: f32, y: f32| p + V(x * f, y) * s;
        let mut points: Vec<V> = curve(v(-6., 0.), v(-3., -6.), v(6., -5.), v(8., 2.)).collect();
        points.extend(curve(v(8., 2.), v(11., 9.), v(6., 13.), v(3., 11.)));
        points.extend(curve(v(3., 11.), v(0., 8.), v(-3., 4.), v(-6., 0.)));
        put(points, shade(fur, [0.86; 3]));
        let e = &ears[near];
        let long = e.height.min(44. * s) * 1.25;
        let a = e.base + V(-7. * f, 3.) * s;
        let b = e.base + V(8. * f, 1.) * s;
        let tip = a + V(-f * s, long);
        let mut points: Vec<V> = curve(b, b + V(-3. * f, -7.) * s, a + V(3. * f, -8.) * s, a).collect();
        points.extend(curve(a, a + V(-7. * f * s, long * 0.4), tip + V(-7. * f * s, -2.), tip));
        points.extend(curve(tip, tip + V(9. * f * s, 2.), b + V(1. * f * s, long * 0.55), b));
        put(points, fur);
        return;
    }
    for (n, e) in ears.iter().enumerate() {
        let out = if n == 0 { -1. } else { 1. };
        // A tilted head: the ears still hang down, but start where they grow
        let outer = if n == 0 { e.left } else { e.right };
        let inner = if n == 0 { e.right } else { e.left };
        let a = outer + (e.tip - outer) * 0.10 + V(out * 1., 0.);
        let b = outer + (inner - outer) * if back { 0.55 } else { 0.62 } + e.up * (e.height * 0.13);
        let long = e.height.clamp(26. * s, 44. * s) * if back { 0.95 } else { 1.12 };
        let tip = a + V(out * 5. * s, long);
        let mut points: Vec<V> = curve(b, b + V(out * 3., -5.) * s, a + V(out, -9.) * s, a + V(out * 4., 0.) * s).collect();
        points.extend(curve(a + V(out * 4., 0.) * s, a + V(out * 13. * s, long * 0.4), tip + V(out * 7., -2.) * s, tip));
        points.extend(curve(tip, tip + V(-out * 9., 1.) * s, a + V(-out * 3. * s, long * 0.5), b));
        put(points, fur);
    }
}

/// Makes the face rounder: it was drawn wider than tall
struct Face<'a> {
    pose: &'a Pose<'a>,
    round: f32,
}
impl Face<'_> {
    fn scales(&self, d: V) -> V {
        let s = self.pose.scale.max(0.74);
        let r = V(d.0, d.1 / 0.92).len() / s;
        let w = (1. - smooth(r, 34., 64.)) * self.round;
        let jaw = smooth(d.1, 0., 20. * s);
        V(1. + 0.17 * jaw * w, 1. + 0.21 * w)
    }
    fn center(&self) -> V {
        let s = self.pose.scale;
        self.pose.marks.head + V(-3. * self.pose.facing * s * self.pose.side, 3. * s)
    }
    /// Where the pixel shown at `p` comes from
    fn source(&self, p: V) -> V {
        let d = p - self.center();
        let k = self.scales(d);
        self.center() + V(d.0 / k.0, d.1 / k.1)
    }
    /// Where the pixel at `p` goes, the opposite of `source`
    fn image(&self, p: V) -> V {
        let mut q = p;
        for _ in 0..6 {
            q = q + (p - self.source(q));
        }
        q
    }
}

/// A longer snout with a black nose
fn muzzle(c: Canvas, pose: &Pose, face: &Face) -> Canvas {
    let Some(nose) = pose.marks.nose else { return c };
    let (s, f, side) = (pose.scale, pose.facing, pose.side);
    let nose = face.image(nose);
    let center = nose + V(-5. * f * side, 6. - 2. * side) * s;
    let radius = (25. + 5. * side) * s;
    let (kx, ky) = (0.24 - 0.06 * side, 0.22 - 0.09 * side);
    let push = V(7. * f * side, 1. + 0.8 * side) * s;
    let weight = |p: V| 1. - smooth((p - center).len(), radius * 0.45, radius);
    let mut c = c.warp(|p| {
        let w = weight(p);
        if w == 0. {
            return p;
        }
        let d = p - center;
        center + V(d.0 / (1. + kx * w), d.1 / (1. + ky * w)) - push * w
    });
    if pose.marks.nose_hidden {
        return c;
    }
    let nose = nose + V(7.8 * f * side, -0.6 + 1.4 * side) * s;
    let (rx, ry) = ((5.6 - 0.7 * side) * s, (4.5 - 0.1 * side) * s);
    c.ellipse(nose, rx, ry, [38., 27., 29.]);
    c.ellipse(nose + V(-rx * 0.2, -ry * 0.42), rx * 0.32, ry * 0.24, [150., 140., 145.]);
    c
}

fn find_hand(original: &Canvas, pose: &Pose) -> Mask {
    let head = pose.marks.head;
    let reach = if pose.sprite == "happy-pet" { 2. } else { 20. };
    let skin = Mask::new(|i| {
        let ([r, g, b, a], p) = (original.px[i], place(i));
        r > 215. && g > 130. && g < 205. && b > 75. && b < 165. && a > 200. && p.1 < head.1 - reach && p.0 > head.0 - 14.
    });
    let mut hand = Mask(vec![false; N * N]);
    for part in skin.parts().iter().filter(|p| p.len() > 20) {
        part.iter().for_each(|&i| hand.0[i] = true);
    }
    hand.grow(2).shrink(2).grow(2)
}

/// Gives pixels the color of the nearest one that is a good source
fn fill_in(c: &mut Canvas, hole: &Mask, good: impl Fn(usize) -> bool) {
    let mut from: Vec<Option<usize>> = (0..N * N).map(|i| (!hole.0[i] && good(i)).then_some(i)).collect();
    let mut queue: std::collections::VecDeque<usize> = (0..N * N).filter(|&i| from[i].is_some()).collect();
    while let Some(i) = queue.pop_front() {
        let (x, y) = (i % N, i / N);
        let next = [(x > 0).then(|| i - 1), (x < N - 1).then(|| i + 1), (y > 0).then(|| i - N), (y < N - 1).then(|| i + N)];
        for j in next.into_iter().flatten() {
            if from[j].is_none() {
                from[j] = from[i];
                queue.push_back(j);
            }
        }
    }
    let old = c.px.clone();
    for i in (0..N * N).filter(|&i| hole.0[i]) {
        c.px[i] = from[i].map_or(CLEAR, |j| old[j]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_image_has_marks() {
        let count: usize =
            marks::MARKS.iter().map(|(sprite, lines)| (0..lines.lines().count()).filter(|&i| marks(sprite, i).is_some()).count()).sum();
        assert_eq!(count, 129);
    }

    #[test]
    fn broken_png_is_refused() {
        let good = include_bytes!("../../../assets/ginger/groom-0.png");
        assert_eq!(png::decode(good).unwrap().2.len(), N * N * 4);
        for cut in (0..good.len() - 12).step_by(97) {
            assert!(png::decode(&good[..cut]).is_none());
        }
        for at in (0..good.len()).step_by(61) {
            let mut bad = good.to_vec();
            bad[at] ^= 0x55;
            png::decode(&bad); // any answer will do, but no panic
        }
    }
}

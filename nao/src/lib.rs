// SPDX-License-Identifier: GPL-3.0-or-later
//! Hai con mèo và giao diện C cho vỏ từng hệ điều hành.
pub mod meo;
use meo::*;

#[repr(C)] #[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Hien { pub bat: bool, pub lat: bool, pub bam: bool, pub hinh: u16, pub x: i32, pub y: i32 }
#[repr(C)] #[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct KetQua { pub meo: [Hien; 2], pub ngu: bool }

pub struct Nha { sc: Screens, ring: f64, seed: u64, cats: [Option<Cat>; 2] }
impl Nha {
    pub fn new(seed: u64) -> Nha { Nha { sc: Screens { list: vec![[0., 0., 1280., 720., 0., 0., 1280., 720.]], size: 96. }, ring: 150., seed: seed % 2147483646 + 1, cats: [None, None] } }
    pub fn screens(&mut self, l: &[[f64; 8]]) { if !l.is_empty() { self.sc.list = l.to_vec() } }
    pub fn setup(&mut self, size: f64, ring: f64, on: [bool; 2]) {
        let changed = size != self.sc.size || ring != self.ring; self.sc.size = size; self.ring = ring;
        for i in 0..2 {
            if !on[i] { self.cats[i] = None } else if changed || self.cats[i].is_none() {
                let m = self.sc.list[0]; let b = self.sc.at(m[0] + 1., m[1] + 1.); let rng = Rng((self.seed + i as u64 * 7919) % 2147483646 + 1);
                self.cats[i] = Some(if i == 0 { Cat::cam(size, ring, Pt { x: (b.left + b.right) / 2., y: (b.top + b.bottom) / 2. }, rng) } else { Cat::tam_the(size, ring, Pt { x: b.right, y: b.bottom }, rng) });
            }
        }
    }
    pub fn press(&mut self, i: usize, x: f64, y: f64) { if let Some(c) = self.cats.get_mut(i).and_then(|c| c.as_mut()) { c.press(Pt { x, y }) } }
    pub fn step(&mut self, dt: f64, x: f64, y: f64, down: bool) -> KetQua {
        let cur = Pt { x, y }; let mut out = KetQua { ngu: true, ..Default::default() }; let h = self.sc.size * 0.4 / 2.;
        for i in 0..2 {
            let other = if i == 1 { self.cats[0].as_ref().map(|c| (c.p, c.stop())) } else { None };
            let Some(c) = self.cats[i].as_mut() else { continue };
            let over = |c: &Cat| (x - c.p.x).abs() < h && (y - c.p.y).abs() < h;
            if c.pressing && !down { c.release(cur, &self.sc) }
            let hov = c.state == State::SulkSleep && over(c);
            if i == 0 { c.tick(dt, cur, hov, &self.sc) } else { c.step(dt, cur, hov, other, &self.sc) }
            if c.state != State::Sleep || c.pressing { out.ngu = false }
            let first: usize = SPRITES[..c.sprite].iter().map(|s| s.1).sum();
            out.meo[i] = Hien { bat: true, lat: c.mirrored(), bam: over(c) || c.pressing, hinh: (first + c.frame) as u16, x: (c.p.x + 0.5).floor() as i32, y: (c.p.y + 0.5).floor() as i32 };
        }
        out
    }
    pub fn gap(&self) -> f64 { match (&self.cats[0], &self.cats[1]) { (Some(a), Some(b)) => dist(a.p, b.p), _ => f64::INFINITY } }
}
/// Tên file của hình thứ i, và tên bộ hình chứa nó
pub fn ten(mut i: usize) -> (&'static str, usize) { for (n, c) in SPRITES { if i < c { return (n, i) } i -= c } ("groom", 0) }
/// Điểm đứng yên khi phóng hình (theo chiều cao), và độ phóng
pub fn neo_va_co(ten: &str) -> (f64, f64) {
    let s = match ten { "sleep" | "stretch" => 1.06, "sad" | "pet" => 1.17, "held" => 1.03, "right" | "left" | "up-left" | "up-right" => 1.1, "down-right" | "down-left" => 1.05,
        "south-southeast" | "south-southwest" | "sleep-ear" => 1.13, "down" => 1.22, "up" => 1.08, "swipe" | "roll" => 1.2, "tumble" => 1.16, "jump" => 1.18, "turn" => 1.24, "happy-pet" => 1.12, "hunt" => 1.48, _ => 1.0 };
    (if ten == "held" { 0.5 - HELD_OFFSET / BASE_SIZE } else { 300. / 384. }, s)
}

// ---- giao diện C, vỏ Mac dùng ----
#[no_mangle] pub extern "C" fn meo_tao(seed: u64) -> *mut Nha { Box::into_raw(Box::new(Nha::new(seed))) }
/// # Safety
/// n màn hình, mỗi cái 8 số
#[no_mangle] pub unsafe extern "C" fn meo_man_hinh(h: *mut Nha, p: *const [f64; 8], n: usize) { (*h).screens(std::slice::from_raw_parts(p, n)) }
/// # Safety
/// h lấy từ meo_tao
#[no_mangle] pub unsafe extern "C" fn meo_dat(h: *mut Nha, size: f64, ring: f64, a: bool, b: bool) { (*h).setup(size, ring, [a, b]) }
/// # Safety
/// h lấy từ meo_tao
#[no_mangle] pub unsafe extern "C" fn meo_nhan(h: *mut Nha, i: usize, x: f64, y: f64) { (*h).press(i, x, y) }
/// # Safety
/// h lấy từ meo_tao
#[no_mangle] pub unsafe extern "C" fn meo_buoc(h: *mut Nha, dt: f64, x: f64, y: f64, down: bool, out: *mut KetQua) { *out = (*h).step(dt, x, y, down) }

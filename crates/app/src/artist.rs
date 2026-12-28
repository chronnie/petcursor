// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the images of one pet when they are first needed, and keeps the latest ones.
use petcursor_art::{draw, png, Look};
use petcursor_brain::{frame_count, frame_name};

// `IMAGES`: sprite, index and PNG file of every image. `FRAMES`: the image of each frame
// of the brain, and whether it is mirrored.
include!(concat!(env!("OUT_DIR"), "/images.rs"));

/// Width and height of an image
pub const IMAGE_SIZE: usize = 192;

/// A square picture without its empty border, which is most of it
pub struct Cropped {
    side: usize,
    left: usize,
    top: usize,
    width: usize,
    pixels: Vec<u32>,
}

impl Cropped {
    /// Pixels are empty when all their bits are zero
    pub fn new(picture: &[u32], side: usize) -> Cropped {
        let used = |i: usize| picture[i] != 0;
        let rows = (0..side).filter(|y| (0..side).any(|x| used(y * side + x)));
        let (top, bottom) = rows.fold((side, 0), |(a, b), y| (a.min(y), b.max(y + 1)));
        let columns = (0..side).filter(|x| (top..bottom).any(|y| used(y * side + x)));
        let (left, right) = columns.fold((side, 0), |(a, b), x| (a.min(x), b.max(x + 1)));
        let width = right.saturating_sub(left);
        let pixels = (top..bottom).flat_map(|y| &picture[y * side + left..][..width]).copied().collect();
        Cropped { side, left, top, width, pixels }
    }

    pub fn copy_to(&self, picture: &mut [u32]) {
        picture.fill(0);
        for (row, line) in self.pixels.chunks(self.width.max(1)).enumerate() {
            picture[(self.top + row) * self.side + self.left..][..self.width].copy_from_slice(line);
        }
    }
}

/// The latest pictures, up to a number of them
pub struct Recent<K, V> {
    keep: usize,
    list: Vec<(K, V)>,
}

impl<K: PartialEq + Copy, V> Recent<K, V> {
    pub fn new(keep: usize) -> Recent<K, V> {
        Recent { keep, list: Vec::new() }
    }
    pub fn clear(&mut self) {
        self.list.clear();
    }
    pub fn get(&mut self, key: K, make: impl FnOnce() -> V) -> &V {
        if let Some(i) = self.list.iter().position(|e| e.0 == key) {
            self.list[i..].rotate_left(1);
        } else {
            if self.list.len() >= self.keep {
                self.list.remove(0);
            }
            self.list.push((key, make()));
        }
        &self.list.last().unwrap().1
    }
}

pub struct Artist {
    look: Look,
    drawn: Recent<u16, Cropped>,
}

impl Artist {
    pub fn new(look: Look) -> Artist {
        // All images there are; without their borders that is about 5 MB
        Artist { look, drawn: Recent::new(IMAGES.len()) }
    }

    /// Returns whether that changed anything
    pub fn set_look(&mut self, look: Look) -> bool {
        let changed = look != self.look;
        if changed {
            self.look = look;
            self.drawn.clear();
        }
        changed
    }

    /// Pixels with the bytes R, G, B and A, and whether to show them mirrored
    pub fn image(&mut self, frame: usize) -> (Vec<u32>, bool) {
        let (image, mirrored) = FRAMES[frame];
        let look = &self.look;
        let drawn = self.drawn.get(image, || {
            let (sprite, index, file) = IMAGES[image as usize];
            let source = png::decode(file).map(|p| p.2).unwrap_or_else(|| vec![0; IMAGE_SIZE * IMAGE_SIZE * 4]);
            let pixel = |p: &[u8]| if p[3] == 0 { 0 } else { u32::from_le_bytes([p[0], p[1], p[2], p[3]]) };
            let picture: Vec<u32> = draw(sprite, index, &source, look).chunks(4).map(pixel).collect();
            Cropped::new(&picture, IMAGE_SIZE)
        });
        let mut out = vec![0; IMAGE_SIZE * IMAGE_SIZE];
        drawn.copy_to(&mut out);
        (out, mirrored)
    }
}

/// What the pet in the settings window does: sits, runs, turns to you, sleeps
pub fn preview_frame(tick: usize) -> usize {
    const SCENES: [(&str, usize, usize, usize); 5] =
        [("jump", 1, 14, 1), ("right", 4, 1, 5), ("groom", 8, 3, 1), ("down", 4, 1, 4), ("sleep", 2, 7, 2)];
    let length: usize = SCENES.iter().map(|s| s.1 * s.2 * s.3).sum();
    let mut t = tick % length;
    for (sprite, frames, hold, times) in SCENES {
        if t < frames * hold * times {
            let index = t / hold % frames;
            return (0..frame_count()).find(|&i| frame_name(i) == (sprite, index)).unwrap_or(0);
        }
        t -= frames * hold * times;
    }
    0
}
/// Milliseconds between two ticks of the preview
pub const PREVIEW_TICK: u32 = 83;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cropping_loses_nothing() {
        let mut picture = vec![0; 81];
        let mut back = vec![7; 81];
        Cropped::new(&picture, 9).copy_to(&mut back);
        assert_eq!(picture, back);
        (picture[12], picture[52], picture[80]) = (1, 2, 3);
        Cropped::new(&picture, 9).copy_to(&mut back);
        assert_eq!(picture, back);
    }

    #[test]
    fn every_look_can_draw_every_frame() {
        for (name, look) in petcursor_art::PRESETS {
            let mut artist = Artist::new(look);
            for frame in 0..frame_count() {
                let (image, _) = artist.image(frame);
                let seen = image.iter().filter(|p| **p >> 24 > 128).count();
                assert!((2000..15000).contains(&seen), "{name}, {:?}: {seen} pixels", frame_name(frame));
            }
        }
        (0..500).for_each(|t| assert!(preview_frame(t) < frame_count()));
    }
}

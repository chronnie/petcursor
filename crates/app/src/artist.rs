// SPDX-License-Identifier: GPL-3.0-or-later
//! Draws the images of one pet when they are first needed, and keeps the latest ones.
use petcursor_art::{draw, png, Look};
use petcursor_brain::{frame_count, frame_name};
use std::rc::Rc;

// `IMAGES`: sprite, index and PNG file of every image. `FRAMES`: the image of each frame
// of the brain, and whether it is mirrored.
include!(concat!(env!("OUT_DIR"), "/images.rs"));

/// Width and height of an image
pub const IMAGE_SIZE: usize = 192;

pub struct Artist {
    look: Look,
    keep: usize,
    drawn: Vec<(u16, Rc<Vec<u8>>)>,
}

impl Artist {
    pub fn new(look: Look, keep: usize) -> Artist {
        Artist { look, keep, drawn: Vec::new() }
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

    /// RGBA pixels, and whether to show them mirrored
    pub fn image(&mut self, frame: usize) -> (Rc<Vec<u8>>, bool) {
        let (image, mirrored) = FRAMES[frame];
        if let Some(i) = self.drawn.iter().position(|d| d.0 == image) {
            let hit = self.drawn.remove(i);
            self.drawn.push(hit);
        } else {
            let (sprite, index, file) = IMAGES[image as usize];
            let source = png::decode(file).map(|p| p.2).unwrap_or_else(|| vec![0; IMAGE_SIZE * IMAGE_SIZE * 4]);
            if self.drawn.len() >= self.keep {
                self.drawn.remove(0);
            }
            self.drawn.push((image, Rc::new(draw(sprite, index, &source, &self.look))));
        }
        (self.drawn.last().unwrap().1.clone(), mirrored)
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
    fn every_look_can_draw_every_frame() {
        for (name, look) in petcursor_art::PRESETS {
            let mut artist = Artist::new(look, 4);
            for frame in 0..frame_count() {
                let (image, _) = artist.image(frame);
                let seen = image.chunks_exact(4).filter(|p| p[3] > 128).count();
                assert!((2000..15000).contains(&seen), "{name}, {:?}: {seen} pixels", frame_name(frame));
            }
        }
        (0..500).for_each(|t| assert!(preview_frame(t) < frame_count()));
    }
}

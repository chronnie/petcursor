// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg_attr(windows, windows_subsystem = "windows")]

// `FRAMES`: every image of both cats, in the order the brain numbers them
include!(concat!(env!("OUT_DIR"), "/frames.rs"));

/// The window is wider than the cat's box, so that enlarged frames are not cut off
const WINDOW_SCALE: f64 = 1.8;
/// Menu titles and cat sizes in points
const SIZES: [(&str, u32); 3] = [("Small", 72), ("Medium", 96), ("Large", 136)];
/// How far from the pointer the cats sit down, in points
const REST_DISTANCE: f64 = 150.;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

fn main() {
    #[cfg(target_os = "macos")]
    macos::run();
    #[cfg(windows)]
    windows::run();
}

// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg_attr(windows, windows_subsystem = "windows")]
// On other systems only the shared parts are built, for their tests
#![cfg_attr(not(any(windows, target_os = "macos")), allow(dead_code))]

mod artist;
#[cfg(target_os = "macos")]
mod macos;
mod settings;
#[cfg(windows)]
mod windows;

/// The window is wider than the pet's box, so that enlarged frames are not cut off
const WINDOW_SCALE: f64 = 1.8;
/// Images kept per pet
const KEEP: usize = 24;

fn main() {
    #[cfg(target_os = "macos")]
    macos::run();
    #[cfg(windows)]
    windows::run();
    #[cfg(not(any(windows, target_os = "macos")))]
    eprintln!("PetCursor runs on Windows and macOS. For GNOME, see gnome/install.sh.");
}

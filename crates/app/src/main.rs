// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(target_os = "macos")]
mod macos;
#[cfg(windows)]
mod windows;

/// The window is wider than the pet's box, so that enlarged frames are not cut off
#[cfg(any(windows, target_os = "macos"))]
const WINDOW_SCALE: f64 = 1.8;
fn main() {
    #[cfg(target_os = "macos")]
    macos::run();
    #[cfg(windows)]
    windows::run();
    #[cfg(not(any(windows, target_os = "macos")))]
    eprintln!("This program is for Windows and macOS. For GNOME, run gnome/install.sh.");
}

// SPDX-License-Identifier: GPL-3.0-or-later
#![cfg_attr(windows, windows_subsystem = "windows")]
include!(concat!(env!("OUT_DIR"), "/hinh.rs"));
/// Cửa sổ rộng hơn ô mèo để hình phóng to không bị cắt
const KHUNG: f64 = 1.8;
const CO: [(&str, u32); 3] = [("Cỡ nhỏ", 72), ("Cỡ vừa", 96), ("Cỡ lớn", 136)];
const CACH: f64 = 150.;
#[cfg(windows)] mod win;
#[cfg(target_os = "macos")] mod mac;
fn main() {
    #[cfg(windows)] win::chay();
    #[cfg(target_os = "macos")] mac::chay();
}

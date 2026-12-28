// SPDX-License-Identifier: GPL-3.0-or-later
//! Embeds the images of the ginger cat, from which every pet is drawn.
use std::{env, fmt::Write, fs, path::Path};

fn main() {
    let assets = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../assets/ginger").canonicalize().unwrap();
    println!("cargo:rerun-if-changed={}", assets.display());
    let mut images = Vec::new();
    let mut frames = String::new();
    for i in 0..petcursor_brain::frame_count() {
        let (sprite, index) = petcursor_brain::frame_name(i);
        let (sprite, mirrored) = petcursor_art::drawn_as(sprite);
        let at = images.iter().position(|n| *n == (sprite, index)).unwrap_or_else(|| {
            images.push((sprite, index));
            images.len() - 1
        });
        write!(frames, "({at}, {mirrored}), ").unwrap();
    }
    let mut out = format!("static IMAGES: [(&str, usize, &[u8]); {}] = [\n", images.len());
    for (sprite, index) in images {
        writeln!(out, "({sprite:?}, {index}, include_bytes!({:?})),", assets.join(format!("{sprite}-{index}.png"))).unwrap();
    }
    write!(out, "];\nstatic FRAMES: [(u16, bool); {}] = [{frames}];\n", petcursor_brain::frame_count()).unwrap();
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("images.rs"), out).unwrap();

    // The compiled icon and manifest, see packaging/windows
    println!("cargo:rerun-if-env-changed=PETCURSOR_RES");
    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        if let Ok(res) = env::var("PETCURSOR_RES") {
            println!("cargo:rustc-link-arg-bins={res}");
        }
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Embeds every image into the executable, in the order the brain numbers them.
use std::{env, fmt::Write, fs, path::Path};

fn main() {
    let assets = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../assets").canonicalize().unwrap();
    let count = petcursor_brain::frame_count();
    let mut out = format!("pub static FRAMES: [[&[u8]; {count}]; 2] = [");
    for cat in ["ginger", "calico"] {
        out.push('[');
        for i in 0..count {
            let (sprite, index) = petcursor_brain::frame_name(i);
            let file = assets.join(cat).join(format!("{sprite}-{index}.png"));
            write!(out, "include_bytes!({file:?}),").unwrap();
        }
        out.push_str("],");
        println!("cargo:rerun-if-changed={}", assets.join(cat).display());
    }
    out.push_str("];");
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("frames.rs"), out).unwrap();

    // The compiled icon, see packaging/windows
    println!("cargo:rerun-if-env-changed=PETCURSOR_RES");
    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        if let Ok(res) = env::var("PETCURSOR_RES") {
            println!("cargo:rustc-link-arg-bins={res}");
        }
    }
}

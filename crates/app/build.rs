// SPDX-License-Identifier: GPL-3.0-or-later
use std::env;

fn main() {
    // The compiled icon and manifest, see packaging/windows
    println!("cargo:rerun-if-env-changed=PETCURSOR_RES");
    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        if let Ok(res) = env::var("PETCURSOR_RES") {
            println!("cargo:rustc-link-arg-bins={res}");
        }
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes every image of a preset as raw RGBA, 192x192 each, for looking at them:
//! cargo run --release -p petcursor-art --example sheet -- "Corgi" out.raw [sprite-index ...]
use petcursor_art::{draw, png, PRESETS};
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let look = PRESETS.iter().find(|p| p.0 == args[0]).expect("a preset").1;
    let mut out = Vec::new();
    let start = std::time::Instant::now();
    for name in &args[2..] {
        let (sprite, index) = name.rsplit_once('-').unwrap();
        let file = std::fs::read(format!("assets/ginger/{name}.png")).unwrap();
        out.extend(draw(sprite, index.parse().unwrap(), &png::decode(&file).unwrap().2, &look));
    }
    eprintln!("{}: {:.1} ms an image", args[0], start.elapsed().as_secs_f64() * 1000. / (args.len() - 2) as f64);
    std::fs::write(&args[1], out).unwrap();
}

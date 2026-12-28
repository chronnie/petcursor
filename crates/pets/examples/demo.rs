// SPDX-License-Identifier: GPL-3.0-or-later
//! Writes a short scene for tools/make_demo.py: the pointer runs around, three pets
//! follow, and then they rest.
//! cargo run --release -p petcursor-pets --example demo -- <file>
use petcursor_brain::{anchor_and_scale, frame_name, World};
use petcursor_pets::{
    artist::{Artist, IMAGE_SIZE},
    settings::Settings,
};
use std::io::Write;

const WIDTH: f64 = 760.;
const HEIGHT: f64 = 420.;
const STOPS: [(f64, f64); 4] = [(600., 120.), (330., 320.), (170., 150.), (390., 200.)];

fn main() {
    let mut settings = Settings::default();
    settings.add();
    settings.distance = 125;
    let mut world = World::new(12);
    world.set_screens(&[[0., 0., WIDTH, HEIGHT, 0., 0., WIDTH, HEIGHT]]);
    world.configure(&settings.for_brain(1.), settings.distance as f64);
    let mut artists: Vec<Artist> = settings.pets.iter().map(|p| Artist::new(p.look)).collect();

    let mut out = std::io::BufWriter::new(std::fs::File::create(std::env::args().nth(1).expect("a file")).unwrap());
    let mut write = |numbers: &[f64]| numbers.iter().for_each(|n| out.write_all(&n.to_le_bytes()).unwrap());
    write(&[WIDTH, HEIGHT, IMAGE_SIZE as f64, artists.len() as f64]);
    let (mut x, mut y) = (120., 260.);
    let mut pictures: Vec<Vec<u32>> = Vec::new();
    for n in 0..60 * 12 {
        let goal = STOPS[(n / 90).min(STOPS.len() - 1)];
        x += (goal.0 - x) * 0.05;
        y += (goal.1 - y) * 0.05;
        let step = world.step(1. / 60., x, y, false);
        if n % 5 != 0 {
            continue;
        }
        // The pointer, then x, y, size, height of the paws and mirrored of every pet
        write(&[x, y]);
        for ((v, p), artist) in step.pets.iter().zip(&settings.pets).zip(&mut artists) {
            let (picture, flipped) = artist.image(v.frame as usize);
            let (anchor, scale) = anchor_and_scale(frame_name(v.frame as usize).0);
            write(&[v.x as f64, v.y as f64, p.size as f64, scale, anchor, (v.mirrored != flipped) as u8 as f64]);
            pictures.push(picture);
        }
    }
    for p in pictures.iter().flatten() {
        out.write_all(&p.to_le_bytes()).unwrap();
    }
}

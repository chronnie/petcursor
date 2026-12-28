// SPDX-License-Identifier: GPL-3.0-or-later
//! The Rust brain must do exactly what the JavaScript one does. tools/record_trace.js
//! records inputs and results of the JavaScript brain; this replays them.
use petcursor_brain::{Pet, Place, World};

#[test]
fn matches_js() {
    let trace = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/trace.txt");
    let trace = std::fs::read_to_string(trace).expect("run tools/bundle_brain.sh and tools/record_trace.js first");
    let mut world = World::new(41);
    world.set_screens(&[[0., 0., 1920., 1080., 0., 30., 1920., 1010.], [1920., 0., 1280., 1024., 1920., 0., 1280., 984.]]);
    let pet = Pet { size: 97., place: Place::Around };
    world.configure(&[pet, pet], 150.);
    for (n, line) in trace.lines().enumerate() {
        let (input, expected) = line.split_once('|').unwrap();
        // dt, x, y, button down, index of the pressed cat or -1
        let v: Vec<f64> = input.split(',').map(|s| s.parse().unwrap()).collect();
        if v[4] >= 0. {
            world.press(v[4] as usize, v[1], v[2]);
        }
        let step = world.step(v[0], v[1], v[2], v[3] == 1.);
        let cat = |i: usize| {
            let c = step.pets[i];
            format!("{},{},{},{},{}", c.frame, c.mirrored as u8, c.x, c.y, c.interactive as u8)
        };
        assert_eq!(format!("{};{};{}", cat(0), cat(1), step.all_asleep as u8), expected, "differs at step {n}");
    }
}

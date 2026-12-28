// SPDX-License-Identifier: GPL-3.0-or-later
//! Three pets on two screens, with every mix of places and sizes.
use petcursor_brain::{cat::Rng, Pet, Place, World};

const SCREENS: [[f64; 8]; 2] = [[0., 0., 1920., 1080., 0., 30., 1920., 1010.], [1920., 0., 1280., 1024., 1920., 0., 1280., 984.]];
const PLACES: [Place; 9] = [
    Place::Around,
    Place::Left,
    Place::Right,
    Place::Above,
    Place::Below,
    Place::TopLeft,
    Place::TopRight,
    Place::BottomLeft,
    Place::BottomRight,
];

/// Lets a made-up user move the pointer for a while
fn play(world: &mut World, rng: &mut Rng, minutes: usize, mut check: impl FnMut(&World, &petcursor_brain::Step, usize)) {
    let (mut x, mut y) = (900., 500.);
    let (mut goal, mut wait) = ((x, y), 0);
    for n in 0..minutes * 3600 {
        if wait == 0 {
            let s = SCREENS[(rng.roll() < 0.4) as usize];
            let corner = rng.roll() < 0.25;
            let mut pick = || if corner { (rng.roll() < 0.5) as u8 as f64 * 0.998 + 0.001 } else { rng.roll() };
            goal = (s[0] + pick() * s[2], s[1] + pick() * s[3]);
            wait = 60 + (rng.roll() * 800.) as usize;
        }
        wait -= 1;
        let d = f64::hypot(goal.0 - x, goal.1 - y);
        if d > 0. {
            let k = d.min(22.) / d;
            x += (goal.0 - x) * k;
            y += (goal.1 - y) * k;
        }
        let step = world.step(1. / 60., x, y, false);
        check(world, &step, n);
    }
}

#[test]
fn pets_never_overlap() {
    let mut rng = Rng(2024);
    let mut closest = f64::INFINITY;
    let (mut asleep, mut total) = (0, 0);
    for round in 0..60 {
        let mut world = World::new(round);
        world.set_screens(&SCREENS);
        let pets: Vec<Pet> = (0..3)
            .map(|_| Pet {
                size: 64. + (rng.roll() * 100.).round(),
                place: if round < 20 { Place::Around } else { PLACES[(rng.roll() * 9.) as usize] },
            })
            .collect();
        world.configure(&pets, 100. + rng.roll() * 150.);
        play(&mut world, &mut rng, 6, |w, step, n| {
            assert!(step.pets.iter().all(|p| (-200..3400).contains(&p.x) && (-200..1300).contains(&p.y)), "a pet is lost");
            total += 1;
            asleep += step.all_asleep as usize;
            if n > 300 {
                let gap = w.smallest_gap();
                assert!(gap > 0., "{pets:?} overlap by {gap:.1} after {n} steps");
                closest = closest.min(gap);
            }
        });
    }
    println!("closest: {closest:.1}px between the boxes, all asleep {}% of the time", asleep * 100 / total);
    assert!(asleep * 100 / total > 3, "they never come to rest");
}

#[test]
fn places_are_kept() {
    let sides: [(Place, fn(f64, f64) -> bool); 4] = [
        (Place::Left, |x, _| x < -100.),
        (Place::Right, |x, _| x > 100.),
        (Place::Above, |_, y| y < -100.),
        (Place::Below, |_, y| y > 100.),
    ];
    for (place, ok) in sides {
        let mut world = World::new(1);
        world.set_screens(&SCREENS);
        world.configure(&[Pet { size: 96., place }], 150.);
        let step = (0..900).map(|_| world.step(1. / 60., 960., 540., false)).last().unwrap();
        let p = step.pets[0];
        assert!(ok(p.x as f64 - 960., p.y as f64 - 540.), "{place:?}: {p:?}");
    }
}

#[test]
fn it_lives_in_its_corner() {
    let mut world = World::new(1);
    world.set_screens(&SCREENS);
    let pet = Pet { size: 96., place: Place::BottomRight };
    world.configure(&[pet, pet], 150.);
    let mut run = |x: f64, y: f64| (0..900).map(|_| world.step(1. / 60., x, y, false)).last().unwrap().pets;
    let home = run(300., 300.);
    assert!(home[0].x > 1850 && home[0].y > 970, "{home:?}");
    assert!((1650..1780).contains(&home[1].x) && home[1].y > 970, "{home:?}");
    let out = run(1700., 850.);
    let far = |p: &petcursor_brain::PetView| f64::hypot(p.x as f64 - 1700., p.y as f64 - 850.);
    assert!(out.iter().all(|p| far(p) < 200.), "they did not come out: {out:?}");
    assert!(run(300., 300.)[0].x > 1850, "it did not go home");
}

#[test]
fn changing_one_pet_leaves_the_others_alone() {
    let mut world = World::new(1);
    let pet = Pet { size: 96., place: Place::Around };
    world.configure(&[pet, pet], 150.);
    let before = (0..600).map(|_| world.step(1. / 60., 640., 360., false)).last().unwrap();
    world.configure(&[pet, Pet { size: 128., ..pet }, pet], 150.);
    let after = world.step(1. / 60., 640., 360., false);
    assert_eq!(after.pets.len(), 3);
    assert_eq!(before.pets[0].x, after.pets[0].x);
    assert!((before.pets[1].x - after.pets[1].x).abs() < 40);
    world.configure(&[], 150.);
    assert!(world.step(1. / 60., 0., 0., false).pets.is_empty());
}

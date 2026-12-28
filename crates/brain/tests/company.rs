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
    let (mut asleep, mut total, mut jumps) = (0, 0, 0);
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
        let mut last: Vec<(i32, i32)> = Vec::new();
        play(&mut world, &mut rng, 6, |w, step, n| {
            let now: Vec<(i32, i32)> = step.pets.iter().map(|p| (p.x, p.y)).collect();
            let far = |(i, a): (usize, &(i32, i32))| f64::hypot((a.0 - now[i].0) as f64, (a.1 - now[i].1) as f64) > pets[i].size * 0.3;
            jumps += last.iter().enumerate().any(far) as usize;
            last = now;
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
    println!("closest: {closest:.1}px between the boxes, {jumps} jumps in 6 hours, all asleep {}% of the time", asleep * 100 / total);
    assert!(jumps < 6, "{jumps} jumps");
    assert!(asleep * 100 / total > 3, "they never come to rest");
}

#[test]
fn places_are_kept() {
    type IsThere = fn(f64, f64) -> bool;
    let sides: [(Place, IsThere); 4] = [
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
fn it_goes_home_past_the_pointer() {
    // The third pet starts at the other side of a small screen
    let mut world = World::new(1);
    world.set_screens(&[[0., 0., 1024., 768., 0., 0., 1024., 720.]]);
    let pet = Pet { size: 96., place: Place::Around };
    world.configure(&[pet, pet, Pet { place: Place::BottomRight, ..pet }], 150.);
    let p = (0..900).map(|_| world.step(1. / 60., 500., 380., false)).last().unwrap().pets[2];
    assert!(p.x > 950 && p.y > 640, "{p:?}");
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

/// Moves the pointer to a pet, slowly like a user, and says whether it is there
fn catch(world: &mut World, pet: usize, from: (f64, f64)) -> bool {
    let (mut x, mut y) = from;
    for _ in 0..240 {
        let p = world.step(1. / 60., x, y, false).pets[pet];
        let (dx, dy) = (p.x as f64 - x, p.y as f64 - y);
        let k = (8. / f64::hypot(dx, dy).max(8.)).min(1.);
        (x, y) = (x + dx * k, y + dy * k);
        if p.interactive {
            return true;
        }
    }
    false
}

#[test]
fn every_pet_can_be_touched() {
    for place in PLACES {
        for pet in 0..3 {
            let mut world = World::new(5);
            world.set_screens(&SCREENS);
            world.configure(&[Pet { size: 96., place }; 3], 150.);
            (0..900).for_each(|_| {
                world.step(1. / 60., 900., 500., false);
            });
            assert!(catch(&mut world, pet, (900., 500.)), "pet {pet} with {place:?} runs away");
        }
    }
}

#[test]
fn a_held_pet_goes_with_the_pointer() {
    let mut world = World::new(5);
    world.set_screens(&SCREENS);
    world.configure(&[Pet { size: 96., place: Place::Around }; 2], 150.);
    (0..600).for_each(|_| {
        world.step(1. / 60., 900., 500., false);
    });
    let p = world.step(1. / 60., 900., 500., false).pets[1];
    let (x, y) = (p.x as f64, p.y as f64);
    world.step(1. / 60., x, y, true);
    world.press(1, x, y);
    let carry = |w: &mut World, down| (0..60).map(|i| w.step(1. / 60., x + 5. * i as f64, y - 2. * i as f64, down)).last().unwrap().pets[1];
    let p = carry(&mut world, true);
    assert!((p.x as f64 - x - 295.).abs() < 5., "not held: {p:?}");
    world.step(1. / 60., x + 300., y - 130., false);
    let p = (0..30).map(|_| world.step(1. / 60., x + 300., y - 130., false)).last().unwrap().pets[1];
    assert!(p.x as f64 > x + 320., "not thrown: {p:?}");
}

/// Plays with the pets until every image was on the screen
#[test]
fn every_frame_is_used() {
    let mut world = World::new(3);
    world.set_screens(&SCREENS);
    world.configure(&[Pet { size: 97., place: Place::Around }; 3], 150.);
    let mut rng = Rng(5);
    let mut seen = vec![false; petcursor_brain::frame_count()];
    let (mut x, mut y, mut goal, mut wait) = (900., 500., (900., 500.), 0.);
    let (mut hold, mut shake) = (0, 0);
    let mut pets = Vec::new();
    for n in 0..1_500_000 {
        if shake > 0 {
            shake -= 1;
            x += if n % 8 < 4 { 14. } else { -14. };
        } else {
            wait -= 1.;
            if wait <= 0. {
                wait = 40. + rng.roll() * 900.;
                let choice = rng.roll();
                goal = (rng.roll() * 3200., rng.roll() * 1020.);
                if choice < 0.4 && !pets.is_empty() {
                    let p: petcursor_brain::PetView = pets[(rng.roll() * 3.) as usize];
                    goal = (p.x as f64, p.y as f64 - if rng.roll() < 0.4 { 8. } else { 0. });
                    wait = 60.;
                } else if choice < 0.45 {
                    shake = 40;
                } else if choice < 0.55 {
                    goal = (x + (rng.roll() - 0.5) * 60., y + (rng.roll() - 0.5) * 60.);
                }
            }
            x += (goal.0 - x) * 0.1;
            y += (goal.1 - y) * 0.1;
        }
        if hold > 0 {
            hold -= 1;
        } else if rng.roll() < 0.05 {
            if let Some(i) = pets.iter().position(|p| p.interactive) {
                world.press(i, x, y);
                hold = if rng.roll() < 0.6 { 4 } else { 60 };
            }
        }
        pets = world.step(1. / 64., x, y, hold > 0).pets;
        pets.iter().for_each(|p| seen[p.frame as usize] = true);
    }
    let missing: Vec<_> = (0..seen.len()).filter(|&i| !seen[i]).map(petcursor_brain::frame_name).collect();
    assert!(missing.is_empty(), "never shown: {missing:?}");
}

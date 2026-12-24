#![allow(clippy::unwrap_used)]

use super::*;
use crate::physics::{Body, MoveInput, MovementSettings, step_with};
use glam::DVec3;

fn read(text: &str) -> (Option<MobDef>, Vec<PackError>) {
    let mut errors = Vec::new();
    let def: MobDef = ron::from_str(text).unwrap();
    (def.checked(1.4, Path::new("cow.ron"), &mut errors), errors)
}

#[test]
fn what_is_not_written_is_usual_and_mistakes_are_told() {
    let (cow, errors) = read("Mob(health: 10, eyes: 1.2, walk: 2, run: 4)");
    let cow = cow.unwrap();
    assert!(errors.is_empty());
    assert_eq!(
        (cow.movement, cow.breathes),
        (Movement::Land, Breathes::Air)
    );
    assert_eq!(cow.breath_ticks(), 300);
    for wrong in [
        "Mob(health: 0, eyes: 1.2, walk: 2, run: 4)",
        "Mob(health: 10, eyes: 1.5, walk: 2, run: 4)",
        "Mob(health: 10, eyes: 1.2, walk: 2, run: NaN)",
        "Mob(movement: Air, health: 10, eyes: 1.2, walk: 2, run: 4)",
        "Mob(health: 10, eyes: 1.2, walk: 2, run: 4, fly: 3)",
        "Mob(health: 10, eyes: 1.2, walk: 2, run: 4, xp: (3, 1))",
        "Mob(health: 10, eyes: 1.2, walk: 2, run: 4, acceleration: 0)",
        "Mob(health: 10, eyes: 1.2, walk: 2, run: 4, path: (water: 0.5))",
        "Mob(health: 10, eyes: 1.2, walk: 2, run: 4, path: (doors: Some(NaN)))",
    ] {
        let (def, errors) = read(wrong);
        assert!(def.is_none() && errors.len() == 1, "{wrong}");
    }
}

#[test]
fn a_jump_goes_as_high_as_written() {
    let settings = MovementSettings::default();
    for height in [0.5, 1.25, 3.0] {
        let text = format!("Mob(health: 10, eyes: 1.2, walk: 2, run: 4, jump: {height})");
        let gait = read(&text).0.unwrap().gait();
        let mut body = Body::at(DVec3::ZERO);
        body.on_ground = true;
        let mut highest: f64 = 0.0;
        for _ in 0..40 {
            let input = MoveInput {
                jump: body.velocity.y == 0.0,
                ..MoveInput::default()
            };
            step_with(&mut body, &input, &settings, &gait, &|_, y, _| y < 0);
            highest = highest.max(body.position.y);
        }
        assert!((highest - height).abs() < 0.05, "{height}: {highest}");
    }
}

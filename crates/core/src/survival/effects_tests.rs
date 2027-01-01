use super::*;
use crate::survival::{Periodic, PeriodicDamage};

fn id(name: &str) -> Identifier {
    name.parse().unwrap()
}

fn grant(effect: &str, seconds: f32, strength: f32) -> EffectGrant {
    EffectGrant {
        effect: id(effect),
        seconds,
        strength,
    }
}

fn defs() -> EffectDefs {
    let share = |speed| StatusEffectDef {
        speed: Some(speed),
        ..StatusEffectDef::default()
    };
    [
        (
            "t:poison",
            StatusEffectDef {
                damage: Some(PeriodicDamage {
                    kind: id("t:venom"),
                    amount: 1.0,
                    every: 20,
                    leaves: 1.0,
                }),
                ..StatusEffectDef::default()
            },
        ),
        (
            "t:care",
            StatusEffectDef {
                heal: Some(Periodic {
                    amount: 1.0,
                    every: 10,
                }),
                ..StatusEffectDef::default()
            },
        ),
        ("t:slow", share(0.6)),
        ("t:mud", share(0.8)),
        ("t:haste", share(1.5)),
        (
            "t:shield",
            StatusEffectDef {
                shield: Some(5.0),
                ..StatusEffectDef::default()
            },
        ),
        (
            "t:curse",
            StatusEffectDef {
                curse: Some(vec![
                    Remedy::Night,
                    Remedy::Warmth {
                        seconds: 2.0,
                        degrees: 6.0,
                    },
                ]),
                ..StatusEffectDef::default()
            },
        ),
    ]
    .map(|(name, def)| (id(name), def))
    .into()
}

/// The harm of each second, until nothing is left.
fn harm(effects: &mut StatusEffects) -> Vec<f32> {
    let defs = defs();
    let mut seconds = Vec::new();
    while !effects.0.is_empty() {
        let pulses = (0..20).flat_map(|_| effects.tick(&defs, false));
        let harm = pulses.map(|pulse| match pulse {
            EffectPulse::Damage { amount, .. } => amount,
            EffectPulse::Heal(_) => 0.0,
        });
        seconds.push(harm.sum());
    }
    seconds
}

#[test]
fn a_strong_short_one_and_a_weak_long_one_never_add_up() {
    for strong_first in [true, false] {
        let mut given = [grant("t:poison", 2.0, 3.0), grant("t:poison", 5.0, 1.0)];
        if !strong_first {
            given.reverse();
        }
        let mut effects = StatusEffects::default();
        assert!(given.iter().all(|grant| effects.give(grant)));
        assert_eq!(effects.in_force().count(), 1);
        assert_eq!(
            harm(&mut effects),
            [3.0, 3.0, 1.0, 1.0, 1.0],
            "the strong one, then what is left of the weak one"
        );
    }
}

#[test]
fn what_is_both_weaker_and_shorter_changes_nothing() {
    let mut effects = StatusEffects::default();
    assert!(effects.give(&grant("t:poison", 4.0, 2.0)));
    for (seconds, strength) in [(4.0, 2.0), (3.0, 2.0), (4.0, 1.0), (1.0, 0.5)] {
        assert!(!effects.give(&grant("t:poison", seconds, strength)));
    }
    assert!(effects.give(&grant("t:poison", 5.0, 2.0)), "longer");
    assert!(effects.give(&grant("t:poison", 6.0, 3.0)), "both");
    assert_eq!(effects.0.len(), 1, "{effects:?}");
}

#[test]
fn a_flood_of_them_keeps_a_few_and_the_strongest() {
    let mut effects = StatusEffects::default();
    for turn in 0..50_u8 {
        let turn = f32::from(turn);
        effects.give(&grant("t:poison", 1.0 + turn, 100.0 - turn));
    }
    assert!(effects.0.len() <= MOST);
    assert_eq!(effects.in_force().next().unwrap().strength, 100.0);
}

#[test]
fn given_again_in_time_it_goes_on_hurting() {
    let defs = defs();
    let mut effects = StatusEffects::default();
    let mut pulses = 0;
    for tick in 0..100 {
        if tick % 15 == 0 {
            effects.give(&grant("t:poison", 2.0, 1.0));
        }
        pulses += effects.tick(&defs, false).len();
    }
    assert_eq!(pulses, 5, "one a second, however often it is given");
}

#[test]
fn of_two_effects_that_slow_only_the_worst_counts() {
    let defs = defs();
    let mut effects = StatusEffects::default();
    effects.give(&grant("t:mud", 5.0, 1.0));
    effects.give(&grant("t:slow", 5.0, 1.0));
    assert_eq!(effects.speed(&defs), 0.6);
    effects.give(&grant("t:haste", 5.0, 1.0));
    assert!((effects.speed(&defs) - 0.9).abs() < 1e-6);
    effects.cure(&[id("t:slow")]);
    assert!((effects.speed(&defs) - 1.2).abs() < 1e-6);
}

#[test]
fn a_shield_takes_its_points_then_breaks() {
    let defs = defs();
    let mut effects = StatusEffects::default();
    effects.give(&grant("t:shield", 60.0, 1.0));
    assert_eq!(effects.absorb(&defs, 3.0), 0.0);
    assert_eq!(effects.absorb(&defs, 3.0), 1.0, "two points were left");
    assert!(effects.0.is_empty());
    assert_eq!(effects.absorb(&defs, 3.0), 3.0);
}

#[test]
fn a_curse_lasts_until_its_remedy_is_done_in_one_go() {
    let defs = defs();
    let cursed = || {
        let mut effects = StatusEffects::default();
        effects.give(&grant("t:curse", 0.0, 1.0));
        effects
    };
    let fire = Comfort {
        warmth: 8.0,
        ..Comfort::default()
    };
    let mut effects = cursed();
    for _ in 0..10_000 {
        effects.tick(&defs, true);
    }
    assert!(effects.has(&id("t:curse")), "time does nothing");
    let warm = |effects: &mut StatusEffects, ticks: u32| {
        (0..ticks).any(|_| !effects.lift(&defs, fire).is_empty())
    };
    assert!(!warm(&mut effects, 39));
    effects.lift(&defs, Comfort::default());
    assert!(!warm(&mut effects, 39), "it started over");
    assert!(warm(&mut effects, 1));
    assert!(effects.0.is_empty());
    let rested = Comfort {
        rested: true,
        ..Comfort::default()
    };
    assert_eq!(cursed().lift(&defs, rested), [id("t:curse")]);
}

#[test]
fn effects_of_an_earlier_save_are_read() {
    let old = r#"[(effect:"t:care",strength:1.0,ticks_left:30)]"#;
    let mut effects: StatusEffects = ron::from_str(old).unwrap();
    let pulses = (0..40).flat_map(|_| effects.tick(&defs(), false));
    assert_eq!(pulses.count(), 3);
}

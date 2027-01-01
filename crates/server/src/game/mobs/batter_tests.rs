//! Doors broken down: by whom, where the world lets them, and how it is told.

use crate::ecs::Entity;
use crate::game::mind_tests::awaken;
use crate::game::mob_tests::{body, field, fill, spawn};
use crate::game::tests::{World, wait};
use crate::game::*;
use strata_core::content::Face;
use strata_core::mind::Noise;
use strata_core::spawning::MonsterDoors;
use strata_protocol::EntityAction;

const DOOR: BlockPos = BlockPos::new(8, 64, 4);
/// Ticks a door holds, as the pack says.
const HOLDS: u32 = 240;

/// The player in a room of stone behind a shut door, one of `species` before it.
fn besieged(species: &str, doors: MonsterDoors, danger: u16) -> (World, Entity) {
    let mut w = field();
    fill(&mut w, [0, 64, 0], [8, 67, 8], "strata:stone");
    fill(&mut w, [1, 64, 1], [7, 66, 7], "strata:air");
    fill(&mut w, [8, 64, 4], [8, 64, 4], "strata:oak_door__west");
    fill(
        &mut w,
        [8, 65, 4],
        [8, 65, 4],
        "strata:oak_door__west_upper",
    );
    let mut w = awaken(w, [3.5, 64.0, 4.5]);
    w.game.set_monster_doors(doors);
    w.game.set_wild_danger(danger);
    let mob = spawn(&mut w, species, [12.5, 64.0, 4.5]);
    (w, mob)
}

fn is_shut(w: &World) -> bool {
    let form = |pos| {
        w.loader
            .block(pos)
            .and_then(|block| w.game.rules.form(block))
    };
    form(DOOR).is_some_and(|form| !form.is_open())
}

/// The player walks about, and is heard; when the door gives way, if it does.
fn hold(w: &mut World, ticks: u32) -> (Option<u32>, Vec<ServerMessage>) {
    let mut told = Vec::new();
    for tick in 0..ticks {
        if tick % 20 == 0 {
            let (at, player) = (DVec3::new(3.5, 64.0, 4.5), w.game.player);
            w.game.make_noise(Noise::Run, at, player);
        }
        wait(w, 1);
        told.extend(w.game.take_messages());
        if !is_shut(w) {
            return (Some(tick), told);
        }
    }
    (None, told)
}

#[test]
fn only_a_hard_world_or_one_told_so_loses_its_doors() {
    for (doors, danger, falls) in [
        (MonsterDoors::Hard, 100, false),
        (MonsterDoors::Hard, 200, true),
        (MonsterDoors::Never, 200, false),
        (MonsterDoors::Always, 100, true),
    ] {
        let (mut w, _) = besieged("strata:zombie", doors, danger);
        let (when, _) = hold(&mut w, 700);
        assert_eq!(when.is_some(), falls, "{doors:?} at {danger}");
    }
    let (mut w, _) = besieged("strata:zombie", MonsterDoors::Always, 200);
    w.game.set_creatures_change_blocks(false);
    assert_eq!(hold(&mut w, 700).0, None);
    let (mut w, _) = besieged("strata:skeleton", MonsterDoors::Always, 200);
    w.game.daylight = 0.0;
    assert_eq!(hold(&mut w, 700).0, None, "not every species");
}

#[test]
fn it_cracks_and_thumps_long_before_and_leaves_one_door() {
    let (mut w, zombie) = besieged("strata:zombie", MonsterDoors::Always, 100);
    let (when, told) = hold(&mut w, 700);
    assert!(when.unwrap() >= HOLDS, "{when:?}");
    let thumps = told.iter().filter(|message| {
        matches!(
            message,
            ServerMessage::EntityActed {
                action: EntityAction::Batter,
                ..
            }
        )
    });
    assert!(thumps.count() >= 10);
    let cracks: Vec<Option<u8>> = (told.iter())
        .filter_map(|message| match message {
            ServerMessage::Cracking { pos, progress, .. } if *pos == DOOR => Some(*progress),
            _ => None,
        })
        .collect();
    assert!(cracks.len() > 20 && cracks.is_sorted_by_key(|c| c.unwrap_or(255)));
    assert_eq!(cracks.last(), Some(&None), "nothing is left on the screen");
    let door = w.content.items.key(&"strata:oak_door".parse().unwrap());
    let left = (w.game.ecs.drops.iter()).filter(|(_, drop)| Some(drop.stack.item) == door);
    assert_eq!(left.count(), 1);
    assert_eq!(w.loader.block(DOOR.neighbour(Face::Up)), Some(BlockId::AIR));
    wait(&mut w, 80);
    assert!(body(&w, zombie).position.x < 8.0, "it comes in");
}

#[test]
fn two_are_no_faster_than_one() {
    let (mut w, _) = besieged("strata:zombie", MonsterDoors::Always, 100);
    spawn(&mut w, "strata:zombie", [12.5, 64.0, 5.5]);
    let (when, _) = hold(&mut w, 700);
    assert!(when.unwrap() >= HOLDS);
}

#[test]
fn left_alone_the_door_is_whole_again() {
    let (mut w, zombie) = besieged("strata:zombie", MonsterDoors::Always, 100);
    assert_eq!(hold(&mut w, 200).0, None);
    w.game.remove_mob(zombie);
    let (_, told) = hold(&mut w, 100);
    let mended =
        |message: &ServerMessage| matches!(message, ServerMessage::Cracking { progress: None, .. });
    assert!(told.iter().any(mended));
    spawn(&mut w, "strata:zombie", [12.5, 64.0, 4.5]);
    let (when, _) = hold(&mut w, 700);
    assert!(when.unwrap() >= HOLDS, "{when:?}");
}

#[test]
fn who_keeps_still_and_silent_behind_it_is_left_in_peace() {
    let (mut w, _) = besieged("strata:zombie", MonsterDoors::Always, 200);
    assert_eq!(hold(&mut w, 40).0, None);
    wait(&mut w, 900);
    assert!(is_shut(&w));
}

#[test]
fn nothing_passes_through_a_way_blocked_by_more_than_a_door() {
    let (mut w, zombie) = besieged("strata:zombie", MonsterDoors::Always, 200);
    fill(&mut w, [7, 64, 4], [7, 65, 4], "strata:stone");
    assert_eq!(hold(&mut w, 400).0, None);
    let at = body(&w, zombie).position;
    assert!(
        !(0.0..9.0).contains(&at.x) || !(0.0..9.0).contains(&at.z),
        "{at}"
    );
}

#[test]
fn stopped_by_an_option_halfway_it_does_not_open_the_door() {
    let halts: [fn(&mut Game); 3] = [
        |game| game.set_creatures_change_blocks(false),
        |game| game.set_monster_doors(MonsterDoors::Never),
        |game| game.set_wild_danger(100),
    ];
    for (index, halt) in halts.into_iter().enumerate() {
        let (mut w, _) = besieged("strata:zombie", MonsterDoors::Hard, 200);
        let (when, told) = hold(&mut w, 200);
        let cracks = |m: &ServerMessage| matches!(m, ServerMessage::Cracking { .. });
        assert!(
            when.is_none() && told.iter().any(cracks),
            "it is at the door"
        );
        halt(&mut w.game);
        assert_eq!(hold(&mut w, 400).0, None, "option {index}");
    }
}

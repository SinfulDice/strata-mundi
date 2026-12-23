//! Doors, trapdoors, gates, ladders as the server opens, breaks and saves them: one door
//! is always one item, whichever half goes and however.

use super::family_tests::{lay, name_at};
use super::tests::{World, block, hold, mine_side, wait, world};
use super::*;
use strata_core::content::{DoorState, Face};
use strata_core::raycast::RayHit;
use strata_core::updates::FireSettings;

const GROUND: BlockPos = BlockPos { x: 11, y: 63, z: 8 };
const LOWER: BlockPos = BlockPos { x: 11, y: 64, z: 8 };
const UPPER: BlockPos = BlockPos { x: 11, y: 65, z: 8 };

fn with_door() -> World {
    let mut w = world();
    let changes = lay(&mut w, RayHit::middle(GROUND, Face::Up), "strata:oak_door");
    assert_eq!(changes.len(), 2);
    w
}

fn click(w: &mut World, pos: BlockPos) -> Vec<BlockChange> {
    wait(w, 3);
    w.game.use_block(&mut w.loader, pos, [8; 3])
}

fn door(w: &World, pos: BlockPos) -> Option<DoorState> {
    w.game.rules.form(w.loader.block(pos)?)?.door()
}

/// Doors lying around, whatever broke them.
fn doors_dropped(w: &World) -> u32 {
    let door = w
        .game
        .rules
        .block_item(block(&w.content, "strata:oak_door"));
    (w.game.ecs.drops.iter())
        .filter(|(_, drop)| Some(drop.stack.item) == door)
        .map(|(_, drop)| u32::from(drop.stack.count))
        .sum()
}

fn gone(w: &World) -> bool {
    [LOWER, UPPER].map(|pos| w.loader.block(pos)) == [Some(BlockId::AIR); 2]
}

#[test]
fn a_click_on_either_half_opens_both() {
    let mut w = with_door();
    for (half, open) in [(LOWER, true), (UPPER, false)] {
        assert_eq!(click(&mut w, half).len(), 2);
        assert_eq!(door(&w, LOWER).map(|d| d.open), Some(open));
        assert_eq!(
            door(&w, UPPER).map(|d| (d.open, d.upper)),
            Some((open, true))
        );
    }
    assert!(
        !w.game
            .rules
            .shape(w.loader.block(LOWER).unwrap())
            .is_empty()
    );
}

#[test]
fn double_doors_open_together() {
    let mut w = with_door();
    let beside = GROUND.neighbour(Face::East);
    lay(&mut w, RayHit::middle(beside, Face::Up), "strata:oak_door");
    let second = LOWER.neighbour(Face::East);
    assert!(
        door(&w, LOWER)
            .unwrap()
            .pairs_with(door(&w, second).unwrap())
    );
    assert_eq!(click(&mut w, second).len(), 4);
    assert!(door(&w, LOWER).unwrap().open && door(&w, second).unwrap().open);
}

#[test]
fn a_door_needs_room_above_and_closes_on_nobody() {
    let mut w = world();
    let stone = block(&w.content, "strata:stone");
    assert!(w.loader.set_block(UPPER, stone));
    let laid = lay(&mut w, RayHit::middle(GROUND, Face::Up), "strata:oak_door");
    assert!(laid.is_empty());
    assert_eq!(w.loader.block(LOWER), Some(BlockId::AIR));

    let mut w = with_door();
    click(&mut w, LOWER);
    let side = door(&w, LOWER).unwrap().side.offset();
    let body = w.game.ecs.bodies.get_mut(w.game.player).unwrap();
    body.position = DVec3::new(
        11.5 + 0.4 * f64::from(side.0),
        64.0,
        8.5 + 0.4 * f64::from(side.2),
    );
    assert!(click(&mut w, LOWER).is_empty(), "someone stands in the way");
}

#[test]
fn either_half_mined_gives_one_door() {
    for half in [LOWER, UPPER] {
        let mut w = with_door();
        w.game.set_mode(GameMode::Survival);
        hold(&mut w, None);
        wait(&mut w, 3);
        assert!(!mine_side(&mut w, half, Face::West).is_empty());
        assert!(gone(&w), "both halves");
        assert_eq!(doors_dropped(&w), 1);
    }
}

#[test]
fn a_door_losing_its_floor_gives_one_door() {
    let mut w = with_door();
    w.game
        .set_block(&mut w.loader, GROUND, BlockId::AIR, &mut Vec::new());
    wait(&mut w, 2);
    assert!(gone(&w));
    assert_eq!(doors_dropped(&w), 1);
}

#[test]
fn a_hammer_taking_both_halves_and_the_floor_gives_one_door() {
    let mut w = with_door();
    w.game.set_mode(GameMode::Survival);
    let hammer = w
        .content
        .items
        .key(&"strata:diamond_hammer".parse().unwrap());
    hold(&mut w, hammer);
    let tool = w.game.held_tool().unwrap();
    let mut heap = Vec::new();
    let cells = vec![GROUND, UPPER, LOWER];
    (w.game).break_area(&mut w.loader, (cells, &tool), &mut heap, &mut Vec::new());
    wait(&mut w, 2);
    let door = w
        .game
        .rules
        .block_item(block(&w.content, "strata:oak_door"));
    let in_heap: u32 = (heap.iter())
        .filter(|(item, _)| Some(*item) == door)
        .map(|&(_, count)| u32::from(count))
        .sum();
    assert!(gone(&w));
    assert_eq!(in_heap + doors_dropped(&w), 1);
}

#[test]
fn a_burnt_half_takes_the_other_and_gives_nothing() {
    let mut w = with_door();
    w.game.updates.set_fire_settings(FireSettings::default());
    let fire = block(&w.content, "strata:fire");
    w.game
        .set_block(&mut w.loader, UPPER, fire, &mut Vec::new());
    assert_ne!(door(&w, LOWER).map(|d| d.upper), Some(false));
    assert_eq!(doors_dropped(&w), 0);
}

#[test]
fn a_falling_block_stops_on_a_door() {
    let mut w = with_door();
    let sand = block(&w.content, "strata:sand");
    let high = BlockPos::new(11, 69, 8);
    w.game.set_block(&mut w.loader, high, sand, &mut Vec::new());
    wait(&mut w, 40);
    assert!(door(&w, LOWER).is_some() && door(&w, UPPER).is_some());
    assert_eq!(name_at(&w, UPPER.neighbour(Face::Up)), "strata:sand");
}

#[test]
fn a_gate_swings_away_and_nothing_is_placed_in_it() {
    let mut w = world();
    lay(
        &mut w,
        RayHit::middle(GROUND, Face::Up),
        "strata:oak_fence_gate",
    );
    w.game.set_look([std::f32::consts::PI, 0.0]);
    assert_eq!(click(&mut w, LOWER).len(), 1);
    let gate = w.game.rules.form(w.loader.block(LOWER).unwrap()).unwrap();
    assert_eq!(
        gate.gate().map(|g| (g.open, g.side)),
        Some((true, Face::South))
    );
    let into = lay(&mut w, RayHit::middle(GROUND, Face::Up), "strata:stone");
    assert!(into.is_empty(), "an open gate is no free cell");
}

#[test]
fn a_ladder_is_climbed_and_drops_with_its_wall() {
    let mut w = world();
    let stone = block(&w.content, "strata:stone");
    w.game
        .set_block(&mut w.loader, LOWER, stone, &mut Vec::new());
    let front = LOWER.neighbour(Face::West);
    lay(
        &mut w,
        RayHit::middle(LOWER, Face::West),
        "strata:oak_ladder",
    );
    let ladder = w.loader.block(front).unwrap();
    assert!(w.game.rules.climb(ladder).is_some());
    w.game
        .set_block(&mut w.loader, LOWER, BlockId::AIR, &mut Vec::new());
    assert_eq!(w.loader.block(front), Some(BlockId::AIR));
    assert_eq!(w.game.ecs.drops.iter().count(), 1);
}

#[test]
fn out_of_reach_nothing_opens() {
    let mut w = with_door();
    let body = w.game.ecs.bodies.get_mut(w.game.player).unwrap();
    body.position.x = 1.5;
    assert!(click(&mut w, LOWER).is_empty());
}

#[test]
fn adventurers_open_doors_and_spectators_do_not() {
    let mut w = with_door();
    w.game.set_mode(GameMode::Adventure);
    assert_eq!(click(&mut w, LOWER).len(), 2);
    let action = strata_protocol::WorldAction::UseBlock {
        pos: LOWER,
        at: [8; 3],
    };
    w.game.set_mode(GameMode::Spectator);
    assert!(!w.game.mode_allows(action));
}

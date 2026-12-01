#![allow(clippy::unwrap_used)]

use super::tests::{World, block, mine, place, wait, world, world_with};
use super::*;
use strata_core::content::Face;
use strata_core::id::Identifier;
use strata_core::survival::engine;
use strata_protocol::{ActionId, WorldAction};

fn in_mode(mut w: World, mode: GameMode) -> World {
    assert!(w.game.set_mode(mode));
    w.game.take_messages();
    w
}

fn health(w: &World) -> f32 {
    w.game.ecs.healths.get(w.game.player).unwrap().current
}

const BESIDE: BlockPos = BlockPos::new(10, 63, 8);

#[test]
fn creative_and_spectator_take_no_damage() {
    for mode in [GameMode::Creative, GameMode::Spectator] {
        let mut w = in_mode(world(), mode);
        assert_eq!(w.game.hurt(w.game.player, &engine("fall"), 50.0), 0.0);
        assert_eq!(health(&w), 20.0, "{mode:?}");
    }
    let mut w = in_mode(world(), GameMode::Adventure);
    assert!(w.game.hurt(w.game.player, &engine("fall"), 5.0) > 0.0);
}

#[test]
fn a_spectator_flies_through_blocks_and_touches_nothing() {
    let mut w = in_mode(world(), GameMode::Spectator);
    let movement = w.game.movement().unwrap();
    assert!(movement.can_fly && movement.no_clip);
    assert!(w.game.player_body().unwrap().flying);
    let stone = block(&w.content, "strata:stone");
    let broken = w.game.request_action(
        &mut w.loader,
        ActionId(1),
        WorldAction::Break { pos: BESIDE },
    );
    assert!(broken.is_empty());
    wait(&mut w, 3);
    assert!(place(&mut w, BESIDE, Face::Up, stone).is_empty());
    let action = WorldAction::Place {
        against: BESIDE,
        face: Face::Up,
        block: stone,
    };
    wait(&mut w, 3);
    assert!(
        w.game
            .request_action(&mut w.loader, ActionId(2), action)
            .is_empty()
    );
    assert_eq!(w.loader.block(BESIDE), Some(stone));
    assert_eq!(
        w.loader.block(BESIDE.neighbour(Face::Up)),
        Some(BlockId::AIR)
    );
}

#[test]
fn adventure_breaks_and_places_only_what_the_packs_mark() {
    let mut w = in_mode(world(), GameMode::Adventure);
    let stone = block(&w.content, "strata:stone");
    let torch = block(&w.content, "strata:torch");
    assert!(mine(&mut w, BESIDE).is_empty(), "stone is not marked");
    assert_eq!(w.loader.block(BESIDE), Some(stone));
    assert!(place(&mut w, BESIDE, Face::Up, stone).is_empty());
    wait(&mut w, 3);
    assert!(
        !place(&mut w, BESIDE, Face::Up, torch).is_empty(),
        "torches are in strata:adventure_placeable"
    );

    let marked = |content: &mut strata_core::content::Content| {
        let stone = content.items.key(&"strata:stone".parse().unwrap()).unwrap();
        let tag: Identifier = "strata:adventure_breakable".parse().unwrap();
        content.tags.insert(tag, vec![stone]);
    };
    let mut w = in_mode(world_with(marked), GameMode::Adventure);
    assert!(!mine(&mut w, BESIDE).is_empty(), "a map marked stone");
}

#[test]
fn adventure_neither_pours_nor_lights() {
    let w = in_mode(world(), GameMode::Adventure);
    let bucket = |name: &str| w.content.items.key(&name.parse().unwrap()).unwrap();
    let water = bucket("strata:water_bucket");
    let flint = bucket("strata:flint_and_steel");
    for item in [water, flint] {
        let action = WorldAction::Use {
            item,
            against: BESIDE,
            face: Face::Up,
        };
        assert!(!w.game.mode_allows(action));
    }
    assert!(w.game.mode_allows(WorldAction::UseBlock { pos: BESIDE }));
}

#[test]
fn creative_knows_everything_and_survival_discovers() {
    let mut w = in_mode(world(), GameMode::Survival);
    w.game
        .set_discovery(strata_core::discovery::Discovery::default());
    assert!(w.game.discovery().stats);
    w.game.set_mode(GameMode::Creative);
    assert!(!w.game.discovery().stats);
    let sent = w.game.take_messages();
    assert!(sent.contains(&ServerMessage::Mode(GameMode::Creative)));
    assert!(sent.contains(&ServerMessage::Discovery(
        strata_core::discovery::Discovery::ALL_KNOWN
    )));
}

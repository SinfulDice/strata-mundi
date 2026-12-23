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
        at: [8, 16, 8],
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
        place(&mut w, BESIDE, Face::Up, torch).is_empty(),
        "nothing is marked"
    );

    let marked = |content: &mut strata_core::content::Content| {
        mark(content, "strata:adventure_breakable", "strata:stone");
        mark(content, "strata:adventure_placeable", "strata:torch");
    };
    let mut w = in_mode(world_with(marked), GameMode::Adventure);
    assert!(
        !place(&mut w, BESIDE, Face::Up, torch).is_empty(),
        "a map marked torches"
    );
    wait(&mut w, 3);
    assert!(!mine(&mut w, BESIDE).is_empty(), "a map marked stone");
}

fn mark(content: &mut strata_core::content::Content, tag: &str, item: &str) {
    let item = content.items.key(&item.parse().unwrap()).unwrap();
    let tag: Identifier = tag.parse().unwrap();
    content.tags.insert(tag, vec![item]);
}

fn hold_named(w: &mut World, name: &str) -> strata_core::content::ItemId {
    let item = w.content.items.key(&name.parse().unwrap()).unwrap();
    super::tests::hold(w, Some(item));
    item
}

#[test]
fn adventure_neither_tills_nor_upgrades_unmarked_blocks() {
    let mut w = in_mode(world(), GameMode::Adventure);
    let grass = block(&w.content, "strata:grass_block");
    assert!(w.loader.set_block(BESIDE, grass));
    let hoe = hold_named(&mut w, "strata:wooden_hoe");
    assert!(
        w.game
            .use_item(&mut w.loader, hoe, BESIDE, Face::Up)
            .is_empty()
    );
    assert_eq!(w.loader.block(BESIDE), Some(grass));

    let furnace = block(&w.content, "strata:furnace");
    assert!(w.loader.set_block(BESIDE, furnace));
    hold_named(&mut w, "strata:iron_furnace_kit");
    wait(&mut w, 3);
    assert!(w.game.use_block(&mut w.loader, BESIDE, [8; 3]).is_empty());
    assert_eq!(w.loader.block(BESIDE), Some(furnace));

    let mut w = in_mode(world(), GameMode::Survival);
    assert!(w.loader.set_block(BESIDE, grass));
    let hoe = hold_named(&mut w, "strata:wooden_hoe");
    assert!(
        !w.game
            .use_item(&mut w.loader, hoe, BESIDE, Face::Up)
            .is_empty(),
        "survival tills"
    );
}

#[test]
fn becoming_a_spectator_lets_go_of_everything() {
    let mut w = in_mode(world(), GameMode::Survival);
    w.game
        .queue_input(1, strata_core::physics::MoveInput::default());
    w.game.set_mode(GameMode::Spectator);
    let control = w.game.ecs.controls.get(w.game.player).unwrap();
    assert!(control.pending.is_empty() && control.using.is_none());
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
    assert!(w.game.mode_allows(WorldAction::UseBlock {
        pos: BESIDE,
        at: [8; 3]
    }));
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

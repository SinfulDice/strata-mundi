use super::*;
use crate::input::{Bindings, InputState};
use crate::interaction::BlockInfo;
use crate::mesh_scheduler::MeshScheduler;
use crate::mesher::{BlockTable, MeshOptions};
use crate::settings::{ControlSettings, Lighting};
use crate::streaming::WorldView;
use crate::world::ClientWorld;
use std::path::Path;
use std::sync::Arc;
use strata_core::chunk::{BiomeId, BiomeMap, Column};
use strata_core::content::BlockId;
use strata_core::coords::ColumnPos;
use strata_core::light::LightTable;
use strata_core::pack::PackSet;
use strata_protocol::local_pair;

const EYES: DVec3 = DVec3::new(0.5, 61.62, 0.5);

/// Standing on a stone floor, a block of stone two blocks ahead (north).
pub(in crate::gameplay) fn game() -> Gameplay {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = Arc::new(Content::load(&packs, &PackSet::default()).0);
    let mut world = ClientWorld::default();
    for (x, z) in (-1..=1).flat_map(|x| (-1..=1).map(move |z| (x, z))) {
        let column = Column::empty(ColumnPos { x, z });
        world.insert(column, BiomeMap::uniform(BiomeId(0)));
    }
    let stone = content.blocks.key(&"strata:stone".parse().unwrap());
    let stone: BlockId = stone.unwrap();
    for (x, z) in (-8..8).flat_map(|x| (-8..8).map(move |z| (x, z))) {
        world.set_block(x, 59, z, stone);
    }
    world.set_block(0, 61, -3, stone);
    let table = Arc::new(BlockTable::from_content(&content));
    let meshing = MeshScheduler::new(table, 1, MeshOptions::default()).unwrap();
    let light = LightTable::from_content(&content);
    let view = WorldView::new(world, meshing, light, Lighting::Flat).unwrap();
    let camera = Camera::new(EYES, 0.0, 0.0, 70.0);
    let info = BlockInfo::new(content);
    Gameplay::new(view, camera, info, ControlSettings::default())
}

#[test]
fn aiming_goes_from_the_eyes_in_every_view() {
    let mut game = game();
    let input = InputState::new(Bindings::default());
    let (client, _server) = local_pair();
    for mode in ViewMode::ALL {
        game.seen.mode = mode;
        game.update(0.016, &input, &client);
        game.look_from(0.016);
        let target = game.interaction.target.expect("the block ahead");
        assert_eq!(target.block, BlockPos::new(0, 61, -3), "{mode:?}");
        assert_eq!(game.camera.position, EYES);
        let away = game.seen.camera.position.distance(EYES);
        assert_eq!(away > 1.0, mode != ViewMode::First, "{mode:?}: {away}");
        assert_eq!(game.aims_ahead(), mode != ViewMode::Front);
    }
}

#[test]
fn spectators_and_sleepers_look_through_their_eyes() {
    let mut game = game();
    game.seen.mode = ViewMode::Behind;
    game.sleeping = true;
    game.look_from(0.016);
    assert_eq!(game.seen.camera.position, EYES);
    game.sleeping = false;
    game.set_mode(GameMode::Spectator);
    game.look_from(0.016);
    assert_eq!(game.seen.camera.position, EYES);
}

#[test]
fn the_arm_strikes_for_what_is_done_at_once() {
    let mut seen = Seen::new(Camera::new(EYES, 0.0, 0.0, 70.0));
    let pos = BlockPos::new(0, 0, 0);
    let mut strikes = |clicked, done| {
        seen.follow_hand(clicked, done);
        std::mem::take(&mut seen.swing)
    };
    assert!(strikes(true, None), "a blow in the air");
    assert!(strikes(false, Some(WorldAction::Break { pos })));
    assert!(!strikes(false, None));
    assert!(!strikes(false, Some(WorldAction::StopUse)));
    let face = strata_core::content::Face::Up;
    assert!(!strikes(true, Some(WorldAction::StartBreak { pos, face })));
}

fn orbit() -> strata_core::cinematic::Cinematic {
    ron::from_str(
        "(keyframes: [(time: 0.0, pos: (4.0, 2.0, 0.0), yaw: 90.0, pitch: -30.0),
                      (time: 1.0, pos: (0.0, 9.0, 4.0), yaw: 200.0, pitch: -50.0)])",
    )
    .unwrap()
}

#[test]
fn a_cinematic_does_not_turn_the_player_nor_end_away_from_their_eyes() {
    let mut game = game();
    let input = InputState::new(Bindings::default());
    let (client, _server) = local_pair();
    let mut body = strata_core::physics::Body::at(EYES - DVec3::Y * EYE_HEIGHT);
    body.on_ground = true;
    let movement = strata_core::physics::MovementSettings::default();
    game.player = Some(crate::player::LocalPlayer::new(body, movement));
    game.camera.yaw = 0.3;
    game.play(orbit());
    let content = Arc::clone(&game.info.content);
    game.update(0.5, &input, &client);
    assert_ne!(game.camera.yaw, 0.3, "the shot has the camera");
    let frame = game.player_frame(&content, 0.016).unwrap();
    assert_eq!(frame.look, [0.3, 0.0]);
    assert_eq!(game.eyes().position, EYES);
    game.update(0.6, &input, &client);
    assert!(game.cinematic.is_none());
    assert!(
        game.camera.position.distance(EYES) < 0.3,
        "{}",
        game.camera.position
    );
}

#[test]
fn a_tent_stops_the_camera() {
    let mut game = game();
    let content = Arc::clone(&game.info.content);
    let tent = content.blocks.key(&"strata:tent".parse().unwrap()).unwrap();
    game.view.world.set_block(0, 61, 2, tent);
    game.seen.mode = ViewMode::Behind;
    game.look_from(0.016);
    let z = game.seen.camera.position.z;
    assert!((1.0..2.0).contains(&z), "{z}");
}

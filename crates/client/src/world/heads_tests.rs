use super::*;
use crate::camera::Camera;
use crate::settings::{GraphicsSettings, Preset};
use std::path::Path;
use strata_core::content::BlockId;
use strata_core::pack::PackSet;

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

/// A wall of `count` heads, ten to a row, seen from the north.
fn wall(content: &Content, count: i32) -> (ClientWorld, Camera) {
    let mut world = ClientWorld::default();
    let heads: Vec<BlockId> = content.heads.iter().map(|head| head.block).collect();
    for index in 0..count {
        let head = heads[index as usize % heads.len()];
        world.set_block(index % 10, 60 + index / 10, 5, head);
    }
    let eyes = DVec3::new(5.0, 62.0, -8.0);
    (world, Camera::new(eyes, 180.0, 0.0, 70.0))
}

fn frame(
    world: &mut ClientWorld,
    (content, camera): (&Content, &Camera),
    count: u32,
) -> CreatureFrame {
    let graphics = GraphicsSettings::for_preset(Preset::Ds);
    let view = CreatureView::new(content, camera, (800, 480), &graphics);
    let mut frame = CreatureFrame::default();
    world.show_creatures(&view, &mut frame);
    world.show_heads(&view, count, &mut frame);
    frame
}

#[test]
fn a_wall_of_heads_is_one_draw_call_per_species() {
    let content = content();
    let (mut world, camera) = wall(&content, 60);
    let shown = frame(&mut world, (&content, &camera), 64);
    assert_eq!(shown.instances.len(), 60);
    assert_eq!(shown.batches.len(), content.heads.len());
}

#[test]
fn only_the_nearest_heads_are_drawn_up_to_the_setting() {
    let content = content();
    let (mut world, camera) = wall(&content, 60);
    let shown = frame(&mut world, (&content, &camera), 12);
    assert_eq!(shown.instances.len(), 12);
    let far = |instance: &crate::creatures::CreatureInstance| {
        glam::Vec3::from(instance.position).length()
    };
    assert!(shown.instances.iter().all(|head| far(head) < 15.0));
    assert!(
        frame(&mut world, (&content, &camera), 0)
            .instances
            .is_empty()
    );
}

#[test]
fn a_head_shows_as_soon_as_it_is_laid_and_no_more_once_it_is_gone() {
    let content = content();
    let (mut world, camera) = wall(&content, 1);
    assert_eq!(
        frame(&mut world, (&content, &camera), 64).instances.len(),
        1
    );
    world.set_block(0, 60, 5, BlockId::AIR);
    assert!(
        frame(&mut world, (&content, &camera), 64)
            .instances
            .is_empty()
    );
    world.set_block(3, 60, 5, content.heads.iter().next().unwrap().block);
    assert_eq!(
        frame(&mut world, (&content, &camera), 64).instances.len(),
        1
    );
}

#[test]
fn a_head_never_goes_through_the_floor_nor_the_wall_it_hangs_on() {
    let content = content();
    let pos = BlockPos::new(0, 0, 0);
    for head in content.heads.iter() {
        let rig = content.rigs.get(head.rig.unwrap()).unwrap();
        let (at, _) = stand(head, rig, pos, HeadState::Floor(3));
        assert!(
            at.y as f32 + rig.reach(false).bottom >= -1e-4,
            "{}",
            head.name
        );
        let (at, _) = stand(head, rig, pos, HeadState::Wall(Face::South));
        assert!(
            at.z as f32 + head.size.z / 2.0 <= 1.0 + 1e-4,
            "{}",
            head.name
        );
    }
}

#[test]
fn only_a_head_laid_or_taken_makes_a_column_looked_through_again() {
    let content = content();
    let (mut world, camera) = wall(&content, 4);
    assert_eq!(
        frame(&mut world, (&content, &camera), 64).instances.len(),
        4
    );
    let known = world.heads.columns.len();
    let stone = content
        .blocks
        .key(&"strata:stone".parse().unwrap())
        .unwrap();
    world.set_block(9, 60, 9, stone);
    assert_eq!(world.heads.columns.len(), known);
    world.set_block(0, 60, 5, stone);
    assert_eq!(world.heads.columns.len(), known - 1);
    assert_eq!(
        frame(&mut world, (&content, &camera), 64).instances.len(),
        3
    );
}

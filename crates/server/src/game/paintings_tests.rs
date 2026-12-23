//! Paintings as the server hangs them: whatever takes one down, exactly one comes back.

use super::family_tests::lay;
use super::tests::{World, block, hold, mine_side, wait, world};
use super::*;
use strata_core::chunk::Column;
use strata_core::content::{Face, PaintingPart};
use strata_core::coords::ColumnPos;
use strata_core::raycast::RayHit;

/// A wall of stone two blocks north of the player, who faces it.
const LEFT: BlockPos = BlockPos { x: 6, y: 64, z: 6 };

fn with_wall(width: i32, height: i32) -> World {
    let mut w = world();
    let stone = block(&w.content, "strata:stone");
    for (x, y) in (0..width).flat_map(|x| (0..height).map(move |y| (x, y))) {
        let pos = BlockPos {
            x: LEFT.x + x,
            y: LEFT.y + y,
            z: LEFT.z - 1,
        };
        assert!(w.loader.set_block(pos, stone));
    }
    let wall = LEFT.neighbour(Face::North);
    lay(&mut w, RayHit::middle(wall, Face::South), "strata:painting");
    assert_eq!(part(&w, LEFT).map(|part| part.size), Some((1, 1)));
    w
}

fn part(w: &World, pos: BlockPos) -> Option<PaintingPart> {
    w.game.rules.form(w.loader.block(pos)?)?.painting()
}

fn click(w: &mut World, pos: BlockPos) -> usize {
    wait(w, 3);
    w.game.use_block(&mut w.loader, pos, [8; 3]).len()
}

/// Clicks until the painting covers `size` cells.
fn grow(w: &mut World, size: (u8, u8)) {
    for _ in 0..w.game.rules.paintings.len() {
        if part(w, LEFT).unwrap().size == size {
            return;
        }
        click(w, LEFT);
    }
    panic!("no picture of {size:?}");
}

fn dropped(w: &World) -> u32 {
    let painting = w
        .game
        .rules
        .block_item(block(&w.content, "strata:painting"));
    (w.game.ecs.drops.iter())
        .filter(|(_, drop)| Some(drop.stack.item) == painting)
        .map(|(_, drop)| u32::from(drop.stack.count))
        .sum()
}

fn cells_left(w: &World) -> usize {
    (0..6)
        .flat_map(|x| (0..5).map(move |y| (x, y)))
        .filter(|&(x, y)| {
            let pos = BlockPos {
                x: LEFT.x + x - 1,
                y: LEFT.y + y,
                z: LEFT.z,
            };
            part(w, pos).is_some()
        })
        .count()
}

#[test]
fn using_a_painting_shows_every_picture_that_fits() {
    let mut w = with_wall(4, 2);
    let mut seen = std::collections::BTreeSet::new();
    let count = w.game.rules.paintings.len();
    assert!(count >= 8);
    for _ in 0..count {
        let shown = w.game.rules.form(w.loader.block(LEFT).unwrap()).unwrap();
        let size = shown.painting().unwrap().size;
        assert_eq!(cells_left(&w), usize::from(size.0 * size.1));
        seen.insert(shown.first);
        assert!(click(&mut w, LEFT) > 0);
    }
    assert_eq!(seen.len(), count, "back to the first after all of them");
    assert_eq!(dropped(&w), 0);
}

#[test]
fn a_picture_too_large_for_its_wall_is_skipped() {
    let mut w = with_wall(2, 1);
    for _ in 0..12 {
        click(&mut w, LEFT);
        assert!(matches!(part(&w, LEFT).unwrap().size, (1, 1) | (2, 1)));
    }
}

#[test]
fn any_cell_mined_gives_one_painting() {
    for cell in [(0, 0), (2, 1), (3, 0)] {
        let mut w = with_wall(4, 2);
        grow(&mut w, (4, 2));
        w.game.set_mode(GameMode::Survival);
        hold(&mut w, None);
        wait(&mut w, 3);
        let pos = BlockPos {
            x: LEFT.x + cell.0,
            y: LEFT.y + cell.1,
            z: LEFT.z,
        };
        assert!(!mine_side(&mut w, pos, Face::South).is_empty());
        assert_eq!((cells_left(&w), dropped(&w)), (0, 1), "{cell:?}");
    }
}

#[test]
fn a_wall_gone_gives_one_painting_back() {
    for taken in [vec![(1, 0)], vec![(0, 0), (1, 0), (2, 1)]] {
        let mut w = with_wall(4, 2);
        grow(&mut w, (3, 2));
        let blocks: Vec<_> = (taken.iter())
            .map(|&(x, y)| {
                let pos = BlockPos {
                    x: LEFT.x + x,
                    y: LEFT.y + y,
                    z: LEFT.z - 1,
                };
                (pos, BlockId::AIR)
            })
            .collect();
        w.game.set_blocks(&mut w.loader, &blocks, &mut Vec::new());
        assert_eq!((cells_left(&w), dropped(&w)), (0, 1), "{taken:?}");
    }
}

/// Nothing hangs in the open, and a visitor in adventure mode leaves pictures alone.
#[test]
fn a_painting_needs_a_wall_and_a_right_to_change() {
    let mut w = world();
    let ground = BlockPos {
        y: LEFT.y - 1,
        ..LEFT
    };
    let laid = lay(&mut w, RayHit::middle(ground, Face::Up), "strata:painting");
    assert!(laid.is_empty());

    let mut w = with_wall(4, 2);
    w.game.set_mode(GameMode::Adventure);
    assert_eq!(click(&mut w, LEFT), 0);
    assert_eq!(part(&w, LEFT).map(|part| part.size), Some((1, 1)));
}

fn at(x: i32, y: i32) -> BlockPos {
    BlockPos {
        x: LEFT.x + x,
        y: LEFT.y + y,
        z: LEFT.z,
    }
}

/// Every column of the picture is hit in the same tick, by one block then by a pile.
#[test]
fn a_painting_under_falling_blocks_gives_one_back() {
    for rows in 1..=2 {
        let mut w = with_wall(4, 2);
        grow(&mut w, (4, 2));
        let gravel = block(&w.content, "strata:gravel");
        let blocks: Vec<_> = (0..4)
            .flat_map(|x| (0..rows).map(move |y| (at(x, 4 + y), gravel)))
            .collect();
        w.game.set_blocks(&mut w.loader, &blocks, &mut Vec::new());
        wait(&mut w, 5);
        assert_eq!(w.loader.block(at(3, rows - 1)), Some(gravel));
        assert_eq!((cells_left(&w), dropped(&w)), (0, 1), "{rows} rows");
    }
}

/// The other blocks of several cells: one item, or the thing still whole.
#[test]
fn nothing_of_several_cells_is_doubled_by_falling_blocks() {
    let floor = BlockPos::new(11, 63, 8);
    for name in [
        "strata:oak_door",
        "strata:red_bed",
        "strata:folding_ladder",
        "strata:tent",
    ] {
        let mut w = world();
        lay(&mut w, RayHit::middle(floor, Face::Up), name);
        let thing = block(&w.content, name);
        let item = w.game.rules.block_item(thing);
        let gravel = block(&w.content, "strata:gravel");
        let blocks: Vec<_> = (10..=12)
            .flat_map(|x| (7..=9).flat_map(move |z| (0..4).map(move |y| (x, y, z))))
            .map(|(x, y, z)| (BlockPos::new(x, 72 + y, z), gravel))
            .collect();
        w.game.set_blocks(&mut w.loader, &blocks, &mut Vec::new());
        w.game.tick(&mut w.loader);
        let lying: u32 = (w.game.ecs.drops.iter())
            .filter(|(_, drop)| Some(drop.stack.item) == item)
            .map(|(_, drop)| u32::from(drop.stack.count))
            .sum();
        let left = (w.loader.column(floor.column()).unwrap())
            .find(|b| b != BlockId::AIR && w.game.rules.block_item(b) == item);
        let expected = if left.is_empty() { 1 } else { 0 };
        assert_eq!(lying, expected, "{name}, standing: {left:?}");
    }
}

/// Four cells wide over the edge of a column: the half not loaded when the other went.
#[test]
fn a_painting_cut_while_its_column_was_away_goes_on_arrival() {
    let edge = BlockPos::new(14, 64, 6);
    let mut w = world();
    let (stone, form) = (
        block(&w.content, "strata:stone"),
        *(w.game.rules.paintings.iter())
            .find(|form| form.painting().is_some_and(|part| part.size == (4, 2)))
            .unwrap(),
    );
    let part = PaintingPart {
        cell: (0, 0),
        wall: Face::North,
        ..form.painting().unwrap()
    };
    let cells: Vec<_> = (part.cells(edge))
        .map(|(at, cell)| (at, form.with(cell.code())))
        .collect();
    let mut east = Column::empty(ColumnPos { x: 1, z: 0 });
    for &(at, block) in cells.iter().filter(|(at, _)| at.x >= 16) {
        let (x, z) = ((at.x - 16) as u32, at.z as u32);
        east.set(x, at.y, z, block);
        east.set(x, at.y, z - 1, stone);
    }
    w.loader.insert(east);
    w.game.tick(&mut w.loader);
    assert_eq!(dropped(&w), 0);
    assert!(
        cells
            .iter()
            .all(|&(at, _)| w.loader.block(at) == Some(BlockId::AIR))
    );

    // The other way round: the half in view is whole, the one arriving is not.
    let mut w = world();
    for &(at, block) in cells.iter().filter(|(at, _)| at.x < 16) {
        w.loader.set_block(at, block);
        w.loader.set_block(at.neighbour(Face::North), stone);
    }
    w.game.tick(&mut w.loader);
    assert!(part_at(&w, edge), "nothing known of the other half yet");
    w.loader.insert(Column::empty(ColumnPos { x: 1, z: 0 }));
    w.game.tick(&mut w.loader);
    assert!(!part_at(&w, edge));
    assert_eq!(dropped(&w), 0);
}

fn part_at(w: &World, pos: BlockPos) -> bool {
    part(w, pos).is_some()
}

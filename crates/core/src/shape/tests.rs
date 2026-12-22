use super::*;

/// Stairs rising toward the north.
const STAIRS: Shape = Shape::Octants(0b0011_1111);

fn area(shape: Shape, face: Face) -> u32 {
    (shape.faces().iter())
        .filter(|f| f.face == face)
        .map(|f| u32::from(f.rect[2] - f.rect[0]) * u32::from(f.rect[3] - f.rect[1]))
        .sum()
}

#[test]
fn a_full_block_has_six_faces_and_twelve_edges() {
    assert_eq!(Shape::Full.faces().len(), 6);
    assert_eq!(Shape::Full.edges().len(), 12);
    assert_eq!(Shape::Full.covered(), 0x3f);
    assert!(Shape::Empty.faces().is_empty());
}

#[test]
fn half_blocks_cover_one_side() {
    assert!(Shape::LOWER_HALF.covers(Face::Down) && !Shape::LOWER_HALF.covers(Face::Up));
    assert!(Shape::UPPER_HALF.covers(Face::Up) && !Shape::UPPER_HALF.covers(Face::Down));
    assert!(Shape::LOWER_HALF.hides(Face::North, [0, 0, 16, 8]));
    assert!(!Shape::LOWER_HALF.hides(Face::North, [0, 0, 16, 9]));
    assert!(!Shape::LOWER_HALF.holds(Face::Up) && Shape::LOWER_HALF.holds(Face::Down));
}

#[test]
fn every_shape_shows_as_much_on_opposite_sides() {
    for mask in 0..=u8::MAX {
        let shape = Shape::Octants(mask);
        for face in [Face::Up, Face::North, Face::East] {
            assert_eq!(area(shape, face), area(shape, face.opposite()), "{mask:#b}");
        }
        let volume: u32 = (shape.boxes().iter())
            .map(|b| {
                (0..3)
                    .map(|i| u32::from(b.max[i] - b.min[i]))
                    .product::<u32>()
            })
            .sum();
        assert_eq!(volume, mask.count_ones() * 512, "{mask:#b}");
    }
}

#[test]
fn stairs_have_no_inner_face() {
    assert!(STAIRS.covers(Face::North) && STAIRS.covers(Face::Down));
    assert_eq!(area(STAIRS, Face::Up), 256, "the tread and the top");
    assert_eq!(area(STAIRS, Face::South), 256, "the two risers");
    assert_eq!(area(STAIRS, Face::East), 192);
    assert!(STAIRS.contains([0.5, 0.75, 0.25]) && !STAIRS.contains([0.5, 0.75, 0.75]));
}

#[test]
fn walls_stop_bodies_above_their_cell() {
    let wall = Shape::Wall(WallShape {
        links: 0b0011,
        post: false,
        raised: false,
    });
    assert!(wall.overflows());
    assert!(wall.barrier().all(|b| b.max[1] == 24));
    assert!(wall.boxes().iter().all(|b| b.max[1] == 14));
    assert_eq!(
        area(wall, Face::East),
        16 * 14,
        "the two arms draw one side"
    );
    assert!(wall.holds(Face::Up));
}

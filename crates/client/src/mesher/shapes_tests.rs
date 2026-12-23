use super::*;
use crate::settings::Vegetation;
use std::collections::{HashMap, HashSet};
use strata_core::content::{Block, BlockId, Face, RenderKind, TextureId, TextureLayout};
use strata_core::light::PackedLight;
use strata_core::shape::{Shape, WallShape};
use strata_core::texture::{Connection, Layout};

const STONE: u16 = 1;
const BOTTOM: u16 = 2;
const TOP: u16 = 3;
const STAIRS: u16 = 4;
const WALL: u16 = 5;

const OPTIONS: MeshOptions = MeshOptions {
    ambient_occlusion: true,
    smooth_lighting: true,
    vegetation: Vegetation::Full,
    texture_variants: true,
    biome_blend: 0,
};

fn table() -> BlockTable {
    let block = |(layer, shape): (u16, Shape)| Block {
        render: RenderKind::Opaque,
        solid: true,
        faces: [TextureId(layer); 6],
        shape,
        ..Block::air()
    };
    let shapes = [
        Shape::Full,
        Shape::LOWER_HALF,
        Shape::UPPER_HALF,
        Shape::Octants(0b0011_1111),
        Shape::Wall(WallShape {
            links: 0b1100,
            post: false,
            raised: false,
        }),
    ];
    let blocks: Vec<Block> = [Block::air()]
        .into_iter()
        .chain((1..).zip(shapes).map(block))
        .collect();
    BlockTable::new(blocks.iter())
}

fn mesh(placed: &[([i32; 3], u16)]) -> SectionMesh {
    let blocks = Neighborhood::build(|x, y, z| {
        let found = placed.iter().find(|(p, _)| *p == [x, y, z]);
        found.map_or(BlockId::AIR, |(_, id)| BlockId(*id))
    });
    mesh_section(&blocks, &table(), OPTIONS)
}

fn quads(mesh: &SectionMesh) -> Vec<[PackedVertex; 4]> {
    (mesh.opaque.vertices.chunks(4))
        .map(|q| [q[0], q[1], q[2], q[3]])
        .collect()
}

fn face_of(quad: &[PackedVertex; 4]) -> Face {
    Face::ALL[((quad[0].geometry >> 15) & 7) as usize]
}

/// Surface facing each way, in square sixteenths.
fn areas(mesh: &SectionMesh) -> HashMap<Face, u32> {
    let mut areas = HashMap::new();
    for quad in quads(mesh) {
        let p = quad.map(|v| v.sixteenths());
        let spans = [0, 1, 2].map(|i| {
            let along = p.map(|c| c[i]);
            along.iter().max().unwrap_or(&0) - along.iter().min().unwrap_or(&0)
        });
        let area = spans.iter().filter(|&&s| s > 0).product::<u32>();
        *areas.entry(face_of(&quad)).or_default() += area;
    }
    areas
}

#[test]
fn a_slab_shows_six_faces_half_as_high() {
    let areas = areas(&mesh(&[([5, 5, 5], BOTTOM)]));
    assert_eq!(areas[&Face::Up], 256);
    assert_eq!(areas[&Face::Down], 256);
    assert_eq!(areas[&Face::North], 128);
}

#[test]
fn stairs_show_as_much_as_a_cube_from_each_side() {
    let areas = areas(&mesh(&[([5, 5, 5], STAIRS)]));
    assert!(Face::ALL.iter().all(|face| match face {
        Face::East | Face::West => areas[face] == 192,
        _ => areas[face] == 256,
    }));
}

#[test]
fn only_what_is_covered_is_hidden() {
    let on_stone = areas(&mesh(&[([5, 5, 5], STONE), ([5, 6, 5], BOTTOM)]));
    assert_eq!(on_stone[&Face::Up], 256, "the slab hides the stone's top");
    assert_eq!(on_stone[&Face::Down], 256);
    let gap = areas(&mesh(&[([5, 5, 5], STONE), ([5, 6, 5], TOP)]));
    assert_eq!(gap[&Face::Up], 512, "an upper slab leaves it seen");
    let beside = areas(&mesh(&[([5, 5, 5], STONE), ([6, 5, 5], BOTTOM)]));
    assert_eq!(beside[&Face::East], 256 + 128, "a slab hides no whole side");
    assert_eq!(beside[&Face::West], 256, "the stone hides the slab's side");
    let row = areas(&mesh(&[([5, 5, 5], BOTTOM), ([6, 5, 5], BOTTOM)]));
    assert_eq!((row[&Face::East], row[&Face::West]), (128, 128));
    let stagger = areas(&mesh(&[([5, 5, 5], BOTTOM), ([6, 5, 5], TOP)]));
    assert_eq!((stagger[&Face::East], stagger[&Face::West]), (256, 256));
}

#[test]
fn whole_sides_of_slabs_merge() {
    let row = mesh(&[([5, 5, 5], BOTTOM), ([6, 5, 5], BOTTOM)]);
    let bottoms = quads(&row)
        .iter()
        .filter(|q| face_of(q) == Face::Down)
        .count();
    assert_eq!(bottoms, 1);
}

#[test]
fn every_quad_faces_outward_in_line_with_whole_blocks() {
    let all = mesh(&[
        ([2, 2, 2], BOTTOM),
        ([5, 5, 5], STAIRS),
        ([15, 15, 15], TOP),
        ([9, 9, 9], WALL),
    ]);
    for quad in quads(&all) {
        let p = quad.map(|v| v.sixteenths().map(|c| c as i32));
        let e1 = [0, 1, 2].map(|i| p[1][i] - p[0][i]);
        let e2 = [0, 1, 2].map(|i| p[3][i] - p[0][i]);
        let cross = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let (x, y, z) = face_of(&quad).offset();
        assert!(cross[0] * x + cross[1] * y + cross[2] * z > 0);
        if quad[0].geometry >> 30 == 1 && face_of(&quad) == Face::South {
            for vertex in quad {
                let [x, y, _] = vertex.sixteenths();
                let (u, v) = ((vertex.geometry >> 20) & 31, (vertex.geometry >> 25) & 31);
                assert_eq!(u % 16, x % 16);
                assert_eq!(v % 16, (16 - y % 16) % 16);
            }
        }
    }
}

#[test]
fn inner_faces_take_the_light_of_their_own_cell() {
    let slab = [5, 5, 5];
    let blocks = Neighborhood::build(|x, y, z| match [x, y, z] {
        p if p == slab => BlockId(BOTTOM),
        [6, 5, 5] => BlockId(STONE),
        _ => BlockId::AIR,
    })
    .with_light(|x, y, z| match [x, y, z] {
        p if p == slab => PackedLight::new(9, 4),
        _ => PackedLight::new(15, 0),
    });
    let sharp = MeshOptions {
        smooth_lighting: false,
        ..OPTIONS
    };
    let mesh = mesh_section(&blocks, &table(), sharp);
    let top =
        (quads(&mesh).into_iter()).find(|q| face_of(q) == Face::Up && q[0].sixteenths()[1] == 88);
    let top = top.map(|q| q.map(|v| (v.sixteenths()[0], v.light(), v.ao())));
    let top = top.unwrap_or_default();
    assert!(top.iter().all(|v| v.1 == PackedLight::new(9, 4)));
    let shade = |x| top.iter().find(|v| v.0 == x).map(|v| v.2);
    assert_eq!(shade(80), Some(3));
    assert_eq!(shade(96), Some(2), "darker against the stone");
}

/// A slab of glass joins its neighbours on its sides like whole glass does.
#[test]
fn connected_textures_join_on_partial_blocks() {
    let connected = TextureLayout {
        layout: Layout::Connected(Connection::Edges),
        extra: 0,
        images: 16,
    };
    let mut layouts = vec![TextureLayout::still(); 6];
    layouts[usize::from(BOTTOM)] = connected;
    let table = table().with_variants(TextureVariants::from_layouts(layouts));
    let blocks = Neighborhood::build(|x, y, z| {
        let slab = y == 5 && z == 5 && (5..=6).contains(&x);
        BlockId(if slab { BOTTOM } else { 0 })
    });
    let textures = |texture_variants| {
        let options = MeshOptions {
            texture_variants,
            ..OPTIONS
        };
        let mesh = mesh_section(&blocks, &table, options);
        (quads(&mesh).iter())
            .filter(|quad| face_of(quad) == Face::Up)
            .map(|quad| quad[0].texture & 0xffff)
            .collect::<HashSet<_>>()
    };
    assert_eq!(textures(false), HashSet::from([u32::from(BOTTOM)]));
    let joined = textures(true);
    assert_eq!(
        joined.len(),
        2,
        "one joins east, the other west: {joined:?}"
    );
    assert!(!joined.contains(&u32::from(BOTTOM)));
}

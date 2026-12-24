//! What the client does each image for a hundred creatures in view: gliding, culling,
//! poses and the frame for the card (which only copies it).

use criterion::{Criterion, criterion_group, criterion_main};
use glam::DVec3;
use std::hint::black_box;
use std::path::Path;
use strata_client::camera::Camera;
use strata_client::creatures::{AnimationQuality, CreatureFrame, CreatureView, Worn};
use strata_client::entities::ClientEntities;
use strata_core::content::{Content, RigId};
use strata_core::light::PackedLight;
use strata_core::pack::PackSet;
use strata_core::physics::TICK;
use strata_protocol::{EntityState, NetEntity};

const CREATURES: u64 = 100;
const FRAME: f64 = 1.0 / 60.0;
const FRAMES_PER_TICK: u64 = 3;

/// Cows and zombies in rows from `near` to twice as far, all before the camera.
fn place(id: u64, near: f64, walked: f64) -> [f64; 3] {
    let (row, column) = (id / 10, id % 10);
    let far = near * (1.0 + row as f64 / 10.0);
    [(column as f64 - 4.5) * far / 12.0, 0.0, -far + walked]
}

/// Plates from head to foot, a belt and a cloak.
fn outfit(content: &Content, over: RigId) -> Vec<Worn> {
    let names = [
        "strata:iron_plate_leggings",
        "strata:iron_plate_boots",
        "strata:iron_plate_chestplate",
        "strata:iron_plate_helmet",
        "strata:dash_belt",
        "strata:wool_cloak",
    ];
    let pieces = names.iter().filter_map(|name| {
        let id = content.items.key(&name.parse().ok()?)?;
        Some((content.items.get(id)?.equip?, id.into()))
    });
    let pieces: Vec<_> = pieces.collect();
    let worn: Vec<Worn> = (content.worn_looks.over(&pieces, over))
        .map(Worn::from)
        .collect();
    assert_eq!(worn.len(), 7, "clothes of the bench");
    worn
}

#[allow(clippy::expect_used)]
fn frame(criterion: &mut Criterion) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let mut content = Content::load(&packs, &PackSet::default()).0;
    let kinds: Vec<_> = ["strata:cow", "strata:zombie"]
        .iter()
        .filter_map(|name| content.entities.key(&name.parse().ok()?))
        .collect();
    assert_eq!(kinds.len(), 2, "species of the bench");
    let camera = Camera::new(DVec3::Y * 1.6, 0.0, 0.0, 70.0);
    let (full, reduced) = (AnimationQuality::Full, AnimationQuality::Reduced);
    let player = ("strata:player".parse().ok()).and_then(|id| content.rigs.key(&id));
    let player = player.expect("the model of the player");
    let outfit = outfit(&content, player);
    for (name, near, quality, clothes) in [
        ("near", 6.0, full, None),
        ("far", 40.0, full, None),
        ("far_reduced", 24.0, reduced, None),
        ("behind", -6.0, full, None),
        // A hundred players, bare then in full armour with a cloak: the cost of the layers.
        ("near_players", 6.0, full, Some(&[][..])),
        ("near_dressed", 6.0, full, Some(&outfit[..])),
    ] {
        for (_, _, kind) in content.entities.iter_mut() {
            if let (Some(_), Some(_)) = (kind.rig, clothes) {
                kind.rig = Some(player);
            }
        }
        let content = &content;
        let mut entities = ClientEntities::default();
        for id in 0..CREATURES {
            let state = EntityState {
                id: NetEntity(id),
                kind: kinds[(id % 2) as usize],
                position: place(id, near, 0.0),
                yaw: 0.0,
                item: None,
            };
            entities.spawn_from(state, content);
            if let Some(clothes) = clothes {
                entities.dress(NetEntity(id), clothes.to_vec(), 0.0, content);
            }
        }
        let view = CreatureView {
            content,
            camera: &camera,
            aspect: 16.0 / 9.0,
            distance: 200.0,
            quality,
            equipment: true,
        };
        let mut frame = CreatureFrame::default();
        let mut images = 0_u64;
        criterion.bench_function(&format!("creatures_100_{name}"), |bencher| {
            bencher.iter(|| {
                if images.is_multiple_of(FRAMES_PER_TICK) {
                    let tick = images / FRAMES_PER_TICK;
                    // Back and forth, so they stay in view.
                    let walked = (tick as f64 * TICK).sin();
                    for id in 0..CREATURES {
                        entities.moved(NetEntity(id), place(id, near, walked), 0.0);
                    }
                }
                images += 1;
                entities.advance(FRAME);
                entities.show_creatures(&view, |_| PackedLight::OPEN_SKY, &mut frame);
                black_box(frame.instances.len())
            });
        });
        let models = 1 + clothes.map_or(0, <[Worn]>::len);
        let expected = if near > 0.0 {
            CREATURES as usize * models
        } else {
            0
        };
        assert_eq!(frame.instances.len(), expected, "{name}");
    }
}

criterion_group!(benches, frame);
criterion_main!(benches);

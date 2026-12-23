//! What the client does each image for a hundred creatures in view: gliding, culling,
//! poses and the frame for the card (which only copies it).

use criterion::{Criterion, criterion_group, criterion_main};
use glam::DVec3;
use std::hint::black_box;
use std::path::Path;
use strata_client::camera::Camera;
use strata_client::creatures::{AnimationQuality, CreatureFrame, CreatureView};
use strata_client::entities::ClientEntities;
use strata_core::content::Content;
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

fn frame(criterion: &mut Criterion) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = Content::load(&packs, &PackSet::default()).0;
    let kinds: Vec<_> = ["strata:cow", "strata:zombie"]
        .iter()
        .filter_map(|name| content.entities.key(&name.parse().ok()?))
        .collect();
    assert_eq!(kinds.len(), 2, "species of the bench");
    let camera = Camera::new(DVec3::Y * 1.6, 0.0, 0.0, 70.0);
    let (full, reduced) = (AnimationQuality::Full, AnimationQuality::Reduced);
    for (name, near, quality) in [
        ("near", 6.0, full),
        ("far", 40.0, full),
        ("far_reduced", 24.0, reduced),
        ("behind", -6.0, full),
    ] {
        let mut entities = ClientEntities::default();
        for id in 0..CREATURES {
            let state = EntityState {
                id: NetEntity(id),
                kind: kinds[(id % 2) as usize],
                position: place(id, near, 0.0),
                yaw: 0.0,
                item: None,
            };
            entities.spawn_from(state, &content);
        }
        let view = CreatureView {
            content: &content,
            camera: &camera,
            aspect: 16.0 / 9.0,
            distance: 200.0,
            quality,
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
        let expected = if near > 0.0 { CREATURES as usize } else { 0 };
        assert_eq!(frame.instances.len(), expected, "{name}");
    }
}

criterion_group!(benches, frame);
criterion_main!(benches);

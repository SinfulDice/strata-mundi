//! What the client does each image for the heads laid in the world.

use criterion::{Criterion, criterion_group, criterion_main};
use glam::DVec3;
use std::hint::black_box;
use std::path::Path;
use strata_client::camera::Camera;
use strata_client::creatures::{AnimationQuality, CreatureFrame, CreatureView};
use strata_client::world::ClientWorld;
use strata_core::content::Content;
use strata_core::pack::PackSet;

/// A wall of 640 heads, and the 64 nearest drawn.
fn heads(criterion: &mut Criterion) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = Content::load(&packs, &PackSet::default()).0;
    let heads: Vec<_> = content.heads.iter().map(|head| head.block).collect();
    let mut world = ClientWorld::default();
    for index in 0..640_usize {
        let (x, y) = (index as i32 % 32 - 16, 60 + index as i32 / 32);
        world.set_block(x, y, -20, heads[index % heads.len()]);
    }
    let camera = Camera::new(DVec3::new(0.0, 70.0, 0.0), 0.0, 0.0, 70.0);
    let view = CreatureView {
        content: &content,
        camera: &camera,
        aspect: 16.0 / 9.0,
        distance: 200.0,
        quality: AnimationQuality::Full,
        equipment: true,
    };
    let mut frame = CreatureFrame::default();
    criterion.bench_function("heads_wall_640", |bencher| {
        bencher.iter(|| {
            frame.clear();
            world.show_heads(&view, 64, &mut frame);
            black_box(frame.instances.len())
        });
    });
    assert_eq!(frame.instances.len(), 64);
}

criterion_group!(benches, heads);
criterion_main!(benches);

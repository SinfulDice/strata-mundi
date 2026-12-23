use criterion::{Criterion, criterion_group, criterion_main};
use glam::Affine3A;
use std::hint::black_box;
use std::path::Path;
use strata_core::content::{Content, RigId};
use strata_core::pack::PackSet;
use strata_core::rig::{AnimationInput, AnimationState};

const CREATURES: u32 = 100;
const FRAME: f32 = 1.0 / 60.0;

/// One frame of 100 creatures, half cows and half zombies, walking and looking around.
fn frame(criterion: &mut Criterion) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let content = Content::load(&packs, &PackSet::default()).0;
    let kinds: Vec<_> = ["strata:cow", "strata:zombie"]
        .iter()
        .filter_map(|name| content.rigs.key(&name.parse().ok()?))
        .collect();
    assert_eq!(kinds.len(), 2, "models of the bench");
    let mut herd: Vec<(RigId, AnimationState)> = (0..CREATURES)
        .map(|i| (kinds[(i % 2) as usize], AnimationState::new(i)))
        .collect();
    let input = AnimationInput {
        speed: 3.0,
        look_yaw: 0.4,
        look_pitch: 0.1,
        ..Default::default()
    };
    for (name, detail) in [("near", 1.0), ("far", 0.0)] {
        let mut matrices: Vec<Affine3A> = Vec::new();
        criterion.bench_function(&format!("rig_poses_100_{name}"), |bencher| {
            bencher.iter(|| {
                matrices.clear();
                for (kind, state) in &mut herd {
                    if let Some(rig) = content.rigs.get(*kind) {
                        state.advance(&rig.motion, black_box(&input), FRAME);
                        rig.pose(state, detail, &mut matrices);
                    }
                }
                black_box(matrices.len())
            });
        });
    }
}

criterion_group!(benches, frame);
criterion_main!(benches);

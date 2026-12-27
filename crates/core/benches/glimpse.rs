//! The light on someone in an open field, by day and by night, beside a torch and in a
//! cave: what a creature pays to see them.

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use std::path::Path;
use strata_core::content::{BlockId, Content};
use strata_core::coords::BlockPos;
use strata_core::light::{LightTable, glimpse};
use strata_core::pack::PackSet;

#[allow(clippy::expect_used)]
fn glimpses(criterion: &mut Criterion) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let (content, _) = Content::load(&packs, &PackSet::default());
    let table = LightTable::new(content.blocks.iter().map(|(_, _, block)| block));
    let key = |name: &str| {
        let id = name.parse().expect("a name");
        content.blocks.key(&id).expect("a block of the game")
    };
    let (stone, torch) = (key("strata:stone"), key("strata:torch"));
    let eyes = BlockPos::new(8, 65, 8);
    let lamp = BlockPos::new(12, 64, 8);
    for (name, daylight, lit, roof) in [
        ("day", 1.0, false, None),
        ("night", 0.0, false, None),
        ("night_torch", 0.0, true, None),
        ("cave", 1.0, false, Some(70)),
    ] {
        let block = |pos: BlockPos| {
            let rock = pos.y < 64 || roof.is_some_and(|roof| pos.y >= roof);
            Some(match (rock, lit && pos == lamp) {
                (true, _) => stone,
                (_, true) => torch,
                _ => BlockId::AIR,
            })
        };
        criterion.bench_function(&format!("glimpse_{name}"), |bencher| {
            bencher.iter(|| black_box(glimpse(eyes, &table, daylight, block)));
        });
    }
}

criterion_group!(benches, glimpses);
criterion_main!(benches);

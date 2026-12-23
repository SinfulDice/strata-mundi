//! The writing of a hundred signs in view: worked out again (what every frame cost before)
//! or found unchanged (what a frame costs now).

use criterion::{Criterion, criterion_group, criterion_main};
use glam::DVec3;
use std::hint::black_box;
use std::path::Path;
use strata_client::sign_ink::SignInk;
use strata_client::world::ClientWorld;
use strata_core::content::{BlockId, Content};
use strata_core::coords::BlockPos;
use strata_core::font::FontSource;
use strata_core::pack::PackSet;
use strata_core::sign_text::SignText;
use strata_protocol::BlockDisplay;

const SIGNS: i32 = 100;

fn street(content: &Content) -> ClientWorld {
    let mut world = ClientWorld::default();
    let sign = "strata:oak_sign__south".parse().ok();
    let sign = sign.and_then(|id| content.blocks.key(&id));
    for index in 0..SIGNS {
        let pos = BlockPos::new(index % 20, 60 + index / 20, 3);
        world.set_block(pos.x, pos.y, pos.z, sign.unwrap_or(BlockId::AIR));
        let line = |row: i32| format!("Auberge no {index}{row}");
        let text = SignText([line(0), line(1), line(2), line(3)]);
        world.show(pos, Some(BlockDisplay::Sign(text)));
    }
    world
}

fn signs(c: &mut Criterion) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let (content, _) = Content::load(&packs, &PackSet::default());
    let font = FontSource::load(&packs, "pixel", &mut Vec::new()).map(|source| source.font(1));
    let world = street(&content);
    let eyes = DVec3::new(10.0, 62.0, 12.0);
    let faces = || world.written_signs(&content, eyes, 32, 128);
    let mut ink = SignInk::new(&content, font);
    ink.refresh(&faces(), &[]);
    let megabytes = std::mem::size_of_val(ink.vertices()) as f64 / 1e6;
    println!("{} signs: {megabytes:.2} MB of vertices", faces().len());

    c.bench_function("100 signs, texts written again", |b| {
        // Another order is another picture to make.
        let mut orders = [faces(), faces()];
        orders[1].reverse();
        b.iter(|| {
            orders.swap(0, 1);
            ink.refresh(black_box(&orders[0]), &[])
        });
    });
    c.bench_function("100 signs, nothing changed", |b| {
        b.iter(|| ink.refresh(black_box(&faces()), &[]));
    });
}

criterion_group!(benches, signs);
criterion_main!(benches);

#![allow(clippy::unwrap_used)]

use super::*;
use strata_core::content::Content;
use strata_core::pack::PackSet;

fn content() -> Content {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

#[test]
fn halving_ignores_transparent_colours() {
    let mut image = RgbaImage::new(2, 2, Rgba([0, 0, 0, 0]));
    image.set(0, 0, Rgba([200, 100, 50, 255]));
    let small = half(&image);
    assert_eq!(small.get(0, 0), Rgba([200, 100, 50, 63]));
}

/// What `variant_layer` in block.wgsl does with the table.
fn variant_layer(table: &[u32], layer: u32, hash: u32) -> u32 {
    let entry = table[layer as usize * 2 + 1];
    let (start, images) = ((entry >> 8) as usize, entry & 0xff);
    if images < 2 {
        return layer;
    }
    let totals = &table[start..start + images as usize];
    let roll = hash % totals[totals.len() - 1].max(1);
    match totals.iter().position(|&total| roll < total).unwrap_or(0) {
        0 => layer,
        index => table[layer as usize * 2] + index as u32 - 1,
    }
}

#[test]
fn the_variant_table_picks_like_the_layout() {
    let content = content();
    let library = &content.textures;
    let table = variant_table(library, library.layer_count());
    let mut checked = 0;
    for (texture, _, _) in library.images.iter() {
        let layout = library.layout(texture);
        if !matches!(layout.layout, Layout::Random { .. }) {
            continue;
        }
        for hash in 0..500 {
            let expected = library.image_layer(texture, layout.random_index(hash)).0;
            let picked = variant_layer(&table, u32::from(texture.0), hash);
            assert_eq!(picked, u32::from(expected), "{texture:?} hash {hash}");
        }
        checked += 1;
    }
    assert!(checked >= 3, "stone, grass, dirt and sand have variants");
}

/// Whatever the packs, the console keeps its block textures small: 2 048 layers of
/// a 512-pixel pack fit in 16 MiB at the DS preset's 32-pixel cap.
#[test]
fn the_ds_texture_array_fits_its_memory_budget() {
    use crate::settings::{GraphicsSettings, Preset};
    const BUDGET: u64 = 16 * 1024 * 1024;
    let ds = TextureFiltering::for_settings(&GraphicsSettings::for_preset(Preset::Ds));
    assert_eq!((ds.fitted_size(512), ds.fitted_size(16)), (32, 16));
    assert!(ds.array_bytes(2048, 512) <= BUDGET);
    let content = content();
    let library = &content.textures;
    let base = ds.array_bytes(library.layer_count(), library.resolution);
    assert!(base <= BUDGET / 8, "{base} bytes");
    let ultra = TextureFiltering::for_settings(&GraphicsSettings::for_preset(Preset::Ultra));
    assert_eq!(ultra.fitted_size(512), 512, "no cap on a PC");
}

#[test]
fn anisotropy_switches_to_linear_filtering() {
    let off = sampler_for(TextureFiltering::default());
    assert_eq!(off.mag_filter, wgpu::FilterMode::Nearest);
    let on = sampler_for(TextureFiltering {
        mipmaps: true,
        anisotropy: 8,
        max_size: 0,
    });
    assert_eq!(
        (on.mag_filter, on.anisotropy_clamp),
        (wgpu::FilterMode::Linear, 8)
    );
}

/// A card with only the 256 layers every one has, and a pack with more: the tables never
/// lead to a picture that is not there.
#[test]
fn a_small_card_gets_no_wrong_picture() {
    let content = content();
    let library = &content.textures;
    let count = library.layer_count();
    assert!(count > 256, "{count} layers: this test has lost its point");
    let last_extra = |table: &[u32], uploaded: usize| {
        let entries = table.iter().filter(|entry| **entry != 0);
        entries
            .map(|entry| (entry & 0xffff) + ((entry >> 16) & 0xff) - 2)
            .all(|layer| (layer as usize) < uploaded)
    };
    for uploaded in [256, count - 1, count] {
        assert!(last_extra(&animation_table(library, uploaded), uploaded));
        let table = variant_table(library, uploaded);
        for layer in 0..count {
            let (first, entry) = (table[layer * 2], table[layer * 2 + 1]);
            let images = entry & 0xff;
            assert!(images < 2 || (first + images - 2) < uploaded as u32);
        }
    }
    let kept = |uploaded| {
        let table = animation_table(library, uploaded);
        table.iter().filter(|entry| **entry != 0).count()
    };
    assert!(kept(count) > 0 && kept(256) == 0, "still, not wrong");
}

/// The missing texture, shown by layers left out, is the first one: always uploaded.
#[test]
fn layers_left_out_show_the_missing_texture() {
    let content = content();
    let missing = content.textures.layer(&strata_core::content::missing_id());
    assert_eq!(missing, Some(TextureId(0)));
    for name in ["block", "crack", "model", "particle"] {
        let path = format!("src/render/shaders/{name}.wgsl");
        let source =
            std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
                .unwrap();
        let samples = source
            .lines()
            .filter(|line| line.contains("textureSample("));
        for line in samples {
            assert!(line.contains("uploaded("), "{name}: {line}");
        }
    }
}

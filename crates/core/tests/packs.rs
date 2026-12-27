#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use strata_core::content::{
    BlockId, Content, Face, HitBox, ItemKind, LootContext, RenderKind, TextureId,
};
use strata_core::id::Identifier;
use strata_core::lang::LANGUAGES;
use strata_core::pack::{PackError, PackSet};
use strata_core::rng::Rng;

fn fixtures(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn id(text: &str) -> Identifier {
    text.parse().unwrap()
}

fn load(dir: &Path) -> (Content, Vec<PackError>) {
    let mut errors = Vec::new();
    let packs = PackSet::discover(dir, &mut errors);
    let (content, more) = Content::load(&packs, &PackSet::default());
    errors.extend(more);
    (content, errors)
}

#[test]
fn higher_priority_pack_adds_modifies_and_removes() {
    let (content, errors) = load(&fixtures("demo"));
    assert!(errors.is_empty(), "{errors:#?}");
    let item = |name: &str| content.items.key(&id(name)).unwrap();
    let stones = content.tags.get(&id("base:stones")).unwrap();
    let mut merged = vec![item("base:a"), item("base:b"), item("demo:new")];
    merged.sort();
    assert_eq!(stones, merged.as_slice(), "a later pack adds to a tag");
    assert_eq!(
        content.tags.get(&id("base:swap")).unwrap(),
        &[item("demo:new")]
    );
    assert!(
        content.tags.get(&id("base:gone")).is_none(),
        "removed by remove.ron"
    );
    let blocks = &content.blocks;
    assert_eq!(blocks.key(&id("strata:air")), Some(BlockId::AIR));
    assert!(blocks.by_identifier(&id("demo:new")).is_some());
    assert_eq!(blocks.by_identifier(&id("base:a")).unwrap().hardness, 9.0);
    assert_eq!(blocks.by_identifier(&id("base:b")).unwrap().hardness, 2.0);
    assert!(blocks.by_identifier(&id("base:c")).is_none());
    let item = content.items.by_identifier(&id("base:b")).unwrap();
    assert!(matches!(item.kind, ItemKind::Block(_)));
}

#[test]
fn broken_pack_gives_clear_errors_without_crashing() {
    let (content, errors) = load(&fixtures("broken"));
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    let mentions = |needle: &str| messages.iter().any(|m| m.contains(needle));
    assert!(mentions("no_manifest: missing pack.ron"), "{messages:#?}");
    assert!(mentions("invalid namespace `Not Valid`"), "{messages:#?}");
    assert!(mentions("typo.ron:3:"), "{messages:#?}");
    assert!(mentions("hardnes"), "{messages:#?}");
    assert!(mentions("unknown texture `good:nothing`"), "{messages:#?}");
    assert!(
        mentions("Bad_Name.ron: invalid identifier"),
        "{messages:#?}"
    );
    assert!(mentions("reference loop"), "{messages:#?}");
    assert!(
        mentions("odd.ron: unknown item `good:nothing_here`"),
        "{messages:#?}"
    );
    assert!(
        mentions("odd.ron: unknown tag `good:no_tag`"),
        "{messages:#?}"
    );
    for file in [
        "looted.ron: unknown loot table",
        "looted_too.ron: unknown loot table",
    ] {
        assert!(mentions(file), "{messages:#?}");
    }
    assert!(
        mentions("`octaves` is 99, the maximum is 6"),
        "{messages:#?}"
    );
    let fine = content.blocks.by_identifier(&id("good:fine")).unwrap();
    assert_ne!(fine.faces[0], TextureId::MISSING);
    let missing = content
        .blocks
        .by_identifier(&id("good:no_texture"))
        .unwrap();
    assert_eq!(missing.faces[0], TextureId::MISSING);
    assert!(content.blocks.by_identifier(&id("good:typo")).is_none());
}

fn game_packs() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs")
}

#[test]
fn base_game_pack_loads_cleanly() {
    let (content, errors) = load(&game_packs());
    assert!(errors.is_empty(), "{errors:#?}");
    let leaves = content
        .blocks
        .by_identifier(&id("strata:oak_leaves"))
        .unwrap();
    assert_eq!(leaves.render, RenderKind::Cutout);
    assert!(content.textures.images.len() > 20);
}

#[test]
fn base_pack_blocks_have_tools_and_loot() {
    let (content, errors) = load(&game_packs());
    assert!(errors.is_empty(), "{errors:#?}");
    let block = |name: &str| content.blocks.key(&id(name)).unwrap();
    let stone = content.blocks.get(block("strata:stone")).unwrap();
    assert!(stone.tool.as_ref().is_some_and(|tool| tool.required));
    assert!(!stone.harvests(None));
    let mut rng = Rng::new(1);
    let dirt = content.items.key(&id("strata:dirt")).unwrap();
    let context = LootContext {
        itself: content.items.key(&id("strata:grass_block")),
        ..LootContext::default()
    };
    let grass = content.block_loot(block("strata:grass_block")).unwrap();
    assert_eq!(grass.roll(&context, &mut rng), vec![(dirt, 1)]);
    let leaves = content.block_loot(block("strata:oak_leaves")).unwrap();
    assert!(leaves.roll(&context, &mut rng).is_empty());
    assert!(content.block_loot(block("strata:dirt")).is_none());
    let stone_item = content.items.key(&id("strata:stone")).unwrap();
    let tooltip = content.item_tooltip(stone_item, "fr", true);
    assert!(
        tooltip.starts_with("Pierre\n") && tooltip.contains("pioche"),
        "{tooltip}"
    );
    let diamond = content.items.key(&id("strata:diamond_ore")).unwrap();
    assert!(content.item_tooltip(diamond, "en", true).contains('2'));
    let dirt_item = content.item_tooltip(dirt, "en", true);
    assert!(dirt_item.ends_with("Faster with: shovel"), "{dirt_item}");
    let kinds = content.tool_kinds();
    assert!(kinds.contains(&&id("strata:pickaxe")) && kinds.contains(&&id("strata:shears")));
}

#[test]
fn the_default_breaking_particle_comes_from_the_last_pack() {
    let (content, errors) = load(&fixtures("particles"));
    assert_eq!(errors.len(), 1, "two defaults in one pack: {errors:#?}");
    let particle = |name: &str| content.particles.key(&id(name));
    let breaking = |name: &str| {
        let block = content.blocks.by_identifier(&id(name)).unwrap();
        block.particles.breaking
    };
    assert_eq!(breaking("base:plain"), particle("top:sparks"));
    assert_eq!(breaking("base:none"), None);
    assert_eq!(breaking("base:named"), particle("base:dust"));
}

#[test]
fn blocks_name_their_particles() {
    let (content, _) = load(&game_packs());
    let particle = |name: &str| content.particles.key(&id(name));
    let block = |name: &str| content.blocks.by_identifier(&id(name)).unwrap().particles;
    let fragments = particle("strata:block_fragments");
    assert!(fragments.is_some());
    assert_eq!(
        block("strata:stone").breaking,
        fragments,
        "fragments by default"
    );
    assert_eq!(block("strata:fire").breaking, None);
    let water = block("strata:water");
    assert_eq!(
        (water.breaking, water.drip),
        (None, particle("strata:water_drip"))
    );
    assert_eq!(
        block("strata:water__3").drip,
        water.drip,
        "flowing water drips too"
    );
    assert_eq!(water.ambient, particle("strata:bubble"));
    let drip = content.particles.get(water.drip.unwrap()).unwrap();
    assert_eq!(drip.impact.map(|(p, _)| p), particle("strata:water_splash"));
    let bubble = content.particles.get(water.ambient.unwrap()).unwrap();
    assert!(bubble.texture.is_some() && bubble.in_liquid && bubble.gravity < 0.0);
}

#[test]
fn every_text_is_translated_in_every_language() {
    let (content, _) = load(&game_packs());
    let missing = content.translations.missing(&content.translation_keys());
    assert!(missing.is_empty(), "missing translations: {missing:#?}");
    for language in LANGUAGES {
        assert_eq!(
            content.translations.text(language, "game-title"),
            "Strata Mundi"
        );
    }
    assert_eq!(
        content.translations.text("fr", "block-strata-stone"),
        "Pierre"
    );
    assert_eq!(
        content.translations.text("lol", "block-strata-stone"),
        "ROCK"
    );
}

fn texture(content: &Content, name: &str) -> strata_core::texture::RgbaImage {
    content
        .textures
        .images
        .by_identifier(&id(name))
        .unwrap()
        .clone()
}

#[test]
fn ores_are_painted_on_high_resolution_png_bases() {
    let (content, errors) = load(&fixtures("hires"));
    assert!(errors.is_empty(), "{errors:#?}");
    assert_eq!(content.textures.resolution, 32);
    let ore = texture(&content, "base:ore");
    assert_eq!((ore.width(), ore.height()), (32, 32));
    assert_ne!(ore, texture(&content, "base:stone"));
}

#[test]
fn generated_textures_are_deterministic() {
    let (first, _) = load(&game_packs());
    let (second, _) = load(&game_packs());
    for (texture_id, name, image) in first.textures.images.iter() {
        assert_eq!(
            second.textures.images.get(texture_id),
            Some(image),
            "{name}"
        );
    }
}

#[test]
fn recolors_chain_their_swaps() {
    let (content, _) = load(&fixtures("demo"));
    let blue = strata_core::texture::Rgba([0, 0, 0x80, 255]);
    assert_eq!(texture(&content, "base:tool_blue").get(3, 3), blue);
}

#[test]
fn resource_packs_restyle_palettes_and_replace_textures() {
    let mut errors = Vec::new();
    let packs = PackSet::discover(&fixtures("demo"), &mut errors);
    let resources = PackSet::named(&fixtures("resource"), &["restyle".into()], &mut errors);
    let (plain, _) = Content::load(&packs, &PackSet::default());
    let (styled, more) = Content::load(&packs, &resources);
    errors.extend(more);
    assert!(errors.is_empty(), "{errors:#?}");
    assert_ne!(texture(&plain, "base:rock"), texture(&styled, "base:rock"));
    let red = strata_core::texture::Rgba([255, 0, 0, 255]);
    assert_eq!(texture(&styled, "base:tool").get(0, 0), red);
}

#[test]
fn missing_translations_are_reported() {
    let (content, _) = load(&fixtures("lang"));
    let missing = content.translations.missing(&[]);
    for expected in [("en", "bye"), ("lol", "hello"), ("lol", "bye")] {
        assert!(
            missing.contains(&(expected.0, expected.1.to_string())),
            "{expected:?} not in {missing:?}"
        );
    }
    assert_eq!(missing.len(), 3);
}

#[test]
fn logs_lie_along_the_clicked_axis() {
    let (content, _) = load(&game_packs());
    let upright = content.blocks.key(&id("strata:oak_log")).unwrap();
    let lying = content.blocks.key(&id("strata:oak_log__x")).unwrap();
    let block = content.blocks.get(upright).unwrap();
    let orientation = block.orientation.unwrap();
    assert_eq!(orientation.along(Face::East.axis()), lying);
    assert_eq!(orientation.along(Face::Up.axis()), upright);
    let lying_block = content.blocks.get(lying).unwrap();
    assert_eq!(lying_block.texture(Face::East), block.texture(Face::Up));
    assert_eq!(lying_block.texture(Face::Up), block.texture(Face::North));
    assert!(!lying_block.has_item);
    assert_eq!(content.block_name(lying), Some(&id("strata:oak_log")));
    let keys = content.translation_keys();
    assert!(!keys.iter().any(|key| key.contains("__")), "{keys:#?}");
}

#[test]
fn torches_and_lanterns_have_one_item_and_one_variant_per_side() {
    let (content, _) = load(&game_packs());
    let variants = |name: &str| {
        let family = content.blocks.key(&id(name)).unwrap();
        let attachment = content.blocks.get(family).unwrap().attachment.unwrap();
        let sides: Vec<Face> = Face::ALL
            .into_iter()
            .filter(|&side| attachment.on(side).is_some())
            .collect();
        for side in &sides {
            let variant = attachment.on(*side).unwrap();
            let block = content.blocks.get(variant).unwrap();
            assert_eq!(block.attachment.unwrap().support, *side);
            assert_eq!(block.has_item, variant == family, "{name} {side:?}");
            assert_eq!(content.block_name(variant), Some(&id(name)));
            assert_eq!(
                block.light_emission,
                content.blocks.get(family).unwrap().light_emission
            );
        }
        let items = content
            .items
            .iter()
            .filter(|(_, item_id, _)| {
                let family = id(name);
                item_id.namespace() == family.namespace()
                    && (item_id.name() == family.name()
                        || item_id.name().starts_with(&format!("{}__", family.name())))
            })
            .count();
        assert_eq!(items, 1, "{name}");
        sides
    };
    let walls = [Face::North, Face::South, Face::East, Face::West];
    let torch: Vec<Face> = [Face::Down].into_iter().chain(walls).collect();
    let mut torch_sides = variants("strata:torch");
    torch_sides.sort_by_key(|f| f.index());
    assert_eq!(torch_sides, torch);
    assert_eq!(variants("strata:lantern"), vec![Face::Up, Face::Down]);
    let hanging = content.blocks.key(&id("strata:lantern__ceiling")).unwrap();
    let standing = content.blocks.key(&id("strata:lantern")).unwrap();
    let texture = |block| content.blocks.get(block).unwrap().texture(Face::North);
    assert_ne!(texture(hanging), texture(standing), "the chain shows");
}

#[test]
fn attached_variants_are_aimed_where_they_are_drawn() {
    let (content, _) = load(&game_packs());
    let aim = |name: &str| {
        let key = content.blocks.key(&id(name)).unwrap();
        let hit = content.blocks.get(key).unwrap().hit_box().unwrap();
        hit.boxes().next().unwrap()
    };
    assert_eq!(aim("strata:torch"), HitBox::PLANT);
    let hanging = aim("strata:lantern__ceiling");
    assert_eq!(hanging.max[1], 1.0, "reaches the ceiling");
    assert!(hanging.min[1] > 0.0);
    for (name, axis, wall_at_max) in [
        ("strata:torch__north", 2, false),
        ("strata:torch__south", 2, true),
        ("strata:torch__west", 0, false),
        ("strata:torch__east", 0, true),
    ] {
        let hit = aim(name);
        let touching = if wall_at_max {
            hit.max[axis]
        } else {
            hit.min[axis]
        };
        let far = if wall_at_max {
            hit.min[axis]
        } else {
            hit.max[axis]
        };
        assert_eq!(
            touching,
            if wall_at_max { 1.0 } else { 0.0 },
            "{name} touches its wall"
        );
        assert_eq!(far, 0.5, "{name} stops at mid-block");
        let other = 2 - axis;
        assert!(hit.min[other] > 0.0 && hit.max[other] < 1.0, "{name}");
        assert!((0..3).all(|i| hit.min[i] < hit.max[i]), "{name}");
    }
}

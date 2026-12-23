//! The base pack's families: complete, named, and never making matter out of nothing;
//! small packs written for the test: overrides, colours, errors.

use super::*;
use crate::content::{Axis, Content, FormKind, ItemId, ItemKind};
use crate::crafting::{GridItems, RecipeShape};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

fn base() -> &'static Content {
    static CONTENT: OnceLock<Content> = OnceLock::new();
    CONTENT.get_or_init(|| {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = PackSet::discover(&dir, &mut Vec::new());
        let (content, errors) = Content::load(&packs, &PackSet::default());
        assert!(errors.is_empty(), "{errors:#?}");
        content
    })
}

fn id(name: &str) -> Identifier {
    name.parse().unwrap()
}

/// A pack written in a temporary folder, over the base one.
struct TestPack(PathBuf);

impl TestPack {
    fn new(name: &str, files: &[(&str, &str)]) -> Self {
        let root =
            std::env::temp_dir().join(format!("strata-families-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs/strata");
        let pack = root.join("more");
        let write = |path: PathBuf, text: &str| {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        };
        let manifest = std::fs::read_to_string(source.join("pack.ron")).unwrap();
        write(pack.join("pack.ron"), &manifest.replace("strata", "more"));
        for (path, text) in files {
            write(pack.join(path), text);
        }
        Self(root)
    }

    fn load(&self) -> (Content, Vec<String>) {
        let mut errors = Vec::new();
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = PackSet::discover(&dir, &mut errors);
        let more = PackSet::discover(&self.0, &mut errors);
        let packs = PackSet::joined(&packs, &more);
        let (content, more) = Content::load(&packs, &PackSet::default());
        errors.extend(more);
        (content, errors.iter().map(ToString::to_string).collect())
    }
}

impl Drop for TestPack {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_material_gives_its_forms() {
    let content = base();
    let block = |name: &str| content.blocks.by_identifier(&id(name)).unwrap();
    let (stone, stairs) = (
        block("strata:deep_stone"),
        block("strata:deep_stone_stairs"),
    );
    assert_eq!(stairs.hardness, stone.hardness);
    assert_eq!(stairs.overhang, stone.overhang);
    assert_eq!(stairs.tool, stone.tool);
    assert_eq!(stairs.sound, stone.sound);
    assert_eq!(stairs.faces, stone.faces);
    assert_eq!(stairs.form.map(|f| f.kind), Some(FormKind::Stairs));
    let beam = block("strata:oak_beam");
    assert_eq!(beam.orientation.map(|o| o.axis), Some(Axis::Y));
    assert_eq!(beam.flammability, block("strata:oak_planks").flammability);
    for name in [
        "strata:oak_slab",
        "strata:mossy_deep_stone_bricks_wall",
        "strata:cracked_stone_bricks",
        "strata:chiseled_sandstone",
        "strata:polished_ferrous_rock_slab",
    ] {
        assert!(content.items.key(&id(name)).is_some(), "{name}");
    }
}

#[test]
fn existing_blocks_are_used_not_copied() {
    let content = base();
    for name in [
        "stone_bricks",
        "polished_stone",
        "cut_sandstone",
        "chiseled_stone_bricks",
    ] {
        let name = id(&format!("strata:{name}"));
        assert!(content.families.member(&name).is_some(), "{name}");
        let texture = content.blocks.by_identifier(&name).unwrap();
        assert!(texture.category.is_some());
    }
    let bricks = content
        .blocks
        .by_identifier(&id("strata:stone_bricks"))
        .unwrap();
    assert_eq!(bricks.overhang, Some(7), "as its own file says");
}

#[test]
fn names_agree_in_french() {
    let content = base();
    let name = |language: &str, block: &str| {
        let key = id(block).translation_key("block");
        content.translations.text(language, &key)
    };
    assert_eq!(name("fr", "strata:oak_stairs"), "Escalier en chêne");
    assert_eq!(
        name("fr", "strata:polished_deep_stone_slab"),
        "Dalle de roche profonde polie"
    );
    assert_eq!(
        name("fr", "strata:mossy_cobblestone"),
        "Pierre taillée moussue"
    );
    assert_eq!(
        name("fr", "strata:mossy_stone_bricks_stairs"),
        "Escalier de briques de pierre moussues"
    );
    assert_eq!(name("fr", "strata:cracked_bricks"), "Briques fissurées");
    assert_eq!(name("fr", "strata:cut_red_sandstone"), "Grès rouge taillé");
    assert_eq!(name("fr", "strata:polished_stone"), "Pierre polie");
    assert_eq!(name("en", "strata:oak_stairs"), "Oak Stairs");
    assert_eq!(name("en", "strata:stone_bricks_wall"), "Stone Brick Wall");
    assert_eq!(name("lol", "strata:oak_slab"), "OAK HAF BLOK");
}

/// French names of materials must say how to follow « Dalle » and agree.
#[test]
fn every_french_source_says_its_gender() {
    let content = base();
    for member in &content.families.members {
        for source in [&member.source, &member.material] {
            let key = source.translation_key("block");
            if content
                .families
                .member(source)
                .is_some_and(|m| m.block != *source)
            {
                continue;
            }
            let written = |name| content.translations.attribute("fr", &key, name, &[]);
            let composed = content.families.member(source).is_some();
            assert!(
                composed || (written("of").is_some() && written("gender").is_some()),
                "{key}"
            );
        }
    }
}

/// What a block is worth in its material: a slab is half of it.
fn worth(content: &Content, item: ItemId) -> Option<f64> {
    let name = content.items.identifier(item)?;
    let known = content.families.member(name).is_some()
        || content.families.of_material(name).next().is_some();
    if !known {
        return None;
    }
    let ItemKind::Block(block) = content.items.get(item)?.kind else {
        return None;
    };
    match content.blocks.get(block)?.form.map(|form| form.kind) {
        Some(FormKind::Slab) => Some(0.5),
        None | Some(FormKind::Stairs | FormKind::Wall) => Some(1.0),
        // Joinery and furniture never turn back into anything (checked apart).
        Some(_) => None,
    }
}

/// Doors, fences, furniture…: spent for good, whatever sticks and books they also take.
#[test]
fn joinery_never_turns_back_into_matter() {
    let content = base();
    let finished = |item: ItemId| {
        let ItemKind::Block(block) = content.items.get(item)?.kind else {
            return None;
        };
        let kind = content.blocks.get(block)?.form?.kind;
        Some(!matches!(
            kind,
            FormKind::Slab | FormKind::Stairs | FormKind::Wall
        ))
    };
    let mut made = 0;
    for (_, name, recipe) in content.recipes.iter() {
        let used = recipe.ingredients();
        assert!(
            !used
                .iter()
                .flat_map(|i| i.items())
                .any(|&item| finished(item) == Some(true)),
            "{name}"
        );
        made += usize::from(finished(recipe.result) == Some(true));
    }
    assert_eq!(
        made,
        5 * 9 + 3,
        "nine forms per wood, carpet, pot and chain"
    );
    for cutting in content.cooking.cuttings() {
        assert_ne!(finished(cutting.result), Some(true), "{}", cutting.id);
    }
}

/// A value of matter no recipe can raise: whatever the round trips between the grid, the
/// stonecutter and the furnace, nothing is made out of nothing.
#[test]
fn no_round_trip_makes_matter() {
    let content = base();
    let mut checked = 0;
    for (_, name, recipe) in content.recipes.iter() {
        let Some(result) = worth(content, recipe.result) else {
            continue;
        };
        let worths: Vec<Option<f64>> = (recipe.ingredients().iter())
            .map(|i| i.items().first().and_then(|&item| worth(content, item)))
            .collect();
        if worths.iter().all(Option::is_none) {
            continue;
        }
        let used: f64 = worths.iter().flatten().sum();
        assert!(result * f64::from(recipe.count) <= used, "{name}");
        checked += 1;
    }
    for cutting in content.cooking.cuttings() {
        let used = worth(content, cutting.ingredient.items()[0]).unwrap();
        let made = worth(content, cutting.result).unwrap() * f64::from(cutting.count);
        assert!(made <= used, "{}", cutting.id);
        checked += 1;
    }
    for cooked in content.cooking.recipes() {
        let used = (cooked.ingredient.items().first()).and_then(|&i| worth(content, i));
        if let (Some(used), Some(made)) = (used, worth(content, cooked.result)) {
            assert!(made * f64::from(cooked.count) <= used, "{}", cooked.id);
        }
    }
    assert!(checked > 200, "{checked}");
}

/// Laying a recipe finds it, never another one (planks in a column are sticks).
#[test]
fn no_recipe_hides_another() {
    let content = base();
    let mut seen: HashMap<Vec<Option<ItemId>>, Identifier> = HashMap::new();
    for (key, name, recipe) in content.recipes.iter() {
        let mut cells = vec![None; 9];
        for (cell, ingredient) in recipe.cells_in(3) {
            cells[cell] = ingredient.items().first().copied();
        }
        let grid = GridItems {
            side: 3,
            cells: &cells,
        };
        let found = content.recipes.find(grid).unwrap();
        if matches!(recipe.shape, RecipeShape::Shaped { .. }) && recipe.group.is_some() {
            let found = content.recipes.identifier(found).unwrap();
            assert_eq!(found, name);
        }
        let _ = key;
        if let Some(other) = seen.insert(cells, name.clone())
            && recipe.group.is_some()
        {
            panic!("{name} is laid like {other}");
        }
    }
}

#[test]
fn a_pack_replaces_a_generated_block() {
    let pack = TestPack::new(
        "override",
        &[(
            "blocks/strata/oak_stairs.ron",
            r#"Block(textures: All("strata:stone"), hardness: 9.0, placement: Stairs)"#,
        )],
    );
    let (content, errors) = pack.load();
    assert!(errors.is_empty(), "{errors:#?}");
    let stairs = content
        .blocks
        .by_identifier(&id("strata:oak_stairs"))
        .unwrap();
    assert_eq!(stairs.hardness, 9.0);
    assert!(
        content.recipes.key(&id("strata:oak_stairs")).is_some(),
        "still crafted"
    );
}

#[test]
fn sixteen_colours_take_a_few_lines() {
    let pack = TestPack::new(
        "colours",
        &[
            (
                "palette.ron",
                r##"{"grey_plaster": ["#707070", "#808080"], "red_plaster": ["#a02020", "#c03030"], "blue_plaster": ["#2020a0", "#3030c0"]}"##,
            ),
            (
                "textures/grey_plaster.ron",
                r#"Material(ramp: "grey_plaster", pattern: Noise(cells: (4, 4), octaves: 1))"#,
            ),
            (
                "blocks/grey_plaster.ron",
                r#"Block(textures: All("more:grey_plaster"))"#,
            ),
            (
                "block_families/plaster.ron",
                r#"BlockFamily(
                    materials: ["more:grey_plaster"],
                    recolors: Some(Recolors(ramp: "grey_plaster", into: ["red_plaster", "blue_plaster"])),
                    shapes: ["strata:slab", "strata:stairs"],
                )"#,
            ),
        ],
    );
    let (content, errors) = pack.load();
    assert!(errors.is_empty(), "{errors:#?}");
    for name in [
        "more:grey_plaster_slab",
        "more:red_plaster",
        "more:blue_plaster_stairs",
    ] {
        assert!(content.items.key(&id(name)).is_some(), "{name}");
    }
    let color = |name: &str| {
        let layer = content.textures.layer(&id(name)).unwrap();
        content.textures.images.get(layer).unwrap().get(3, 3).0
    };
    let [red, _, blue, _] = color("more:red_plaster");
    assert!(red > blue);
}

#[test]
fn mistakes_name_the_family_file() {
    let family = |body: &str| format!("BlockFamily({body})");
    let pack = TestPack::new(
        "errors",
        &[
            (
                "block_families/a.ron",
                &family(r#"materials: ["more:nothing"], shapes: ["strata:slab"]"#),
            ),
            (
                "block_families/b.ron",
                &family(r#"materials: ["strata:water"], shapes: ["strata:slab"]"#),
            ),
            (
                "block_families/c.ron",
                &family(r#"materials: ["strata:glass"], shapes: ["more:arch"]"#),
            ),
            (
                "block_families/d.ron",
                &family(r#"materials: ["strata:stone"], shapes: ["strata:slab"]"#),
            ),
        ],
    );
    let (_, errors) = pack.load();
    let expect = [
        ("a.ron", "unknown material `more:nothing`"),
        ("b.ron", "`strata:water` is no material"),
        ("c.ron", "unknown block form `more:arch`"),
        (".ron", "`strata:stone_slab` is made twice"),
    ];
    for (file, message) in expect {
        let told = errors
            .iter()
            .any(|e| e.contains(file) && e.contains(message));
        assert!(told, "{message}: {errors:#?}");
    }
    assert_eq!(errors.len(), expect.len(), "{errors:#?}");
}

#[test]
fn wooden_joinery_burns_and_belongs_to_its_tags() {
    let content = base();
    let planks = content.blocks.by_identifier(&id("strata:oak_planks"));
    for (form, tag) in [
        ("door", "doors"),
        ("trapdoor", "trapdoors"),
        ("fence", "fences"),
        ("fence_gate", "fence_gates"),
        ("ladder", "ladders"),
        ("sign", "signs"),
        ("chair", "chairs"),
        ("table", "tables"),
        ("shelf", "shelves"),
    ] {
        let tagged = content.tags.get(&id(&format!("strata:{tag}"))).unwrap();
        for wood in ["oak", "birch", "fir", "acacia", "jungle"] {
            let name = id(&format!("strata:{wood}_{form}"));
            let block = content.blocks.by_identifier(&name).unwrap();
            assert_eq!(block.flammability, planks.unwrap().flammability, "{name}");
            assert!(
                tagged.contains(&content.items.key(&name).unwrap()),
                "{name}"
            );
        }
    }
}

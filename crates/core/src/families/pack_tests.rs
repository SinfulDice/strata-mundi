//! Small packs written for the test over the base one: overrides, removals, colours,
//! errors.

use super::tests::{base, id};
use super::*;
use crate::advancement::{Event, ProgressState};
use crate::content::Content;
use std::path::{Path, PathBuf};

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
fn a_block_file_may_use_the_textures_of_its_form() {
    let pack = TestPack::new(
        "own-door",
        &[(
            "blocks/strata/oak_door.ron",
            r#"Block(textures: All("strata:oak_door"), hardness: 9.0,
                placement: Door(upper: Some("strata:oak_door_upper")))"#,
        )],
    );
    let (content, errors) = pack.load();
    assert!(errors.is_empty(), "{errors:#?}");
    for name in ["strata:oak_door", "strata:oak_door_upper"] {
        assert!(content.textures.layer(&id(name)).is_some(), "{name}");
    }
}

#[test]
fn packs_remove_generated_entries() {
    let pack = TestPack::new(
        "remove",
        &[(
            "remove.ron",
            r#"{
                "blocks": ["strata:oak_stairs", "strata:cracked_bricks", "strata:cut_sandstone"],
                "recipes": ["strata:birch_stairs"],
                "stonecutting": ["strata:stone_slab_from_stone"],
                "cooking": ["strata:cracked_stone_bricks"],
                "textures": ["strata:mossy_bricks"],
            }"#,
        )],
    );
    let (content, errors) = pack.load();
    // The base pack's own files still name what is gone.
    let unexpected: Vec<_> = (errors.iter())
        .filter(|e| e.contains("cannot remove") || e.contains("material"))
        .collect();
    assert!(unexpected.is_empty(), "{unexpected:#?}");
    for name in ["oak_stairs", "cracked_bricks", "cut_sandstone"] {
        let name = id(&format!("strata:{name}"));
        assert!(content.blocks.key(&name).is_none(), "{name}");
        assert!(content.recipes.key(&name).is_none(), "{name}");
    }
    assert!(content.blocks.key(&id("strata:birch_stairs")).is_some());
    assert!(content.recipes.key(&id("strata:birch_stairs")).is_none());
    let cut = |name: &str| content.cooking.cuttings().iter().any(|c| c.id == id(name));
    assert!(!cut("strata:stone_slab_from_stone") && cut("strata:stone_stairs_from_stone"));
    assert!(content.textures.layer(&id("strata:mossy_bricks")).is_none());
}

/// The slab learnt first may be of any wood: the others come with it.
#[test]
fn an_advancement_asking_for_one_recipe_takes_any_of_its_group() {
    let pack = TestPack::new(
        "learn-slab",
        &[(
            "advancements/slab.ron",
            r#"Advancement(
                tab: "strata:survival",
                icon: "strata:oak_slab",
                criteria: [LearnRecipe(Some("strata:oak_slab"))],
            )"#,
        )],
    );
    let (content, _) = pack.load();
    let slab = content.advancements.key(&id("more:slab")).unwrap();
    let learn = |name: &str| {
        let mut state = ProgressState::default();
        let recipe = content.recipes.key(&id(name)).unwrap();
        (content.advancements).record(&mut state, &Event::LearnedRecipe(recipe));
        state.done.contains(&slab)
    };
    assert!(learn("strata:oak_slab") && learn("strata:birch_slab"));
    assert!(!learn("strata:oak_stairs"));
}

/// The oak bookshelf is older than its family: it is written apart but belongs to it.
#[test]
fn the_oak_bookshelf_goes_with_the_others() {
    let content = base();
    let recipe = |name: &str| content.recipes.key(&id(name)).unwrap();
    let group: Vec<_> = (content.recipes.learnt_with(recipe("strata:bookshelf"))).collect();
    assert_eq!(group.len(), 5);
    assert!(group.contains(&recipe("strata:birch_bookshelf")));
    let tag = content.tags.get(&id("strata:bookshelves")).unwrap();
    let oak = content.items.key(&id("strata:bookshelf")).unwrap();
    assert_eq!((tag.len(), tag.contains(&oak)), (5, true));
}

#[test]
fn removing_what_no_family_makes_is_told() {
    let pack = TestPack::new(
        "remove-nothing",
        &[(
            "remove.ron",
            r#"{ "blocks": ["strata:oak_wall"], "recipes": ["strata:oak_wall"] }"#,
        )],
    );
    let (_, errors) = pack.load();
    let told = |category: &str| {
        let message = format!("cannot remove `strata:oak_wall`: no such entry in `{category}`");
        errors.iter().any(|e| e.contains(&message))
    };
    assert!(told("blocks") && told("recipes"), "{errors:#?}");
    assert_eq!(errors.len(), 2, "{errors:#?}");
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
fn a_wrong_dye_or_one_pattern_too_many_names_its_file() {
    let dye = r##"Dye(color: "#ffffff", order: 90, item: "strata:nowhere")"##;
    let pattern = r#"BannerPattern(texture: "strata:banner_cross", order: 9999)"#;
    let names: Vec<String> = (0..256)
        .map(|index| format!("banner_patterns/more/extra_{index}.ron"))
        .collect();
    let mut files: Vec<(&str, &str)> = names.iter().map(|name| (&**name, pattern)).collect();
    files.push(("dyes/more/wrong.ron", dye));
    let (content, errors) = TestPack::new("dyes", &files).load();
    let named = |file: &str| errors.iter().filter(|error| error.contains(file)).count();
    assert_eq!(content.banners.patterns().len(), 256);
    assert_eq!(named("extra_"), 16, "those beyond the last");
    assert!(named("wrong.ron") > 0, "{errors:#?}");
}

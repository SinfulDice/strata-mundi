use super::*;
use crate::content::Content;
use crate::pack::PackSet;
use std::path::PathBuf;

/// The game's own pack, with another over it made of `files`, and what was wrong.
fn packed(name: &str, files: &[(&str, &str)]) -> (Content, Vec<String>) {
    let root = std::env::temp_dir().join(format!("strata-herds-{name}-{}", std::process::id()));
    let pack = root.join("other");
    let manifest = "(namespace: \"other\", priority: 10)";
    for (path, text) in files.iter().chain(&[("pack.ron", manifest)]) {
        let file = pack.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    let game = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::joined(
        &PackSet::discover(&game, &mut Vec::new()),
        &PackSet::discover(&root, &mut Vec::new()),
    );
    let (content, errors) = Content::load(&packs, &PackSet::default());
    std::fs::remove_dir_all(root).unwrap();
    (content, errors.iter().map(ToString::to_string).collect())
}

fn herd<'a>(content: &'a Content, species: &str) -> Option<&'a Livestock> {
    let kind = content.entities.key(&species.parse().unwrap()).unwrap();
    content.livestock.get(&kind)
}

fn color(coat: &Coat, dye: &str) -> u8 {
    coat.color_of(&dye.parse().unwrap()).unwrap()
}

#[test]
fn a_fleece_has_the_sixteen_colours_and_the_young_mixes_its_parents() {
    let (content, errors) = packed("colours", &[]);
    assert!(errors.is_empty(), "{errors:#?}");
    let coat = herd(&content, "strata:sheep")
        .unwrap()
        .coat
        .clone()
        .unwrap();
    assert_eq!(coat.colors.len(), 16);
    let of = |dye| color(&coat, dye);
    let mut rng = Rng::new(5);
    let (red, yellow) = (of("strata:red"), of("strata:yellow"));
    for parents in [(red, yellow), (yellow, red)] {
        assert_eq!(coat.inherited(parents, &mut rng), of("strata:orange"));
    }
    let (black, green) = (of("strata:black"), of("strata:green"));
    let born: std::collections::BTreeSet<u8> = (0..50)
        .map(|_| coat.inherited((black, green), &mut rng))
        .collect();
    assert_eq!(born, [black, green].into(), "no such mix: one of theirs");
    assert_eq!(coat.inherited((green, green), &mut rng), green);
}

#[test]
fn wild_sheep_are_mostly_white_and_never_blue() {
    let (content, _) = packed("natural", &[]);
    let coat = herd(&content, "strata:sheep")
        .unwrap()
        .coat
        .clone()
        .unwrap();
    let mut rng = Rng::new(9);
    let mut counts = [0; 16];
    for _ in 0..2000 {
        counts[usize::from(coat.natural(&mut rng))] += 1;
    }
    let count = |dye| counts[usize::from(color(&coat, dye))];
    assert!((1540..1740).contains(&count("strata:white")), "{counts:?}");
    for rare in [
        "strata:black",
        "strata:gray",
        "strata:light_gray",
        "strata:brown",
    ] {
        assert!(count(rare) > 20, "{rare} {counts:?}");
    }
    assert_eq!(count("strata:blue"), 0);
}

#[test]
fn tooltips_tell_what_shears_dyes_and_buckets_do_to_creatures() {
    let (content, _) = packed("tips", &[]);
    for (name, line) in [
        ("strata:shears", "Tond : Mouton"),
        ("strata:red_dye", "Teint : Mouton"),
        ("strata:bucket", "Trait : Vache"),
    ] {
        let item = content.items.key(&name.parse().unwrap()).unwrap();
        let tip = content.item_tooltip(item, "fr", false);
        assert!(tip.lines().any(|l| l == line), "{tip}");
        for language in crate::lang::LANGUAGES {
            assert!(
                !content
                    .item_tooltip(item, language, true)
                    .contains("tending-")
            );
        }
    }
    let bread = content.items.key(&"strata:bread".parse().unwrap()).unwrap();
    assert!(!content.item_tooltip(bread, "fr", true).contains("Mouton"));
}

#[test]
fn the_young_grow_in_a_few_steps() {
    let young = Young {
        rig: None,
        scale: (0.4, 0.8),
        grows: 100,
        meal: 0.1,
    };
    let sizes = [100, 76, 75, 50, 25, 1].map(|left| young.scale_with(left));
    let wanted = [0.4, 0.4, 0.5, 0.6, 0.7, 0.7];
    for (size, wanted) in sizes.into_iter().zip(wanted) {
        assert!((size - wanted).abs() < 1e-5, "{sizes:?}");
    }
}

#[test]
fn a_pack_changes_what_is_raised_and_a_wrong_file_is_told() {
    let cow = r#"Livestock(species: "strata:cow", eats: [Item("strata:apple")])"#;
    let (content, errors) = packed("change", &[("livestock/strata/cow.ron", cow)]);
    assert!(errors.is_empty(), "{errors:#?}");
    let raised = herd(&content, "strata:cow").unwrap();
    assert!(raised.eats.len() == 1 && raised.milk.is_none());

    for (rest, says) in [
        (
            r#"breeding: Some((ready: 9, rests: 9, within: 5, most: 5, around: 9))"#,
            "young",
        ),
        (r#"young: Some((scale: (0.9, 0.5), grows: 9))"#, "smallest"),
        (r#"young: Some((scale: (0.5, 0.9), grows: 0))"#, "seconds"),
        (
            r#"milk: Some((takes: "strata:bucket", gives: "strata:bucket", every: 0))"#,
            "milk",
        ),
        (
            r#"coat: Some((rig: "strata:fleece", tool: "strata:shears", count: (1, 2), colors: {}))"#,
            "natural",
        ),
    ] {
        let text = format!(r#"Livestock(species: "strata:cow", {rest})"#);
        let (content, errors) = packed("wrong", &[("livestock/strata/cow.ron", &text)]);
        assert!(
            errors.iter().any(|e| e.contains(says)),
            "{says}: {errors:#?}"
        );
        assert!(
            herd(&content, "strata:cow").unwrap().milk.is_some(),
            "the one before"
        );
    }
    let coat = r#"Livestock(species: "strata:sheep", coat: Some((rig: "strata:fleece",
        tool: "strata:sheers", count: (1, 2),
        colors: {"strata:white": (gives: "strata:white_wool", natural: 1)})))"#;
    let (_, errors) = packed("tool", &[("livestock/strata/sheep.ron", coat)]);
    assert!(
        errors.iter().any(|e| e.contains("strata:sheers")),
        "{errors:#?}"
    );
    let stone = r#"Livestock(species: "strata:item")"#;
    let (_, errors) = packed("nobody", &[("livestock/a.ron", stone)]);
    assert!(
        errors.iter().any(|e| e.contains("no creature")),
        "{errors:#?}"
    );
}

//! The sixteen colours of the base pack.

use super::tests::{base, id};
use crate::content::{Block, Content, ItemKind};
use crate::id::Identifier;

const COLOURED: [&str; 6] = [
    "wool",
    "carpet",
    "terracotta",
    "concrete",
    "concrete_powder",
    "glass",
];

fn dyes(content: &Content) -> Vec<Identifier> {
    content.dyes.iter().map(|dye| dye.id.clone()).collect()
}

fn block<'a>(content: &'a Content, name: &str) -> &'a Block {
    let block = content.blocks.by_identifier(&id(&format!("strata:{name}")));
    block.unwrap_or_else(|| panic!("{name}"))
}

#[test]
fn every_block_comes_in_sixteen_colours_sharing_their_textures() {
    let content = base();
    let dyes = dyes(content);
    assert_eq!(dyes.len(), 16);
    for form in COLOURED {
        let mut looks = Vec::new();
        for dye in &dyes {
            let block = block(content, &format!("{}_{form}", dye.name()));
            looks.push((block.faces, block.paint.map(|paint| paint.tint.0)));
        }
        // The terracottas of the badlands are older: they keep their own textures.
        let own = looks.iter().filter(|(_, paint)| paint.is_none()).count();
        assert_eq!(own, if form == "terracotta" { 4 } else { 0 }, "{form}");
        let painted: Vec<_> = looks.iter().filter(|(_, paint)| paint.is_some()).collect();
        assert!(painted.iter().all(|look| look.0 == painted[0].0), "{form}");
        for (i, look) in looks.iter().enumerate() {
            assert!(!looks[..i].contains(look), "{form} {}", dyes[i]);
        }
    }
}

#[test]
fn each_dye_colours_eight_blocks_of_any_colour() {
    let content = base();
    for dye in content.dyes.iter() {
        let used = content.items.key(&dye.item).unwrap();
        for form in ["wool", "terracotta", "glass", "concrete_powder"] {
            let name = id(&format!("strata:dyed_{}_{form}", dye.id.name()));
            let recipe = content
                .recipes
                .key(&name)
                .and_then(|r| content.recipes.get(r));
            let recipe = recipe.unwrap();
            assert_eq!(recipe.count, 8, "{name}");
            let takes = recipe.ingredients();
            assert_eq!(takes.iter().filter(|i| i.accepts(used)).count(), 1);
            assert_eq!(takes.len(), 9, "{name}");
        }
    }
}

/// Learning to dye one wool teaches the others, not the glass.
#[test]
fn colours_of_a_family_are_learnt_together() {
    let content = base();
    let recipe = |name: &str| content.recipes.key(&id(name)).unwrap();
    let learnt: Vec<_> = content
        .recipes
        .learnt_with(recipe("strata:dyed_red_wool"))
        .collect();
    assert_eq!(learnt.len(), 16);
    assert!(learnt.contains(&recipe("strata:dyed_blue_wool")));
    assert!(!learnt.contains(&recipe("strata:dyed_blue_glass")));
}

#[test]
fn concrete_powder_sets_into_the_concrete_of_its_colour() {
    let content = base();
    for dye in dyes(content) {
        let powder = block(content, &format!("{}_concrete_powder", dye.name()));
        let concrete = id(&format!("strata:{}_concrete", dye.name()));
        assert_eq!(powder.hardens, content.blocks.key(&concrete), "{dye}");
        assert!(powder.hardens.is_some() && powder.overhang == Some(0));
    }
}

#[test]
fn wool_burns_and_the_rest_does_not() {
    let content = base();
    for dye in dyes(content) {
        for form in COLOURED {
            let burns = matches!(form, "wool" | "carpet");
            let block = block(content, &format!("{}_{form}", dye.name()));
            assert_eq!(block.flammability.is_some(), burns, "{dye} {form}");
        }
    }
}

#[test]
fn colours_are_named_and_agree() {
    let content = base();
    let name = |item: &str, language: &str| {
        let key = content.items.key(&id(&format!("strata:{item}"))).unwrap();
        content.item_name(key, language)
    };
    for (item, french) in [
        ("white_wool", "Laine blanche"),
        ("red_wool", "Laine rouge"),
        ("green_wool", "Laine verte"),
        ("green_carpet", "Tapis vert"),
        ("white_carpet", "Tapis blanc"),
        ("white_concrete", "Béton blanc"),
        ("purple_concrete", "Béton violet"),
        ("black_concrete_powder", "Poudre de béton noir"),
        ("light_blue_glass", "Verre bleu clair"),
        ("gray_terracotta", "Terre cuite grise"),
        ("gray_terracotta_slab", "Dalle de terre cuite grise"),
        ("blue_concrete_stairs", "Escalier en béton bleu"),
    ] {
        assert_eq!(name(item, "fr"), french);
    }
    assert_eq!(name("light_gray_carpet", "en"), "Light Gray Carpet");
    assert_eq!(name("lime_concrete_slab", "en"), "Lime Concrete Slab");
}

/// Lists show the colours of a block side by side, in the order of the dyes.
#[test]
fn lists_keep_the_colours_in_order() {
    let content = base();
    let mut items: Vec<_> = content.items.iter().collect();
    items.sort_by_key(|&(item, name, _)| content.place_in_lists(item, name));
    let order: Vec<&str> = (items.iter())
        .filter(|(_, _, item)| matches!(item.kind, ItemKind::Flat(_)))
        .filter_map(|(item, ..)| content.dye_items.get(item))
        .map(Identifier::name)
        .collect();
    let dyes = dyes(content);
    assert_eq!(order, dyes.iter().map(Identifier::name).collect::<Vec<_>>());
    let wools: Vec<&str> = (items.iter())
        .filter_map(|(_, name, _)| name.name().strip_suffix("_wool"))
        .collect();
    assert_eq!(wools, order);
}

/// Older worlds name these blocks: they must stay.
#[test]
fn blocks_older_than_the_colours_keep_their_names() {
    let content = base();
    for name in [
        "terracotta",
        "white_terracotta",
        "orange_terracotta",
        "yellow_terracotta",
        "red_terracotta",
        "red_terracotta_stairs",
        "white_terracotta_wall",
        "white_carpet",
        "glass",
    ] {
        block(content, name);
    }
    assert!(content.items.key(&id("strata:wool")).is_some());
}

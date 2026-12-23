//! Wooden joinery and furniture, as the base pack gives them.

use super::tests::{base, id};
use crate::content::{FormKind, ItemId, ItemKind};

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
        5 * 9 + 3 + 2 * 16,
        "nine forms per wood, pot, chain, painting, carpets, banners"
    );
    for cutting in content.cooking.cuttings() {
        assert_ne!(finished(cutting.result), Some(true), "{}", cutting.id);
    }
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

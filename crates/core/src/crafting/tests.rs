use super::*;
use crate::content::{Item, ItemId, ItemKind, Registry, TextureId};
use crate::id::Identifier;

pub(super) const LOG: ItemId = ItemId(0);
pub(super) const OAK: ItemId = ItemId(1);
pub(super) const BIRCH: ItemId = ItemId(2);
pub(super) const STICK: ItemId = ItemId(3);
pub(super) const TABLE: ItemId = ItemId(4);
pub(super) const WATER: ItemId = ItemId(5);
pub(super) const BUCKET: ItemId = ItemId(6);
pub(super) const DIRT: ItemId = ItemId(7);
pub(super) const MUD: ItemId = ItemId(8);
pub(super) const COAL: ItemId = ItemId(9);
pub(super) const TORCH: ItemId = ItemId(10);

pub(super) fn id(name: &str) -> Identifier {
    Identifier::new("test", name).unwrap()
}

pub(super) fn items() -> Registry<ItemId, Item> {
    let mut items = Registry::default();
    let names = [
        "log", "oak", "birch", "stick", "table", "water", "bucket", "dirt", "mud", "coal", "torch",
    ];
    for name in names {
        let item = Item {
            bow: None,
            ammo: None,
            max_stack: if name == "water" { 1 } else { 64 },
            category: None,
            kind: ItemKind::Flat(TextureId::MISSING),
            paint: None,
            action: None,
            durability: None,
            equip: None,
            tool: None,
            remainder: (name == "water").then_some(BUCKET),
            kit: None,
            upgrade: None,
            bag: None,
            utility: Default::default(),
            gear: Default::default(),
        };
        items.insert(id(name), item);
    }
    items
}

pub(super) fn planks() -> Ingredient {
    Ingredient::new(vec![BIRCH, OAK], Some(id("planks")))
}

pub(super) fn shaped(
    width: usize,
    cells: Vec<Option<Ingredient>>,
    result: ItemId,
    count: u16,
) -> Recipe {
    Recipe {
        shape: RecipeShape::Shaped {
            width,
            height: cells.len() / width,
            cells,
        },
        result,
        count,
        starting: true,
        copies: false,
        group: None,
    }
}

pub(super) fn recipes() -> Recipes {
    let item = |i| Some(Ingredient::item(i));
    let list = vec![
        (
            id("oak"),
            Recipe {
                shape: RecipeShape::Shapeless(vec![Ingredient::item(LOG)]),
                result: OAK,
                count: 4,
                starting: true,
                copies: false,
                group: None,
            },
        ),
        (
            id("stick"),
            shaped(1, vec![Some(planks()), Some(planks())], STICK, 4),
        ),
        (id("table"), shaped(2, vec![Some(planks()); 4], TABLE, 1)),
        (
            id("torch"),
            shaped(2, vec![item(COAL), None, None, item(STICK)], TORCH, 4),
        ),
        (
            id("mud"),
            Recipe {
                shape: RecipeShape::Shapeless(vec![
                    Ingredient::item(DIRT),
                    Ingredient::item(DIRT),
                    Ingredient::item(WATER),
                ]),
                result: MUD,
                count: 2,
                starting: false,
                copies: false,
                group: None,
            },
        ),
    ];
    Recipes::new(list)
}

pub(super) fn find(recipes: &Recipes, side: usize, cells: &[Option<ItemId>]) -> Option<String> {
    let found = recipes.find(GridItems { side, cells })?;
    Some(recipes.identifier(found)?.name().to_owned())
}

#[test]
fn shaped_recipes_are_found_anywhere_with_tags() {
    let recipes = recipes();
    let n = None;
    assert_eq!(
        find(&recipes, 2, &[Some(OAK), n, Some(BIRCH), n]).as_deref(),
        Some("stick")
    );
    let low_right = [n, n, n, n, Some(OAK), n, n, Some(OAK), n];
    assert_eq!(find(&recipes, 3, &low_right).as_deref(), Some("stick"));
    let mixed = [Some(OAK), Some(BIRCH), Some(BIRCH), Some(OAK)];
    assert_eq!(find(&recipes, 2, &mixed).as_deref(), Some("table"));
    assert_eq!(find(&recipes, 2, &[Some(OAK), Some(OAK), n, n]), None);
    assert_eq!(find(&recipes, 2, &[Some(LOG), n, n, Some(STICK)]), None);
}

#[test]
fn shaped_recipes_also_match_mirrored() {
    let recipes = recipes();
    let n = None;
    assert_eq!(
        find(&recipes, 2, &[Some(COAL), n, n, Some(STICK)]).as_deref(),
        Some("torch")
    );
    assert_eq!(
        find(&recipes, 2, &[n, Some(COAL), Some(STICK), n]).as_deref(),
        Some("torch")
    );
    assert_eq!(
        find(&recipes, 2, &[Some(STICK), n, n, Some(COAL)]),
        None,
        "upside down"
    );
}

#[test]
fn shapeless_recipes_take_any_cells_in_any_order() {
    let recipes = recipes();
    let n = None;
    let cells = [n, Some(WATER), n, Some(DIRT), n, n, n, n, Some(DIRT)];
    assert_eq!(find(&recipes, 3, &cells).as_deref(), Some("mud"));
    assert_eq!(
        find(&recipes, 2, &[n, n, Some(LOG), n]).as_deref(),
        Some("oak")
    );
    assert_eq!(
        find(&recipes, 2, &[Some(LOG), n, Some(LOG), n]),
        None,
        "one log too many"
    );
    assert_eq!(find(&recipes, 2, &[n; 4]), None);
}

#[test]
fn a_hint_shows_for_part_of_an_unknown_recipe() {
    let recipes = recipes();
    let n = None;
    let mud = recipes.key(&id("mud")).unwrap();
    let unknown = |r| r != mud;
    let grid = |cells: &[Option<ItemId>]| GridItems { side: 3, cells }.cells.to_vec();
    let partial = grid(&[Some(DIRT), n, n, n, n, n, n, n, Some(WATER)]);
    assert!(recipes.hint(
        GridItems {
            side: 3,
            cells: &partial
        },
        unknown
    ));
    assert!(
        !recipes.hint(
            GridItems {
                side: 3,
                cells: &partial
            },
            |_| true
        ),
        "known"
    );
    let small = [Some(DIRT), n, n, Some(WATER)];
    assert!(
        recipes.hint(
            GridItems {
                side: 2,
                cells: &small
            },
            unknown
        ),
        "three fit in 2×2"
    );
    let stray = grid(&[Some(DIRT), Some(TORCH), n, n, n, n, n, n, n]);
    assert!(!recipes.hint(
        GridItems {
            side: 3,
            cells: &stray
        },
        unknown
    ));
}

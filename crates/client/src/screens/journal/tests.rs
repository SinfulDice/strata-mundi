use super::*;
use std::path::Path;
use strata_core::inventory::{ItemStack, PlayerInventory};
use strata_core::knowledge::ItemKnowledge;
use strata_core::pack::PackSet;
use strata_protocol::{InventoryRequest, ServerMessage};

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

fn parts<'a>(
    inventory: Option<&'a mut ClientInventory>,
    crafting: Option<&'a ClientCrafting>,
    knowledge: &'a ItemKnowledge,
) -> JournalParts<'a> {
    JournalParts {
        inventory,
        crafting,
        knowledge,
        heads: &[],
        places: Vec::new(),
        notes: &[],
    }
}

fn recipe(content: &Content, name: &str) -> RecipeId {
    content.recipes.key(&name.parse().unwrap()).unwrap()
}

#[test]
fn the_book_lists_learnt_recipes_filters_and_fills_the_grid() {
    let content = content();
    let mut crafting = ClientCrafting::default();
    let known: Vec<RecipeId> = content.recipes.starting().collect();
    crafting.receive(ServerMessage::Recipes { known, all: false });
    let planks = content
        .items
        .key(&"strata:oak_planks".parse().unwrap())
        .unwrap();
    let mut player = PlayerInventory::default();
    player.slots.slots[12] = Some(ItemStack::new(planks, 4, &content.items));
    let mut inventory = ClientInventory::default();
    inventory.restore(player);
    let mut state = JournalState::for_grid();
    let mut effects = Vec::new();
    let knowledge = ItemKnowledge::default();
    let mut model = JournalModel::new(
        &mut state,
        parts(Some(&mut inventory), Some(&crafting), &knowledge),
        &content,
        "en",
        &mut effects,
    );
    let all = listed(&model);
    let rows = model.rows("list");
    let chest = content.items.key(&"strata:chest".parse().unwrap()).unwrap();
    let table_item = content
        .items
        .key(&"strata:crafting_table".parse().unwrap())
        .unwrap();
    assert!(
        rows.iter().any(|row| row.item == Some(chest) && row.dim),
        "eight planks needed"
    );
    assert!(
        rows.iter()
            .any(|row| row.item == Some(table_item) && !row.dim)
    );
    assert!(all.contains(&recipe(&content, "strata:torch")));
    assert!(
        !all.contains(&recipe(&content, "strata:barrel")),
        "not learnt"
    );
    model.activate("craftable", 0);
    let craftable = listed(&model);
    let table = recipe(&content, "strata:crafting_table");
    assert!(craftable.contains(&table) && craftable.contains(&recipe(&content, "strata:stick")));
    assert!(
        !craftable.contains(&recipe(&content, "strata:chest")),
        "four planks only"
    );
    model.type_text("search", "crafting");
    assert_eq!(listed(&model), vec![table]);
    assert_eq!(
        model.rows("list")[0].item,
        Some(content.recipes.get(table).unwrap().result)
    );
    model.activate("list", 0);
    assert_eq!(model.items("pattern").iter().flatten().count(), 4);
    assert!(effects_empty(&model), "the first click only selects");
    model.activate("list", 0);
    assert!(popped(&model));
    assert_eq!(
        inventory.take_requests(),
        vec![InventoryRequest::FillRecipe {
            recipe: table,
            all: false
        }]
    );
}

#[test]
fn opened_alone_the_book_only_shows_recipes() {
    let content = content();
    let mut crafting = ClientCrafting::default();
    crafting.receive(ServerMessage::Recipes {
        known: Vec::new(),
        all: true,
    });
    let mut state = JournalState::default();
    let mut effects = Vec::new();
    let knowledge = ItemKnowledge::default();
    let mut model = JournalModel::new(
        &mut state,
        parts(None, Some(&crafting), &knowledge),
        &content,
        "fr",
        &mut effects,
    );
    let recipes = || content.recipes.iter().map(|(_, _, recipe)| recipe);
    let alone = recipes().filter(|r| r.group.is_none()).count();
    let groups: std::collections::HashSet<_> = recipes().filter_map(|r| r.group.as_ref()).collect();
    assert_eq!(
        listed(&model).len(),
        alone + groups.len(),
        "creative knows all; a form takes one line"
    );
    model.activate("list", 0);
    model.activate("list", 0);
    model.activate("fill_all", 0);
    assert!(effects_empty(&model));
    assert_eq!(
        model.tabs("tabs").len(),
        8,
        "recipes, items, bestiary, heads, places, notes, then progress and statistics"
    );
}

/// Recipes listed, by name.
fn listed(model: &JournalModel<'_>) -> Vec<RecipeId> {
    model.state.list.entries.iter().map(|(id, _)| *id).collect()
}

fn effects_empty(model: &JournalModel<'_>) -> bool {
    model.effects.is_empty()
}

fn popped(model: &JournalModel<'_>) -> bool {
    matches!(model.effects[..], [Effect::Pop])
}

#[test]
fn texts_are_composed_by_the_translations() {
    let content = content();
    let mut crafting = ClientCrafting::default();
    crafting.receive(ServerMessage::Recipes {
        known: Vec::new(),
        all: true,
    });
    let mut state = JournalState::default();
    let mut effects = Vec::new();
    let knowledge = ItemKnowledge::default();
    let mut model = JournalModel::new(
        &mut state,
        parts(None, Some(&crafting), &knowledge),
        &content,
        "en",
        &mut effects,
    );
    let chest = recipe(&content, "strata:chest");
    let index = listed(&model).iter().position(|&r| r == chest).unwrap();
    model.scroll("list", index as i32);
    let row = model.rows("list").into_iter().next().unwrap();
    assert_eq!(
        row.detail, "Needs a crafting table",
        "the inventory's grid is 2×2"
    );
    let first = model.state.scroll;
    model.activate("list", index - first);
    assert_eq!(model.text("detail").unwrap(), "8 × any planks");
    let torch = recipe(&content, "strata:torch");
    let index = listed(&model).iter().position(|&r| r == torch).unwrap();
    model.state.selected = Some(torch);
    assert_eq!(
        model.text("detail").unwrap(),
        "1 × coal or charcoal, 1 × Stick"
    );
    assert!(index < listed(&model).len());
}

#[test]
fn the_items_section_lists_what_is_studied_with_its_statistics() {
    let content = content();
    let sword = content
        .items
        .key(&"strata:iron_sword".parse().unwrap())
        .unwrap();
    let mut knowledge = ItemKnowledge::default();
    let hidden = content.item_tooltip(sword, "en", knowledge.stats_known(sword));
    assert!(hidden.contains("Statistics unknown"), "{hidden}");
    knowledge.studied.insert(sword);
    let mut state = JournalState::default();
    let mut effects = Vec::new();
    let mut model = JournalModel::new(
        &mut state,
        parts(None, None, &knowledge),
        &content,
        "en",
        &mut effects,
    );
    model.activate("tabs", 1);
    assert!(model.shown("studied_section") && !model.shown("recipes_section"));
    let rows = model.rows("studied");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].item, Some(sword));
    model.activate("studied", 0);
    let detail = model.text("studied_detail").unwrap();
    assert!(!detail.contains("Statistics unknown") && detail.contains("Iron Sword"));
    model.activate("tabs", 4);
    assert_eq!(model.text("places_note").unwrap(), "No place written down.");
}

#[test]
fn places_tell_how_far_the_landmarks_are() {
    let landmarks = [strata_protocol::Landmark {
        kind: "strata:spawn".parse().unwrap(),
        position: [30.0, 64.0, 40.0],
    }];
    let places = Place::all(&landmarks, glam::DVec3::new(0.0, 80.0, 0.0));
    assert_eq!(places[0].distance, 50.0);
}

#[test]
fn notes_read_show_whole_with_their_signature_and_open_on_the_last_one() {
    let content = content();
    let id = |name: &str| -> Identifier { name.parse().unwrap() };
    let notes = [id("strata:camp_arrival"), id("strata:camp_note")];
    let knowledge = ItemKnowledge::default();
    let mut state = JournalState::at_note(id("strata:camp_note"), &notes);
    let mut effects = Vec::new();
    let mut journal = parts(None, None, &knowledge);
    journal.notes = &notes;
    let mut model = JournalModel::new(&mut state, journal, &content, "en", &mut effects);
    assert!(model.shown("notes_section") && !model.shown("recipes_section"));
    let rows = model.rows("notes");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].title, "In your hand");
    let leaf = content.items.key(&id("strata:leaf_note")).unwrap();
    assert_eq!(
        (rows[1].item, rows[1].title.as_str()),
        (Some(leaf), "Leaf Note")
    );
    assert_eq!(model.selected("notes"), Some(1));
    let text = model.text("note_text").unwrap();
    assert!(
        text.contains("[LORE TO WRITE]") && text.contains("snake"),
        "{text}"
    );
    model.activate("notes", 0);
    assert!(!model.text("note_text").unwrap().contains("snake"));
    model.activate("tabs", 7);
    model.activate("tabs", 6);
    assert_eq!(effects.len(), 3, "the statistics, then the progress tree");
    let last = effects.last();
    assert!(matches!(last, Some(Effect::Push(Menu::Advancements(_)))));
}

#[test]
fn the_collection_tells_the_heads_found_from_those_missing() {
    let content = content();
    let wolf = content.heads.iter().find(|h| h.name.name() == "wolf_head");
    let found = [wolf.unwrap().name.clone()];
    let all = content.heads.len();
    let knowledge = ItemKnowledge::default();
    let (mut state, mut effects) = (JournalState::default(), Vec::new());
    let known = JournalParts {
        heads: &found,
        ..parts(None, None, &knowledge)
    };
    let mut model = JournalModel::new(&mut state, known, &content, "en", &mut effects);
    model.activate("tabs", 3);
    assert!(model.shown("heads_section"));
    let rows = model.rows("heads");
    assert_eq!(rows[0].title, "Wolf Head");
    assert!(rows[1..].iter().all(|row| row.dim && row.item.is_none()));
    assert_eq!(model.tooltip("heads", 1), None, "its name stays unknown");
    let note = model.text("heads_note").unwrap();
    assert!(note.starts_with(&format!("1 head out of {all}")), "{note}");
    model.scroll("heads", 1000);
    assert_eq!(model.rows("heads").len(), HEAD_ROWS);
    drop(model);
    // In creative mode, all is known.
    let everything = ItemKnowledge {
        all: true,
        ..ItemKnowledge::default()
    };
    let parts = parts(None, None, &everything);
    let model = JournalModel::new(&mut state, parts, &content, "en", &mut effects);
    assert!(model.rows("heads").iter().all(|row| row.item.is_some()));
}

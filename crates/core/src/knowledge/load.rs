//! Reading `knowledge.ron` (uses before an item is understood, what a study table
//! destroys) and `recipe_pages/<item>.ron` (the recipes a page teaches).

use super::KnowledgeRules;
use crate::content::{Item, ItemId, ItemTags, RecipeId, Registry};
use crate::crafting::Recipes;
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced, last_file};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Knowledge", deny_unknown_fields)]
struct KnowledgeDef {
    uses_to_learn: u16,
    #[serde(default)]
    item_uses: BTreeMap<Identifier, u16>,
    worn_ticks_per_use: u32,
    /// A tag of the items a study table destroys.
    #[serde(default)]
    consumed_by_study: Option<Identifier>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "RecipePage", deny_unknown_fields)]
struct RecipePageDef {
    recipes: Vec<Identifier>,
}

/// What `knowledge.ron` and `recipe_pages/` read from the packs.
pub(crate) struct KnowledgeSources<'a> {
    pub items: &'a Registry<ItemId, Item>,
    pub tags: &'a ItemTags,
    pub recipes: &'a Recipes,
}

pub(crate) fn load_knowledge(
    packs: &PackSet,
    known: &KnowledgeSources<'_>,
    errors: &mut Vec<PackError>,
) -> KnowledgeRules {
    let mut rules = KnowledgeRules::default();
    if let Some((def, path)) = last_file::<KnowledgeDef>(packs, "knowledge.ron", errors) {
        rules.uses_to_learn = def.uses_to_learn.max(1);
        rules.worn_ticks_per_use = def.worn_ticks_per_use.max(20);
        for (id, uses) in def.item_uses {
            let Some(item) = known.items.key(&id) else {
                errors.push(unknown(&path, "item", &id));
                continue;
            };
            if !known.items.get(item).is_some_and(Item::has_hidden_stats) {
                let message = format!("`{id}` hides no statistics: its uses count for nothing");
                errors.push(PackError::invalid(&path, message));
            }
            rules.item_uses.insert(item, uses.max(1));
        }
        if let Some(tag) = def.consumed_by_study {
            match known.tags.get(&tag) {
                Some(items) => rules.consumed_by_study = items.iter().copied().collect(),
                None => errors.push(unknown(&path, "tag", &tag)),
            }
        }
    }
    rules.pages = load_pages(packs, known, errors);
    rules
}

fn load_pages(
    packs: &PackSet,
    known: &KnowledgeSources<'_>,
    errors: &mut Vec<PackError>,
) -> BTreeMap<ItemId, Vec<RecipeId>> {
    let mut pages = BTreeMap::new();
    for (id, Sourced { value, source }) in packs.layered::<RecipePageDef>("recipe_pages", errors) {
        let Some(item) = known.items.key(&id) else {
            errors.push(unknown(&source, "item", &id));
            continue;
        };
        let mut recipes = BTreeSet::new();
        for recipe in &value.recipes {
            match known.recipes.key(recipe) {
                Some(key) => {
                    recipes.insert(key);
                }
                None => errors.push(unknown(&source, "recipe", recipe)),
            }
        }
        if recipes.is_empty() {
            errors.push(PackError::invalid(
                &source,
                "a page teaches a recipe at least",
            ));
            continue;
        }
        pages.insert(item, recipes.into_iter().collect());
    }
    pages
}

fn unknown(path: &Path, what: &str, id: &Identifier) -> PackError {
    PackError::invalid(path, format!("unknown {what} `{id}`"))
}

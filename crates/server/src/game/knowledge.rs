//! What the player knows of items: uses counted on the server (never sent), an item
//! understood once used `uses_needed` times, worn long enough or its set bonus reached;
//! only then is the client told (`ServerMessage::Studied`). Recipe pages teach recipes.

use super::Game;
use crate::save::SavedStudies;
use std::collections::BTreeSet;
use strata_core::content::{EquipSlot, ItemId, ItemKind, RecipeId};
use strata_core::inventory::{OFFHAND, clear_empty, worn_slots};
use strata_core::knowledge::Studies;
use strata_protocol::ServerMessage;
use strata_protocol::commands::Feedback;

/// The studies of a player not there (none).
static NO_STUDIES: Studies = Studies {
    studied: BTreeSet::new(),
    uses: std::collections::BTreeMap::new(),
};

/// Ticks between two looks at the set bonuses reached.
const SET_CHECK_TICKS: u64 = 20;

impl Game {
    /// Every item's statistics show (creative, or the world does not hide them).
    pub fn all_stats_known(&self) -> bool {
        !self.discovery().stats
    }

    pub fn studies(&self) -> &Studies {
        self.ecs.studies.get(self.player).unwrap_or(&NO_STUDIES)
    }

    /// The studies as saved; items of packs gone are kept aside to be saved again.
    pub fn restore_studies(&mut self, saved: SavedStudies) {
        let items = self.rules.items();
        let mut studies = Studies::default();
        let mut gone = SavedStudies::default();
        for id in saved.studied {
            match items.key(&id) {
                Some(item) => {
                    studies.studied.insert(item);
                }
                None => gone.studied.push(id),
            }
        }
        for (id, uses) in saved.uses {
            match items.key(&id) {
                Some(item) => {
                    studies.uses.insert(item, uses);
                }
                None => {
                    gone.uses.insert(id, uses);
                }
            }
        }
        self.unknown_studies = gone;
        self.ecs.studies.insert(self.player, studies);
        self.studies_changed();
    }

    /// The studies to save, by identifier.
    pub fn saved_studies(&self) -> SavedStudies {
        let items = self.rules.items();
        let studies = self.studies();
        let mut saved = self.unknown_studies.clone();
        let names = (studies.studied.iter()).filter_map(|&item| items.identifier(item).cloned());
        saved.studied.extend(names);
        for (&item, &uses) in &studies.uses {
            if let Some(id) = items.identifier(item) {
                saved.uses.insert(id.clone(), uses);
            }
        }
        saved
    }

    pub(super) fn studies_changed(&mut self) {
        let studied = self.studies().studied.iter().copied().collect();
        self.messages.push(ServerMessage::Studied(studied));
    }

    /// The translation key of an item's name (a block's item has the block's).
    pub(super) fn item_key(&self, item: ItemId) -> String {
        let items = self.rules.items();
        let kind = match items.get(item).map(|entry| entry.kind) {
            Some(ItemKind::Block(_)) => "block",
            _ => "item",
        };
        (items.identifier(item)).map_or_else(String::new, |id| id.translation_key(kind))
    }

    /// Items newly understood: the client gets the new list and a notice naming them.
    fn tell_studied(&mut self, items: &[ItemId], key: &str) {
        if items.is_empty() {
            return;
        }
        self.studies_changed();
        let names: Vec<String> = items.iter().map(|&item| self.item_key(item)).collect();
        let notice = Feedback::ok(key, &[("names", names.join("\n"))]);
        self.messages.push(ServerMessage::Notice(notice));
    }

    /// Learns `item` at once (study table); `true` when it was not known.
    pub(super) fn study_item(&mut self, item: ItemId) -> bool {
        if self.all_stats_known() {
            return false;
        }
        (self.ecs.studies.get_mut(self.player)).is_some_and(|studies| studies.study(item))
    }

    /// One use of each of `items`; those it makes understood are told.
    pub(super) fn count_uses(&mut self, items: impl IntoIterator<Item = ItemId>) {
        if self.all_stats_known() {
            return;
        }
        let rules = std::sync::Arc::clone(&self.rules.knowledge);
        let Some(studies) = self.ecs.studies.get_mut(self.player) else {
            return;
        };
        let items_rules = self.rules.items();
        let learnt: Vec<ItemId> = (items.into_iter())
            .filter(|&item| items_rules.get(item).is_some_and(|i| i.has_hidden_stats()))
            .filter(|&item| studies.count_use(item, &rules))
            .collect();
        self.tell_studied(&learnt, "knowledge-studied");
    }

    /// The item in hand was used (a block mined, a blow).
    pub(super) fn count_held_use(&mut self) {
        let held = self.held_stack().map(|stack| stack.item);
        self.count_uses(held);
    }

    /// Each tick: worn pieces count a use now and then, and a set whose bonus is reached
    /// reveals its pieces worn (the effect showed itself).
    pub(super) fn knowledge_tick(&mut self) {
        if self.all_stats_known() {
            return;
        }
        let per_use = u64::from(self.rules.knowledge.worn_ticks_per_use.max(1));
        if self.tick.is_multiple_of(per_use) {
            let worn = self.worn_items();
            self.count_uses(worn);
            self.study_companion_gear();
        }
        if self.tick.is_multiple_of(SET_CHECK_TICKS) {
            self.study_set_bonuses();
        }
    }

    /// Armour and accessories worn, not broken: in their slots, or a piece held in the
    /// off hand (neither a torch nor the head of a creature is « worn » there).
    pub(super) fn worn_items(&self) -> BTreeSet<ItemId> {
        let Some(inventory) = self.ecs.inventories.get(self.player) else {
            return BTreeSet::new();
        };
        let items = self.rules.items();
        let piece = |item: ItemId| {
            (items.get(item)).is_some_and(|i| i.equip.is_some_and(|slot| slot != EquipSlot::Back))
        };
        let heads = &self.rules.husbandry.heads;
        let in_hand =
            (inventory.slots.get(OFFHAND)).filter(|stack| heads.of_item(stack.item).is_none());
        (worn_slots().filter_map(|slot| inventory.slots.get(slot)))
            .chain(in_hand)
            .filter(|stack| !stack.is_broken() && piece(stack.item))
            .map(|stack| stack.item)
            .collect()
    }

    fn study_set_bonuses(&mut self) {
        let equipment = self.equipment();
        let worn = self.worn_items();
        let reached = (equipment.stats.sets.iter()).filter(|progress| progress.bonus.is_some());
        let pieces: BTreeSet<ItemId> = reached
            .filter_map(|progress| self.rules.worn.sets.get(progress.set))
            .flat_map(|set| set.pieces.iter().copied())
            .filter(|item| worn.contains(item))
            .collect();
        let Some(studies) = self.ecs.studies.get_mut(self.player) else {
            return;
        };
        let learnt: Vec<ItemId> = (pieces.into_iter())
            .filter(|&item| studies.study(item))
            .collect();
        self.tell_studied(&learnt, "knowledge-studied");
    }

    /// Recipes learnt at once (a page, a study table); returns those new. While every
    /// recipe counts as known, none is new but the progress tree counts them as learnt.
    pub(super) fn learn_recipes(&mut self, recipes: &[RecipeId]) -> Vec<RecipeId> {
        if self.all_recipes_known() {
            for &recipe in recipes {
                self.progress(strata_core::advancement::Event::LearnedRecipe(recipe));
            }
            return Vec::new();
        }
        let new = self.insert_recipes(recipes);
        for &recipe in &new {
            self.progress(strata_core::advancement::Event::LearnedRecipe(recipe));
        }
        new
    }

    /// Adds `recipes` and those learnt with them; returns those of `recipes` that are new.
    pub(super) fn insert_recipes(&mut self, recipes: &[RecipeId]) -> Vec<RecipeId> {
        let Some(known) = self.ecs.recipes.get_mut(self.player) else {
            return Vec::new();
        };
        let new: Vec<RecipeId> = (recipes.iter())
            .copied()
            .filter(|&recipe| known.insert(recipe))
            .collect();
        let groups = new.iter().flat_map(|&r| self.rules.recipes.learnt_with(r));
        known.extend(groups);
        if !new.is_empty() {
            self.recipes_changed();
        }
        new
    }

    /// Every recipe and every item's statistics at once (`/know all`), without a notice
    /// or an advancement for each: nothing was learnt by playing. Returns how many
    /// recipes and items are new.
    pub fn know_everything(&mut self) -> (usize, usize) {
        let recipes = self.ecs.recipes.get_mut(self.player).map_or(0, |known| {
            let before = known.len();
            known.extend(self.rules.recipes.iter().map(|(id, _, _)| id));
            known.len() - before
        });
        let hiding = (self.rules.items().iter())
            .filter(|(_, _, item)| item.has_hidden_stats())
            .map(|(id, _, _)| id);
        let items = self.ecs.studies.get_mut(self.player).map_or(0, |studies| {
            hiding.filter(|&item| studies.study(item)).count()
        });
        self.recipes_changed();
        self.studies_changed();
        (recipes, items)
    }

    /// The names of what `recipes` make, as translation keys, one per line.
    pub(super) fn recipe_names(&self, recipes: &[RecipeId]) -> String {
        let made: BTreeSet<ItemId> = (recipes.iter())
            .filter_map(|&recipe| self.rules.recipes.get(recipe))
            .map(|recipe| recipe.result)
            .collect();
        let names: Vec<String> = made.into_iter().map(|item| self.item_key(item)).collect();
        names.join("\n")
    }

    /// The page in `slot` (the hand or the off hand) is read: its recipes not known yet
    /// go in the journal and the page is used up. A page with nothing new stays, and so
    /// does every page while all recipes are known.
    pub(super) fn read_page(&mut self, slot: u16) {
        let slot = usize::from(slot);
        if slot != self.selected() && slot != OFFHAND {
            return;
        }
        let held = (self.ecs.inventories.get(self.player))
            .and_then(|inventory| inventory.slots.get(slot))
            .map(|stack| stack.item);
        let knowledge = std::sync::Arc::clone(&self.rules.knowledge);
        let Some(recipes) = held.and_then(|item| knowledge.page(item)) else {
            return;
        };
        let new = self.learn_recipes(recipes);
        if new.is_empty() {
            let notice = Feedback::ok("knowledge-page-known", &[]);
            self.messages.push(ServerMessage::Notice(notice));
            return;
        }
        self.with_inventory(|inventory, _| {
            if let Some(stack_slot) = inventory.slots.slots.get_mut(slot) {
                stack_slot.as_mut().and_then(|stack| stack.take(1));
                clear_empty(stack_slot);
            }
        });
        let names = self.recipe_names(&new);
        let notice = Feedback::ok("knowledge-page-learned", &[("names", names)]);
        self.messages.push(ServerMessage::Notice(notice));
    }
}

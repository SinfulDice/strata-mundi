//! Rewards of the advancements made. Their recipes are never lost: worlds older than a
//! reward learn it at loading, and a world without the progress tree still learns them,
//! by a progress of its own that is neither shown nor saved.

use super::Game;
use std::collections::BTreeSet;
use std::sync::Arc;
use strata_core::advancement::{AdvancementId, Advancements, Event, ProgressState, Reward};
use strata_core::content::RecipeId;
use strata_core::inventory::ItemStack;
use strata_protocol::commands::Feedback;
use strata_protocol::{GameMode, ServerMessage};

impl Game {
    /// Creative and spectators meet nothing, with or without the tree.
    fn meets_criteria(&self) -> bool {
        matches!(self.mode(), GameMode::Survival | GameMode::Adventure)
    }

    /// Survival and adventure, in a world with the tree: advancements are made and told.
    pub fn records_progress(&self) -> bool {
        self.advancements_on && self.meets_criteria()
    }

    /// The progress events go to: the tree's, or without it the one of its recipes only.
    pub(super) fn followed(&self) -> Option<&ProgressState> {
        let state = if self.advancements_on {
            &self.progress
        } else {
            &self.recipe_progress
        };
        self.meets_criteria().then_some(state)
    }

    /// Shows `event` to the advancements waiting for it.
    pub(super) fn progress(&mut self, event: Event<'_>) {
        if self.followed().is_none() {
            return;
        }
        let advancements = Arc::clone(&self.rules.advancements);
        if self.advancements_on {
            let made = advancements.record(&mut self.progress, &event);
            self.made(&advancements, &made);
        } else {
            let made = advancements.record(&mut self.recipe_progress, &event);
            self.teach_rewards(&advancements, &made);
        }
    }

    /// Without the tree, only the advancements with recipes still to teach are followed:
    /// nothing has to be saved, what is known tells how far the player went.
    pub(super) fn follow_recipes(&mut self) {
        let known: BTreeSet<RecipeId> = self.known_recipes().into_iter().collect();
        let mut state = ProgressState::default();
        for (key, entry) in self.rules.advancements.list.iter().enumerate() {
            if entry.reward.recipes.iter().all(|r| known.contains(r)) {
                state.done.insert(key);
            }
        }
        state.done.extend(&self.progress.done);
        self.recipe_progress = state;
    }

    /// The recipes of every advancement already made, without a word: the packs may have
    /// added them since.
    pub(super) fn relearn_rewards(&mut self) {
        let advancements = Arc::clone(&self.rules.advancements);
        let recipes: Vec<RecipeId> = (self.progress.done.iter())
            .filter_map(|&a| advancements.get(a))
            .flat_map(|entry| entry.reward.recipes.iter().copied())
            .collect();
        self.insert_recipes(&recipes);
    }

    /// Rewards and toasts of the advancements just made. Rewarded items may meet other
    /// criteria at once: the inventory is looked at again (each advancement is made
    /// once, so this ends).
    pub(super) fn made(&mut self, advancements: &Advancements, made: &[AdvancementId]) {
        let mut gave_items = false;
        for entry in made.iter().filter_map(|&a| advancements.get(a)) {
            self.give_reward(&entry.reward);
            gave_items |= !entry.reward.items.is_empty();
            self.messages
                .push(ServerMessage::AdvancementMade(entry.id.clone()));
        }
        self.teach_rewards(advancements, made);
        if gave_items {
            self.inventory_progress();
        }
        if !made.is_empty() {
            self.send_progress();
        }
    }

    /// Items and experience.
    fn give_reward(&mut self, reward: &Reward) {
        for &(item, count) in &reward.items {
            let stack = ItemStack::new(item, count, &self.rules);
            let left = self.give(stack);
            self.throw_all(left);
        }
        if reward.experience > 0 {
            self.grant_xp(self.player, reward.experience);
        }
    }

    /// The recipes of the advancements in `made`, told together. They are learnt even
    /// while every recipe counts as known, for when the option comes back.
    fn teach_rewards(&mut self, advancements: &Advancements, made: &[AdvancementId]) {
        let recipes: Vec<RecipeId> = (made.iter())
            .filter_map(|&a| advancements.get(a))
            .flat_map(|entry| entry.reward.recipes.iter().copied())
            .collect();
        let new = self.insert_recipes(&recipes);
        if !new.is_empty() && !self.all_recipes_known() {
            let names = self.recipe_names(&new);
            let notice = Feedback::ok("knowledge-page-learned", &[("names", names)]);
            self.messages.push(ServerMessage::Notice(notice));
        }
        for recipe in new {
            self.progress(Event::TaughtRecipe(recipe));
        }
    }
}

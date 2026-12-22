//! The progress tree on the server: events are recorded where they happen (a craft, a
//! block placed, a note read); what the player holds and wears is looked at only when
//! the inventory changed, where they stand and what they count once a second, and each
//! only while an advancement still waits for it.

use super::Game;
use crate::loader::ColumnLoader;
use std::collections::BTreeSet;
use std::sync::Arc;
use strata_core::advancement::{
    AdvancementId, Advancements, Event, ProgressState, Reward, SavedProgress, Trigger,
};
use strata_core::bag::BagContents;
use strata_core::content::ItemId;
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::inventory::ItemStack;
use strata_core::survival::engine;
use strata_protocol::{GameMode, ProgressView, ServerMessage};

/// An event about a block family's item (placed, mined).
type FamilyEvent = fn(ItemId) -> Event<'static>;

/// Ticks between two looks at the place, level, statistics and set bonuses.
const CHECK_TICKS: u64 = 20;

impl Game {
    /// World option: the progress tree is recorded (else nothing is made, nor told).
    pub fn set_advancements(&mut self, on: bool) {
        if self.advancements_on != on {
            self.advancements_on = on;
            self.resume_progress();
        }
    }

    /// The mode or the world option changed: what was met while not recording counts
    /// once recording again, and the client learns whether it records.
    pub(super) fn resume_progress(&mut self) {
        if self.records_progress() {
            let advancements = Arc::clone(&self.rules.advancements);
            let made = advancements.settle_all(&mut self.progress);
            self.made(&advancements, &made);
            self.inventory_progress();
        }
        self.send_progress();
    }

    /// Survival and adventure only: creative and spectators make nothing.
    pub fn records_progress(&self) -> bool {
        self.advancements_on && matches!(self.mode(), GameMode::Survival | GameMode::Adventure)
    }

    #[cfg(test)]
    pub fn progress_state(&self) -> &ProgressState {
        &self.progress
    }

    /// The progress as saved; advancements complete with their parent made are made
    /// now (the packs changed since).
    pub fn restore_progress(&mut self, saved: SavedProgress) {
        let advancements = Arc::clone(&self.rules.advancements);
        // A new revision, else the client could keep the progress it had before.
        let revision = self.progress.revision + 1;
        self.progress = ProgressState::from_saved(saved, &advancements);
        self.progress.revision = revision;
        if self.records_progress() {
            let made = advancements.settle_all(&mut self.progress);
            self.made(&advancements, &made);
            self.catch_up_with_statistics();
        }
        self.send_progress();
    }

    /// What the statistics say was crafted, placed and mined counts once at loading:
    /// worlds older than the progress tree (or advancements a pack added since) do not
    /// ask for it all again.
    fn catch_up_with_statistics(&mut self) {
        let kinds = |game: &Self, stat: &'static str| -> Vec<Identifier> {
            (game.stats.per_kind.get(&engine(stat)))
                .map(|counts| counts.keys().cloned().collect())
                .unwrap_or_default()
        };
        if self.listens(Trigger::Craft) {
            for name in kinds(self, "crafted") {
                if let Some(item) = self.rules.items().key(&name) {
                    self.progress(Event::Crafted(item));
                }
            }
        }
        let families: [(&'static str, Trigger, FamilyEvent); 2] = [
            ("placed", Trigger::Place, Event::Placed),
            ("mined", Trigger::Mine, Event::Mined),
        ];
        for (stat, trigger, event) in families {
            if !self.listens(trigger) {
                continue;
            }
            for name in kinds(self, stat) {
                if let Some(item) = self.rules.family_item(&name) {
                    self.progress(event(item));
                }
            }
        }
    }

    pub fn saved_progress(&self) -> SavedProgress {
        self.progress.to_saved(&self.rules.advancements)
    }

    /// Shows `event` to the advancements waiting for it.
    pub(super) fn progress(&mut self, event: Event<'_>) {
        if !self.records_progress() {
            return;
        }
        let advancements = Arc::clone(&self.rules.advancements);
        let made = advancements.record(&mut self.progress, &event);
        self.made(&advancements, &made);
    }

    fn listens(&self, trigger: Trigger) -> bool {
        self.records_progress() && self.rules.advancements.listens(trigger, &self.progress)
    }

    /// The inventory changed: what is held and worn now.
    pub(super) fn inventory_progress(&mut self) {
        if self.listens(Trigger::Obtain) {
            let held = self.held_items();
            self.progress(Event::Holding(&held));
        }
        if self.listens(Trigger::Wear) {
            let worn = self.worn_items();
            self.progress(Event::Wearing(&worn));
        }
    }

    /// Every item in the inventory, and in the bags it carries (a pouch picks up ores).
    fn held_items(&self) -> BTreeSet<ItemId> {
        let mut held = BTreeSet::new();
        let Some(inventory) = self.ecs.inventories.get(self.player) else {
            return held;
        };
        for stack in inventory.slots.slots.iter().flatten() {
            held.insert(stack.item);
            if let Some(bag) = self.rules.bags.get(stack.item) {
                let contents = BagContents::read(&stack.data, &bag.layout).0;
                held.extend(contents.storage.slots.iter().flatten().map(|s| s.item));
            }
        }
        held
    }

    /// Once a second: height, biome, dimension, level, statistics and set bonuses, each
    /// only while an advancement waits for it.
    pub(super) fn progress_tick(&mut self, loader: &ColumnLoader) {
        if !self.tick.is_multiple_of(CHECK_TICKS) || !self.records_progress() {
            return;
        }
        if let Some(position) = self.player_body().map(|body| body.position) {
            let feet = BlockPos::new(
                position.x.floor() as i32,
                position.y.floor() as i32,
                position.z.floor() as i32,
            );
            if self.listens(Trigger::Height) {
                self.progress(Event::Height(feet.y));
            }
            let biome = loader
                .biome(feet)
                .and_then(|b| self.biomes.get(usize::from(b.0)));
            if let Some(biome) = biome.cloned().filter(|_| self.listens(Trigger::Biome)) {
                self.progress(Event::Biome(&biome));
            }
        }
        if let Some(dimension) = self
            .dimension
            .clone()
            .filter(|_| self.listens(Trigger::Dimension))
        {
            self.progress(Event::Dimension(&dimension));
        }
        if self.listens(Trigger::Level) {
            self.progress(Event::Level(self.experience_view().level));
        }
        if self.listens(Trigger::Statistic) {
            let advancements = Arc::clone(&self.rules.advancements);
            let made = advancements.record(&mut self.progress, &Event::Statistics(&self.stats));
            self.made(&advancements, &made);
        }
        let bonus = || {
            self.equipment()
                .stats
                .sets
                .iter()
                .any(|set| set.bonus.is_some())
        };
        if self.listens(Trigger::SetBonus) && bonus() {
            self.progress(Event::SetBonus);
        }
        self.send_progress();
    }

    /// Rewards and toasts of the advancements just made. Rewarded items may meet other
    /// criteria at once: the inventory is looked at again (each advancement is made
    /// once, so this ends).
    fn made(&mut self, advancements: &Advancements, made: &[AdvancementId]) {
        let mut gave_items = false;
        for entry in made.iter().filter_map(|&a| advancements.get(a)) {
            self.give_reward(&entry.reward);
            gave_items |= !entry.reward.items.is_empty();
            self.messages
                .push(ServerMessage::AdvancementMade(entry.id.clone()));
        }
        if gave_items {
            self.inventory_progress();
        }
        if !made.is_empty() {
            self.send_progress();
        }
    }

    fn give_reward(&mut self, reward: &Reward) {
        for &(item, count) in &reward.items {
            let stack = ItemStack::new(item, count, &self.rules);
            let left = self.give(stack);
            self.throw_all(left);
        }
        if reward.experience > 0 {
            self.grant_xp(self.player, reward.experience);
        }
        if !reward.recipes.is_empty() {
            self.learn_recipes(&reward.recipes);
        }
    }

    /// Sends the progress if it changed since the client last had it.
    pub(super) fn send_progress(&mut self) {
        let now = (self.progress.revision, self.records_progress());
        if self.progress_sent == Some(now) {
            return;
        }
        self.progress_sent = Some(now);
        let advancements = &self.rules.advancements;
        let name = |&a: &AdvancementId| advancements.get(a).map(|entry| entry.id.clone());
        let view = ProgressView {
            recording: now.1,
            done: self.progress.done.iter().filter_map(name).collect(),
            met: (0..advancements.list.len())
                .filter_map(|a| {
                    let met = self.progress.met_count(a);
                    (met > 0).then(|| Some((name(&a)?, u8::try_from(met).ok()?)))
                })
                .flatten()
                .collect(),
        };
        self.messages.push(ServerMessage::Progress(Box::new(view)));
    }
}

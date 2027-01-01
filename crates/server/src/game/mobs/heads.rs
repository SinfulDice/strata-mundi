//! Heads of creatures: who leaves one, who passes for one of them by wearing it, and the
//! collection of those found.

use super::Game;
use crate::ecs::Entity;
use std::sync::Arc;
use strata_core::advancement::Event;
use strata_core::id::Identifier;
use strata_core::inventory::{ARMOR, ItemStack};

impl Game {
    /// The player's blow lands with a weapon that takes heads (`beheading`, in percent).
    pub(in crate::game) fn aim_at_neck(&mut self, entity: Entity, beheading: f32) {
        if let Some(mob) = self.ecs.mobs.get_mut(entity) {
            mob.beheading = f64::from(beheading) / 100.0;
        }
    }

    /// The head a dying creature leaves, maybe. However it dies, so that farms give some,
    /// but never from a young one, nor from one someone tamed, nor from the sun alone.
    pub(super) fn severed_head(&self, entity: Entity) -> Option<ItemStack> {
        let chance = self.head_chance(entity);
        if chance <= 0.0 || f64::from(self.chance(entity, 27).range((0.0, 1.0))) >= chance {
            return None;
        }
        let kind = self.ecs.mobs.get(entity)?.kind;
        let head = self.rules.husbandry.heads.of_species(kind)?;
        Some(ItemStack::new(head.item, 1, &self.rules))
    }

    pub(super) fn head_chance(&self, entity: Entity) -> f64 {
        let Some(mob) = self.ecs.mobs.get(entity) else {
            return 0.0;
        };
        let tamed = mob.rearing.tame || mob.owner().is_some();
        let spared = tamed || mob.rearing.is_young() || self.is_scorched(mob);
        let head = self.rules.husbandry.heads.of_species(mob.kind);
        let Some(head) = head.filter(|head| !spared && head.chance > 0.0) else {
            return 0.0;
        };
        // Only the blow that kills counts.
        let killed = mob.struck == Some(self.tick);
        head.chance + if killed { mob.beheading } else { 0.0 }
    }

    /// The share of the usual distance at which `watcher` notices `entity` under the head
    /// it wears: less than 1 when it is that of the watcher's kind, on the real slot of
    /// the helmet (what is only shown never counts).
    pub(in crate::game) fn unmasked(&self, watcher: Entity, entity: Entity) -> f64 {
        let worn = || {
            let inventory = self.ecs.inventories.get(entity)?;
            let helmet = inventory.slots.get(ARMOR.start)?;
            let head = self.rules.husbandry.heads.of_item(helmet.item)?;
            let fooled = self.ecs.mobs.get(watcher)?.kind == head.species;
            fooled.then_some(1.0 - head.disguise)
        };
        worn().unwrap_or(1.0)
    }

    /// The heads held join the collection, whether the world records progress or not;
    /// creative gives them all, so it does not count.
    pub(in crate::game) fn collect_heads(&mut self) {
        let Some(inventory) =
            (self.ecs.inventories.get(self.player)).filter(|_| !self.is_creative())
        else {
            return;
        };
        let heads = &self.rules.husbandry.heads;
        let found: Vec<Identifier> = (inventory.slots.slots.iter().flatten())
            .filter_map(|stack| Some(&heads.of_item(stack.item)?.name))
            .filter(|name| !self.progress.heads.contains(name))
            .cloned()
            .collect();
        if found.is_empty() {
            return;
        }
        self.progress.heads.extend(found);
        self.progress.revision += 1;
        self.count_heads();
        self.send_progress();
    }

    /// How far the collection goes, those of packs now gone aside.
    pub(in crate::game) fn count_heads(&mut self) {
        let heads = Arc::clone(&self.rules.husbandry.heads);
        let found = heads
            .iter()
            .filter(|head| self.progress.heads.contains(&head.name))
            .count();
        let all = heads.len();
        self.progress(Event::Heads { found, all });
    }
}

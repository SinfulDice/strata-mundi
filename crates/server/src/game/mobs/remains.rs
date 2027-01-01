//! What a creature leaves behind, however it died: the tables of the packs decide.

use super::Game;
use crate::ecs::Entity;
use strata_core::content::LootContext;
use strata_core::inventory::ItemStack;

impl Game {
    /// Before it is removed.
    pub(super) fn remains_of(&self, entity: Entity) -> Vec<ItemStack> {
        let Some(mob) = self.ecs.mobs.get(entity) else {
            return Vec::new();
        };
        let helmet = (mob.helmet).map(|item| ItemStack::new(item, 1, &self.rules));
        let Some(table) = self.rules.husbandry.loot(mob.kind) else {
            return helmet.into_iter().collect();
        };
        let rearing = &mob.rearing;
        let coat = (self
            .livestock_of(entity)
            .and_then(|kind| kind.coat.as_ref()))
        .zip(rearing.coat.filter(|_| !rearing.shorn))
        .and_then(|(coat, color)| coat.get(color));
        let context = LootContext {
            coat: coat.map(|color| color.gives),
            young: rearing.is_young(),
            on_fire: self.is_burning(entity),
            scorched: self.is_scorched(mob),
            ..LootContext::default()
        };
        let drops = table.roll(&context, &mut self.chance(entity, 10));
        (drops.into_iter())
            .map(|(item, count)| ItemStack::new(item, count, &self.rules))
            .chain(helmet)
            .collect()
    }
}

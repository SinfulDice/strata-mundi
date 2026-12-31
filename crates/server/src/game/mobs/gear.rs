//! What its equipment does for a creature (`strata_core::companion_gear`), and what its
//! owner found out about it.

use super::{Game, Tack};
use crate::ecs::{Entity, Rearing};
use crate::save::SavedMob;
use strata_core::companion_gear::{CreatureStat, Deed, GearBonus};
use strata_core::content::{EntityTypeId, ItemId, MobDef, Movement};
#[cfg(feature = "bench")]
use strata_core::{id::Identifier, inventory::ItemStack};
use strata_protocol::{CompanionSheet, MountSheet, ServerMessage};

/// The bit of `Rearing::known` that tells of a deed.
pub(in crate::game) fn known_deed(deed: Deed) -> u8 {
    match deed {
        Deed::Strikes => Rearing::STRIKES,
        Deed::Heals => Rearing::HEALS,
        Deed::Taunts => Rearing::TAUNTS,
        Deed::Fetches => Rearing::FETCHES,
        Deed::Shines => Rearing::SHINES,
    }
}

impl Game {
    pub(super) fn bonus_of(&self, tack: &Tack) -> GearBonus {
        let worn = tack.worn.slots.iter().flatten();
        GearBonus::of(worn, &self.rules.husbandry.harnesses, &self.rules.upgrades)
    }

    /// What it wears changed: more room for health does not heal.
    pub(super) fn refit(&mut self, entity: Entity) {
        let bonus = (self.ecs.mobs.get(entity)).map(|mob| self.bonus_of(&mob.tack));
        let species = (self.ecs.mobs.get(entity)).and_then(|mob| self.rules.entity(mob.kind));
        let glow = species.map_or(0, |species| species.glow);
        if let Some((mob, bonus)) = self.ecs.mobs.get_mut(entity).zip(bonus) {
            mob.tack.brighter = bonus.glow(glow).saturating_sub(glow);
            mob.tack.bonus = bonus;
        }
        let most = self.full_health(entity);
        if let Some((health, most)) = self.ecs.healths.get_mut(entity).zip(most) {
            health.set_max(most);
        }
    }

    /// Those pieces, each in its place.
    #[cfg(feature = "bench")]
    pub(crate) fn dress(&mut self, entity: Entity, pieces: Vec<ItemStack>) {
        let places = self.places_on(entity).to_vec();
        let harnesses = &self.rules.husbandry.harnesses;
        let in_place = |place: &Identifier| {
            let fits = |stack: &&ItemStack| {
                (harnesses.get(&stack.item)).is_some_and(|piece| piece.place == *place)
            };
            pieces.iter().find(fits).cloned()
        };
        let slots = places.iter().map(in_place).collect();
        if let Some(mob) = self.ecs.mobs.get_mut(entity) {
            mob.tack.worn.slots = slots;
        }
        self.refit(entity);
        self.fit_health(entity);
    }

    pub(super) fn full_health(&self, entity: Entity) -> Option<f32> {
        let mob = self.ecs.mobs.get(entity)?;
        let [_, _, factor] = self.trait_factors(entity);
        let born = (f64::from(self.rules.mob(mob.kind)?.health) * factor) as f32;
        let most = mob.tack.bonus.on(CreatureStat::Health, born);
        Some(most.round().max(1.0))
    }

    /// Of a companion with no entity.
    pub(in crate::game) fn full_health_away(&self, kind: EntityTypeId, mob: &SavedMob) -> f32 {
        let born = self.rules.mob(kind).map_or(1.0, |def| def.health);
        let bonus = self.tack_from(&mob.data).bonus;
        bonus.on(CreatureStat::Health, born).round().max(1.0)
    }

    /// `base` of a creature, or of a player, with what the creature wears.
    pub(in crate::game) fn geared(&self, entity: Entity, stat: CreatureStat, base: f32) -> f32 {
        let mob = self.ecs.mobs.get(entity);
        mob.map_or(base, |mob| mob.tack.bonus.on(stat, base))
    }

    /// Each piece on a creature of the player that took a blow is better understood.
    pub(in crate::game) fn study_tack(&mut self, entity: Entity) {
        if self.owner_of(entity) != Some(self.player) {
            return;
        }
        let worn = (self.ecs.mobs.get(entity)).map(|mob| &mob.tack.worn.slots);
        let items: Vec<ItemId> = (worn.into_iter().flatten().flatten())
            .map(|stack| stack.item)
            .collect();
        if !items.is_empty() {
            self.count_uses(items);
        }
    }

    /// Its owner saw this of their companion.
    pub(in crate::game) fn learn_of(&mut self, entity: Entity, bits: u8) {
        if self.is_companion(entity)
            && let Some(rearing) = self.rearing_mut(entity)
        {
            let new = bits & !rearing.known;
            rearing.known |= bits;
            let window = self.ecs.windows.get(self.player);
            if new != 0 && window.is_some_and(|window| window.mount == Some(entity)) {
                self.send_sheet(entity);
            }
        }
    }

    pub(super) fn mount_sheet(&self, entity: Entity) -> Option<MountSheet> {
        let kind = self.ecs.mobs.get(entity)?.kind;
        let [speed, jump, health] = self.known_traits(entity);
        let mut sheet = MountSheet {
            kind,
            speed,
            jump,
            health,
            companion: None,
        };
        if self.is_companion(entity) && self.mount_def_of(entity).is_none() {
            self.tell_companion(entity, &mut sheet);
        }
        Some(sheet)
    }

    fn tell_companion(&self, entity: Entity, sheet: &mut MountSheet) {
        let (Some(mob), Some(species)) = (self.ecs.mobs.get(entity), self.rules.entity(sheet.kind))
        else {
            return;
        };
        let bonus = &mob.tack.bonus;
        let known = |bit| self.all_stats_known() || mob.rearing.known & bit != 0;
        let speed = species.mob.as_ref().map_or(0.0, fastest);
        sheet.speed = known(Rearing::SPEED).then(|| bonus.on(CreatureStat::Speed, speed));
        sheet.health = (self.ecs.healths.get(entity))
            .map(|health| health.max)
            .filter(|_| known(Rearing::HEALTH));
        let deed = |deed: Deed| {
            let value = deed.value(species, bonus)?;
            Some((deed, known(known_deed(deed)).then_some(value)))
        };
        sheet.companion = Some(CompanionSheet {
            protection: known(Rearing::HEALTH).then(|| bonus.protection()),
            deeds: Deed::ALL.into_iter().filter_map(deed).collect(),
        });
    }

    pub(super) fn send_sheet(&mut self, entity: Entity) {
        if let Some(sheet) = self.mount_sheet(entity) {
            (self.messages).push(ServerMessage::MountSheet(Box::new(sheet)));
        }
    }
}

fn fastest(def: &MobDef) -> f32 {
    let speed = match def.movement {
        Movement::Land => def.run,
        Movement::Water => def.swim,
        Movement::Air => def.fly,
    };
    speed as f32
}

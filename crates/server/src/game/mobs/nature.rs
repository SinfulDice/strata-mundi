//! What a species is made of (`strata_core::nature`) at work: the harm it takes, its
//! strength at home, and what the player learns of it.

use super::Game;
use crate::ecs::Entity;
use crate::loader::ColumnLoader;
use strata_core::content::EntityType;
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::nature::{Insight, Nature, Trait};
use strata_protocol::commands::Feedback;
use strata_protocol::{Answer, ServerMessage};

/// Ticks between two looks at where it is; each creature has its own turn.
const EVERY: u64 = 40;

impl Game {
    fn species_of(&self, entity: Entity) -> Option<&EntityType> {
        self.rules.entity(self.ecs.mobs.get(entity)?.kind)
    }

    pub(in crate::game) fn nature_of(&self, entity: Entity) -> Option<&Nature> {
        self.species_of(entity)?.nature.as_deref()
    }

    /// The share of this harm it takes, and what says so.
    pub(in crate::game) fn answer_to(
        &self,
        entity: Entity,
        kind: &Identifier,
    ) -> (f32, Option<Trait>) {
        let def = self.rules.survival.damage.get(kind);
        (self.nature_of(entity).zip(def)).map_or((1.0, None), |(nature, def)| {
            nature.answer(kind, &def.element)
        })
    }

    pub(super) fn settle_at_home(&mut self, entity: Entity, wet: bool, loader: &ColumnLoader) {
        let turn = self.tick.wrapping_add(entity.to_bits());
        let just_came = (self.ecs.mobs.get(entity)).is_some_and(|mob| mob.age <= 1);
        if !turn.is_multiple_of(EVERY) && !just_came {
            return;
        }
        let at_home = self.is_at_home(entity, wet, loader);
        if let Some(mob) = self.ecs.mobs.get_mut(entity) {
            mob.at_home = at_home;
        }
    }

    fn is_at_home(&self, entity: Entity, wet: bool, loader: &ColumnLoader) -> bool {
        let home = self
            .nature_of(entity)
            .and_then(|nature| nature.home.as_ref());
        let (Some(home), Some(body)) = (home, self.ecs.bodies.get(entity)) else {
            return false;
        };
        let feet = body.position.floor().as_ivec3();
        let cell = BlockPos::new(feet.x, feet.y, feet.z);
        let biome = || {
            let biome = self.biomes.get(usize::from(loader.biome(cell)?.0))?;
            Some(home.biomes.contains(biome))
        };
        (home.water && wet)
            || (!home.biomes.is_empty() && biome().unwrap_or(false))
            || (home.caves && self.is_in_a_cave(ground_under(cell, loader), loader))
    }

    /// What its blows, shots and bursting are multiplied by where it is.
    pub(in crate::game) fn strength_at_home(&self, entity: Entity) -> f32 {
        let at_home = (self.ecs.mobs.get(entity)).is_some_and(|mob| mob.at_home);
        let home = self
            .nature_of(entity)
            .and_then(|nature| nature.home.as_ref());
        home.filter(|_| at_home).map_or(1.0, |home| home.damage)
    }

    /// The player struck it with this: how it takes it, learnt the first time.
    pub(in crate::game) fn learn_nature(&mut self, entity: Entity, kind: &Identifier) -> Answer {
        let (share, about) = self.answer_to(entity, kind);
        let Some(about) = about else {
            return Answer::Ordinary;
        };
        let answer = match share > 1.0 {
            true => Answer::Weak,
            false => Answer::Resists,
        };
        let kind = self.ecs.mobs.get(entity).map(|mob| mob.kind);
        let species = kind.and_then(|kind| self.rules.entities.identifier(kind));
        if let Some(species) = species.cloned().filter(|_| !self.is_creative()) {
            let key = match answer {
                Answer::Weak => "insight-weak",
                _ => "insight-resists",
            };
            let args = [
                ("species", species.translation_key("entity")),
                ("harm", about.translation_key()),
            ];
            if self.progress.insights.insert(Insight { species, about }) {
                (self.messages).push(ServerMessage::Notice(Feedback::ok(key, &args)));
            }
        }
        answer
    }
}

/// In the air, what it flies over.
fn ground_under(cell: BlockPos, loader: &ColumnLoader) -> BlockPos {
    const DEEPEST: i32 = 12;
    let air = strata_core::content::BlockId::AIR;
    let is_air = |y: i32| loader.block(BlockPos { y: y - 1, ..cell }) == Some(air);
    let y = (cell.y - DEEPEST..=cell.y).rev().find(|&y| !is_air(y));
    BlockPos {
        y: y.unwrap_or(cell.y),
        ..cell
    }
}

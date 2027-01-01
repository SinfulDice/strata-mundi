//! Explosions, whoever sets them off: harm to those nothing shelters, blocks broken that all
//! leave their item, and what bursts in its turn. Items on the ground are left alone, and so
//! is whatever holds things: chests, tombs, stations, beds, paintings.

use super::Game;
use super::hammer::add_to_heap;
use super::joinery::is_whole;
use crate::ecs::Entity;
use crate::loader::{Bounded, ColumnLoader};
use crate::systems::wake_boats;
use glam::DVec3;
use strata_core::blast::{Blast, Resists};
use strata_core::content::{BlockId, ItemId};
use strata_core::coords::BlockPos;
use strata_core::path::Grid;
use strata_core::physics::{Aabb, TICK};
use strata_core::raycast::is_barred;
use strata_core::rng::Rng;
use strata_core::survival::{engine, knockback};
use strata_core::updates::BlockChange;
use strata_protocol::{GameMode, ServerMessage};

/// What loses its support farther than so many times the power of the blast stays: one hole
/// does not bring a whole building down.
const SHAKEN: f64 = 2.0;

impl Game {
    /// World option: whether explosions break blocks.
    pub fn set_explosions_break_blocks(&mut self, allowed: bool) {
        self.explosions_break_blocks = allowed;
    }

    /// `by`: who bursts, if anyone; it is not hurt. Returns who is.
    pub(super) fn explode(
        &mut self,
        loader: &mut ColumnLoader,
        (blast, at, by): (&Blast, DVec3, Option<Entity>),
        changes: &mut Vec<BlockChange>,
    ) -> Vec<Entity> {
        self.messages.push(ServerMessage::Exploded {
            at: at.to_array(),
            reach: blast.reach as f32,
        });
        let hurt = self.shake_bodies(loader, (blast, at, by));
        if self.explosions_break_blocks && (by.is_none() || self.creatures_change_blocks) {
            self.dig_crater(loader, blast, at, changes);
        }
        hurt
    }

    fn shake_bodies(
        &mut self,
        loader: &ColumnLoader,
        (blast, at, by): (&Blast, DVec3, Option<Entity>),
    ) -> Vec<Entity> {
        let terrain = self.terrain(loader);
        let caught: Vec<(Entity, f32)> = (self.ecs.healths.iter())
            .filter(|(entity, _)| Some(*entity) != by)
            .filter_map(|(entity, _)| {
                let body = self.ecs.bodies.get(entity)?;
                let share = blast.share(distance_to(&body.aabb(), at));
                let middle = body.position + DVec3::Y * (body.stature.height / 2.0);
                let seen = || {
                    [middle, body.eyes()]
                        .into_iter()
                        .any(|aim| !is_barred(&terrain, at, aim))
                };
                (share > 0.0 && seen()).then_some((entity, share))
            })
            .collect();
        let mut hurt = Vec::new();
        for (entity, share) in caught {
            if self.set_off(entity) {
                continue;
            }
            self.push_away(entity, at, share * blast.push);
            if self.hurt(entity, &engine("explosion"), blast.damage * share) > 0.0 {
                hurt.push(entity);
            }
            self.settle_mob(entity);
        }
        hurt
    }

    fn push_away(&mut self, entity: Entity, at: DVec3, share: f32) {
        let resistance = self.mob_resistance(entity).unwrap_or(0.0);
        let rules = &self.rules.survival.rules.combat;
        if self.ecs.mounts.get(entity).is_some() || self.is_invulnerable_entity(entity) {
            return;
        }
        if let Some(body) = self.ecs.bodies.get_mut(entity) {
            let push = knockback(at, body.position, 1.0, resistance, rules);
            body.velocity += push * f64::from(share) / TICK;
            body.on_ground = false;
        }
    }

    fn dig_crater(
        &mut self,
        loader: &mut ColumnLoader,
        blast: &Blast,
        at: DVec3,
        changes: &mut Vec<BlockChange>,
    ) {
        let centre = at.floor().as_ivec3();
        let centre = BlockPos::new(centre.x, centre.y, centre.z);
        // Water smothers it.
        if self.is_liquid(loader, centre) {
            return;
        }
        let crater = blast.crater(at, |pos| self.resists(loader, pos));
        let from = changes.len();
        let mut heap: Vec<(ItemId, u16)> = Vec::new();
        // What lost its support before this is not its doing.
        self.settle_popped(false);
        (self.updates).shake_from(Some((centre, (blast.power * SHAKEN).ceil() as u16)));
        // Doors first and whole: a half left alone would leave a second door.
        let (doors, others): (Vec<BlockPos>, Vec<BlockPos>) =
            (crater.into_iter()).partition(|&pos| self.half_beside(loader, pos).is_some());
        for pos in doors.into_iter().chain(others) {
            // What lost its support on the way already left its item.
            let Some(block) = loader.block(pos).filter(|&b| b != BlockId::AIR) else {
                continue;
            };
            for (item, count) in self.blown_loot(block, pos) {
                add_to_heap(&mut heap, item, count);
            }
            let other = self.half_beside(loader, pos);
            if let Some(other) = other {
                loader.set_block(other, BlockId::AIR);
            }
            let border = self.border;
            for pos in [Some(pos), other].into_iter().flatten() {
                let mut world = Bounded { loader, border };
                (self.updates).set_block(&mut world, pos, BlockId::AIR, changes);
            }
        }
        self.settle_popped(true);
        self.settle_blocks(loader, from, changes);
        self.updates.shake_from(None);
        wake_boats(&mut self.ecs, &self.rules, changes);
        self.settle_block_entities(loader, &changes[from..]);
        self.spawn_loot(heap, centre);
    }

    /// Where the other half of a door is.
    fn half_beside(&self, loader: &ColumnLoader, pos: BlockPos) -> Option<BlockPos> {
        let form = self.rules.form(loader.block(pos)?)?;
        let other = pos.neighbour(form.other_half()?.0);
        let there = self.rules.form(loader.block(other)?)?;
        is_whole(form, there).then_some(other)
    }

    pub(super) fn blown_loot(&self, block: BlockId, pos: BlockPos) -> Vec<(ItemId, u16)> {
        let mut rng = Rng::new(self.loot_seed(pos));
        let itself = self.rules.block_item(block);
        self.rules.mining.blown(block, itself, &mut rng)
    }

    fn resists(&self, loader: &ColumnLoader, pos: BlockPos) -> Resists {
        let Some(id) = loader.block(pos).filter(|_| pos.is_valid(self.border)) else {
            return Resists::Everything;
        };
        let Some(block) = self.rules.mining.block(id).filter(|_| id != BlockId::AIR) else {
            return Resists::Nothing;
        };
        if self.is_liquid(loader, pos) {
            return Resists::Nothing;
        }
        let holds = block.container.is_some()
            || block.station.is_some()
            || block.furnace.is_some()
            || self.block_entities.get(&pos).is_some()
            || self.rules.beds.get(id).is_some()
            || self.whole_painting(pos, id).is_some();
        // In adventure, what the player may not break stands whoever tries.
        let kept = self.mode() == GameMode::Adventure && !self.may_break(id);
        match (holds || kept || !self.rules.is_breakable(id), block.solid) {
            (true, true) => Resists::Everything,
            (true, false) => Resists::Nothing,
            (false, _) => Resists::Hardness(f64::from(block.hardness)),
        }
    }

    fn is_liquid(&self, loader: &ColumnLoader, pos: BlockPos) -> bool {
        (self.terrain(loader)).block(pos.x, pos.y, pos.z).liquid > 0
    }
}

fn distance_to(space: &Aabb, at: DVec3) -> f64 {
    at.distance(at.clamp(space.min, space.max))
}

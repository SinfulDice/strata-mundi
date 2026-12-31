//! Explosions, whoever sets them off: harm to those nothing shelters, blocks broken that all
//! leave their item, and what bursts in its turn. Items on the ground are left alone, and so
//! is whatever holds things: chests, tombs, stations, beds, paintings.

use super::Game;
use super::hammer::add_to_heap;
use crate::ecs::Entity;
use crate::loader::{Bounded, ColumnLoader};
use crate::systems::wake_boats;
use glam::DVec3;
use strata_core::blast::{Blast, Resists};
use strata_core::content::{BlockId, Form, ItemId};
use strata_core::coords::BlockPos;
use strata_core::path::Grid;
use strata_core::physics::{Aabb, TICK};
use strata_core::raycast::is_barred;
use strata_core::rng::Rng;
use strata_core::survival::{engine, knockback};
use strata_core::updates::BlockChange;
use strata_protocol::ServerMessage;

/// What loses its support farther than this from the blast stays: one hole does not bring a
/// whole building down.
const SHAKEN: u16 = 6;

impl Game {
    /// World option: whether explosions break blocks.
    pub fn set_explosions_break_blocks(&mut self, allowed: bool) {
        self.explosions_break_blocks = allowed;
    }

    /// `by`: who bursts, if anyone; it is not hurt.
    pub(super) fn explode(
        &mut self,
        loader: &mut ColumnLoader,
        (blast, at, by): (&Blast, DVec3, Option<Entity>),
        changes: &mut Vec<BlockChange>,
    ) {
        self.messages.push(ServerMessage::Exploded {
            at: at.to_array(),
            reach: blast.reach as f32,
        });
        self.shake_bodies(loader, (blast, at, by));
        if self.explosions_break_blocks && (by.is_none() || self.creatures_change_blocks) {
            self.dig_crater(loader, blast, at, changes);
        }
    }

    fn shake_bodies(
        &mut self,
        loader: &ColumnLoader,
        (blast, at, by): (&Blast, DVec3, Option<Entity>),
    ) {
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
        for (entity, share) in caught {
            if self.set_off(entity) {
                continue;
            }
            self.push_away(entity, at, share * blast.push);
            self.hurt(entity, &engine("explosion"), blast.damage * share);
            self.settle_mob(entity);
        }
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
        let mut halves = Vec::new();
        self.updates.shake_from(Some((centre, SHAKEN)));
        for pos in crater {
            // What lost its support on the way already left its item.
            let Some(block) = loader.block(pos).filter(|&b| b != BlockId::AIR) else {
                continue;
            };
            if !halves.contains(&pos) {
                for (item, count) in self.blown_loot(block, pos) {
                    add_to_heap(&mut heap, item, count);
                }
            }
            let form = self.rules.form(block);
            halves.extend(
                form.and_then(Form::other_half)
                    .map(|(side, _)| pos.neighbour(side)),
            );
            let border = self.border;
            let mut world = Bounded { loader, border };
            (self.updates).set_block(&mut world, pos, BlockId::AIR, changes);
        }
        self.settle_blocks(loader, from, changes);
        self.updates.shake_from(None);
        wake_boats(&mut self.ecs, &self.rules, changes);
        self.settle_block_entities(loader, &changes[from..]);
        self.spawn_loot(heap, centre);
    }

    fn blown_loot(&self, block: BlockId, pos: BlockPos) -> Vec<(ItemId, u16)> {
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
        match (holds || !self.rules.is_breakable(id), block.solid) {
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

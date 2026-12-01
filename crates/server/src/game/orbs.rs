//! Experience orbs: left by ores (and later creatures), they fall, fly to the player
//! when close, join the orbs around and are taken on contact; they disappear after the
//! lifetime of the pack's orb entity.

use super::Game;
use super::terrain::WorldTerrain;
use crate::clock::TICKS_PER_SECOND;
use crate::ecs::{Entity, XpOrb};
use crate::loader::ColumnLoader;
use glam::{DVec3, IVec3};
use std::collections::{HashMap, HashSet};
use strata_core::content::XpOrbDef;
use strata_core::physics::{ItemBody, step_item};
use strata_protocol::{EntityState, NetEntity, ServerMessage};

/// Half-width of an orb's box, in blocks.
const ORB_SIZE: f64 = 0.25;
/// Orbs spring out of what left them at about this speed (blocks per tick).
const SPRING: f64 = 0.1;

impl Game {
    /// Leaves `points` as orbs at `position`, split into the pack's orb values.
    pub fn spawn_xp(&mut self, points: u32, position: DVec3) {
        self.spawn_xp_after(points, position, 0);
    }

    /// `spawn_xp`, the orbs waiting `pickup_delay` ticks before they can be taken (what a
    /// player who died leaves). Without an orb entity in the packs, the player gets the
    /// points straight away.
    pub fn spawn_xp_after(&mut self, points: u32, position: DVec3, pickup_delay: u32) {
        if self.rules.xp_orb_entity().is_none() {
            self.grant_xp(self.player, points);
            return;
        }
        let values = self.rules.experience.split_orbs(points);
        for (index, value) in values.into_iter().enumerate() {
            let angle = index as f64 * 2.4;
            let push = DVec3::new(angle.cos() * SPRING, SPRING * 2.0, angle.sin() * SPRING);
            let body = ItemBody::at(position, push);
            self.spawn_orb(value, body, (0, pickup_delay));
        }
    }

    /// One orb of `age` and pickup delay; past the limit, its points join the nearest orb
    /// instead.
    fn spawn_orb(
        &mut self,
        points: u32,
        body: ItemBody,
        (age, delay): (u32, u32),
    ) -> Option<Entity> {
        let (kind, def) = self.rules.xp_orb_entity()?;
        if points == 0 || !body.position.is_finite() || !body.velocity.is_finite() {
            return None;
        }
        if self.ecs.orbs.len() >= def.max_count as usize {
            self.join_nearest_orb(points, body.position);
            return None;
        }
        let entity = self.ecs.entities.spawn();
        let sent = body.position;
        let orb = XpOrb {
            points,
            body,
            age,
            pickup_delay: delay,
            sent,
        };
        self.ecs.orbs.insert(entity, orb);
        self.messages
            .push(ServerMessage::EntitySpawned(EntityState {
                id: NetEntity(entity.to_bits()),
                kind,
                position: sent.to_array(),
                yaw: 0.0,
                item: None,
            }));
        Some(entity)
    }

    fn join_nearest_orb(&mut self, points: u32, position: DVec3) {
        let nearest = (self.ecs.orbs.iter_mut()).min_by(|(_, a), (_, b)| {
            let distance = |orb: &XpOrb| orb.body.position.distance_squared(position);
            distance(a).total_cmp(&distance(b))
        });
        if let Some((_, orb)) = nearest {
            orb.points = orb.points.saturating_add(points);
        }
    }

    /// One tick of every orb: ageing, flying to the player, motion, joining, pickup.
    pub(super) fn orbs_tick(&mut self, loader: &ColumnLoader) {
        let Some((_, def)) = self.rules.xp_orb_entity() else {
            return;
        };
        let lifetime = u64::from(def.lifetime) * u64::from(TICKS_PER_SECOND);
        let eyes = (self.player_body().filter(|_| self.player_alive())).map(|body| body.eyes());
        let terrain = WorldTerrain {
            loader,
            rules: &self.rules,
            border: self.border,
        };
        let (mut expired, mut moved) = (Vec::new(), Vec::new());
        for (entity, orb) in self.ecs.orbs.iter_mut() {
            orb.age = orb.age.saturating_add(1);
            orb.pickup_delay = orb.pickup_delay.saturating_sub(1);
            if lifetime > 0 && u64::from(orb.age) >= lifetime {
                expired.push(entity);
                continue;
            }
            if !super::drops::column_loaded(&terrain, orb.body.position) {
                continue;
            }
            if let Some(eyes) = eyes.filter(|_| orb.pickup_delay == 0) {
                attract(&mut orb.body, eyes, &def);
            }
            if step_item(&mut orb.body, ORB_SIZE, &terrain) {
                moved.push(entity);
            }
        }
        for entity in expired {
            self.remove_orb(entity);
        }
        self.report_orb_moves(&moved);
        if self.tick.is_multiple_of(u64::from(def.merge_period)) {
            self.merge_orbs(def.merge_radius);
        }
        self.take_orbs(def.pickup_radius);
    }

    fn report_orb_moves(&mut self, moved: &[Entity]) {
        for &entity in moved {
            let Some(orb) = self.ecs.orbs.get_mut(entity) else {
                continue;
            };
            if orb.sent.distance_squared(orb.body.position) < 1e-6 {
                continue;
            }
            orb.sent = orb.body.position;
            self.messages.push(ServerMessage::EntityMoved {
                id: NetEntity(entity.to_bits()),
                position: orb.body.position.to_array(),
                yaw: 0.0,
            });
        }
    }

    /// Orbs close to each other join, the older taking the younger. Orbs are sorted into
    /// a grid of `radius`-wide cells: only neighbouring cells are compared.
    fn merge_orbs(&mut self, radius: f64) {
        let cell = radius.max(0.1);
        let key = |position: DVec3| (position / cell).floor().as_ivec3();
        let mut grid: HashMap<IVec3, Vec<Entity>> = HashMap::new();
        let mut oldest_first: Vec<(u32, Entity)> = Vec::new();
        for (entity, orb) in self.ecs.orbs.iter() {
            grid.entry(key(orb.body.position)).or_default().push(entity);
            oldest_first.push((orb.age, entity));
        }
        oldest_first.sort_by_key(|&(age, entity)| (std::cmp::Reverse(age), entity.to_bits()));
        let mut joined = HashSet::new();
        for (_, into) in oldest_first {
            if joined.contains(&into) {
                continue;
            }
            let Some(centre) = self.ecs.orbs.get(into).map(|orb| orb.body.position) else {
                continue;
            };
            for offset in super::drops::NEIGHBOURS {
                for &from in grid.get(&(key(centre) + offset)).into_iter().flatten() {
                    if from != into && !joined.contains(&from) && self.join(into, from, radius) {
                        joined.insert(from);
                    }
                }
            }
        }
        for entity in joined {
            self.remove_orb(entity);
        }
    }

    /// Adds the points of `from` to `into` if they are close; `true` when joined.
    fn join(&mut self, into: Entity, from: Entity, radius: f64) -> bool {
        let (Some(a), Some(b)) = (self.ecs.orbs.get(into), self.ecs.orbs.get(from)) else {
            return false;
        };
        if a.body.position.distance(b.body.position) > radius {
            return false;
        }
        let points = b.points;
        if let Some(target) = self.ecs.orbs.get_mut(into) {
            target.points = target.points.saturating_add(points);
        }
        true
    }

    /// Orbs within reach of the living player's body give their points.
    fn take_orbs(&mut self, radius: f64) {
        let Some(body) = self.player_body().copied().filter(|_| self.player_alive()) else {
            return;
        };
        let reach = body.aabb();
        let near: Vec<(Entity, u32)> = (self.ecs.orbs.iter())
            .filter(|(_, orb)| orb.pickup_delay == 0)
            .filter(|(_, orb)| {
                let centre = orb.body.position + DVec3::Y * (ORB_SIZE / 2.0);
                centre.clamp(reach.min, reach.max).distance(centre) <= radius
            })
            .map(|(entity, orb)| (entity, orb.points))
            .collect();
        for (entity, points) in near {
            self.grant_xp(self.player, points);
            self.remove_orb(entity);
        }
    }

    /// Neither on the death screen nor at 0 health (dying this tick), nor a spectator:
    /// may pick things up.
    pub(super) fn player_alive(&self) -> bool {
        !self.is_dead()
            && self.mode().interacts()
            && (self.ecs.healths.get(self.player)).is_none_or(|health| !health.is_dead())
    }

    fn remove_orb(&mut self, entity: Entity) {
        self.ecs.despawn(entity);
        self.messages
            .push(ServerMessage::EntityRemoved(NetEntity(entity.to_bits())));
    }

    /// Orbs to save: points, body, age.
    pub fn saved_orbs(&self) -> Vec<(u32, ItemBody, u32)> {
        (self.ecs.orbs.iter())
            .map(|(_, orb)| (orb.points, orb.body, orb.age))
            .collect()
    }

    pub fn restore_orbs(&mut self, orbs: Vec<(u32, ItemBody, u32)>) {
        for (points, body, age) in orbs {
            self.spawn_orb(points, body, (age, 0));
        }
    }
}

/// Close to the player's eyes, an orb speeds up towards them, more the closer it is
/// (Minecraft's pull: `speed × (1 − distance / radius)²`).
fn attract(body: &mut ItemBody, eyes: DVec3, def: &XpOrbDef) {
    let towards = eyes - DVec3::Y * 0.5 - body.position;
    let distance = towards.length();
    if distance >= def.attract_radius || distance < 1e-6 {
        return;
    }
    let pull = 1.0 - distance / def.attract_radius;
    body.velocity += towards / distance * pull * pull * def.attract_speed;
}

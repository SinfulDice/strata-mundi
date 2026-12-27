//! What creatures throw, and later what bows shoot: it flies straight on until a block, a
//! body or the end of its time. Never saved: it lasts a few seconds.

use super::Game;
use super::minds::{Blow, MobGrid, within};
use super::terrain::WorldTerrain;
use crate::clock::TICKS_PER_SECOND;
use crate::ecs::{Entity, Projectile};
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::{EntityTypeId, HitShape};
use strata_core::mind::look_angles;
use strata_core::physics::{TICK, Terrain};
use strata_core::raycast::{ray_box, raycast};
use strata_protocol::{EntityState, ServerMessage};

/// In the air at once; past it, nothing more is thrown.
const MAX: usize = 256;
/// Share of its speed it keeps at each tick in a liquid.
const WET: f64 = 0.8;
/// Room around a body in which it is hit.
const MARGIN: f64 = 0.1;
/// How far beside its line the middle of a body may be, in blocks.
const WIDEST: f64 = 4.0;

/// Something about to be thrown; `velocity` in blocks per second.
pub struct Launch {
    pub kind: EntityTypeId,
    pub by: Entity,
    pub from: DVec3,
    pub velocity: DVec3,
    pub damage: f32,
}

enum End {
    Over,
    Planted(DVec3),
    Hit(Entity),
}

impl Game {
    pub fn launch(&mut self, launch: Launch) -> Option<Entity> {
        self.rules.entity(launch.kind)?.projectile.as_ref()?;
        let sound = launch.from.is_finite() && launch.velocity.is_finite();
        if self.ecs.projectiles.len() >= MAX || !sound {
            return None;
        }
        let entity = self.ecs.entities.spawn();
        let (id, look) = (entity.net(), look_angles(launch.velocity));
        self.messages
            .push(ServerMessage::EntitySpawned(EntityState::new(
                id,
                launch.kind,
                launch.from.to_array(),
                look[0],
            )));
        self.messages.push(ServerMessage::EntityLooked {
            id,
            yaw: look[0],
            pitch: look[1],
        });
        self.ecs.projectiles.insert(
            entity,
            Projectile {
                kind: launch.kind,
                by: launch.by,
                at: launch.from,
                velocity: launch.velocity,
                damage: launch.damage,
                left: None,
                age: 0,
            },
        );
        Some(entity)
    }

    pub(super) fn projectiles_tick(&mut self, loader: &ColumnLoader) {
        let flying: Vec<Entity> = self.ecs.projectiles.iter().map(|(e, _)| e).collect();
        if flying.is_empty() {
            return;
        }
        let grid = self.creatures_by_cell();
        for entity in flying {
            let end = self.fly(entity, (loader, &grid));
            match end {
                None => {}
                Some(End::Planted(at)) => self.plant(entity, at),
                Some(End::Hit(target)) => {
                    self.projectile_hits(entity, target);
                    self.remove_projectile(entity);
                }
                Some(End::Over) => self.remove_projectile(entity),
            }
        }
    }

    /// One tick of flight; how it ended, if it did.
    fn fly(&mut self, entity: Entity, (loader, grid): (&ColumnLoader, &MobGrid)) -> Option<End> {
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let flown = self.ecs.projectiles.get(entity)?.clone();
        let def = self.rules.entity(flown.kind)?.projectile.as_ref()?;
        if flown.left == Some(0) {
            return Some(End::Over);
        }
        let lifetime = (def.lifetime * TICKS_PER_SECOND as f32) as u32;
        let line = flown.velocity * TICK;
        let cell = |at: DVec3| at.floor().as_ivec3();
        let (from, to) = (flown.at, flown.at + line);
        let ahead = cell(to);
        let column = strata_core::coords::BlockPos::new(ahead.x, ahead.y, ahead.z).column();
        if flown.left.is_none()
            && (flown.age >= lifetime || to.y < 0.0 || loader.column(column).is_none())
        {
            return Some(End::Over);
        }
        let here = cell(from);
        let wet = terrain.liquid(here.x, here.y, here.z).is_some();
        let mut velocity = def.slowed(flown.velocity, TICK);
        if wet {
            velocity *= WET;
        }
        let inside = cell(from + line.normalize_or_zero() * 0.05);
        let held = terrain.solid(inside.x, inside.y, inside.z);
        if let Some(left) = (self.ecs.projectiles.get_mut(entity)?).left.as_mut() {
            *left -= 1;
            return (!held).then_some(End::Over);
        }
        let wall = raycast(from, line, line.length(), |pos| {
            let shape = terrain.shape(pos.x, pos.y, pos.z);
            (!shape.is_empty()).then_some(HitShape::Shape(shape))
        });
        let wall = wall.map(|hit| {
            let corner = DVec3::new(
                f64::from(hit.block.x),
                f64::from(hit.block.y),
                f64::from(hit.block.z),
            );
            corner + DVec3::from(hit.at.map(f64::from)) / 16.0
        });
        let free = wall.map_or(line.length(), |at| at.distance(from));
        let struck = self.first_body((from, line, free), flown.by, grid);
        if let Some(end) = struck.map(End::Hit).or(wall.map(End::Planted)) {
            return Some(end);
        }
        let projectile = self.ecs.projectiles.get_mut(entity)?;
        projectile.age += 1;
        (projectile.at, projectile.velocity) = (to, velocity);
        self.show_flight(entity, to, velocity);
        None
    }

    fn show_flight(&mut self, entity: Entity, at: DVec3, velocity: DVec3) {
        let ([yaw, pitch], id) = (look_angles(velocity), entity.net());
        let position = at.to_array();
        self.messages
            .push(ServerMessage::EntityMoved { id, position, yaw });
        self.messages
            .push(ServerMessage::EntityLooked { id, yaw, pitch });
    }

    /// The first living body or dummy on its line, but who threw it.
    fn first_body(
        &self,
        (from, line, free): (DVec3, DVec3, f64),
        by: Entity,
        grid: &MobGrid,
    ) -> Option<Entity> {
        let reached = |entity: Entity| {
            let space = match entity == self.player {
                true => self.player_body()?.aabb(),
                false => self.target_box(entity)?,
            };
            let (min, max) = (space.min - MARGIN, space.max + MARGIN);
            Some((
                ray_box(from, line.normalize_or_zero(), min, max, free)?,
                entity,
            ))
        };
        let corners = (
            from.min(from + line) - WIDEST,
            from.max(from + line) + WIDEST,
        );
        let dummies = self.ecs.dummies.iter().map(|(entity, _)| entity);
        let living = within(grid, corners)
            .chain([self.player])
            .filter(|&entity| entity != by && self.is_there(entity));
        living
            .chain(dummies)
            .filter_map(reached)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(_, entity)| entity)
    }

    fn projectile_hits(&mut self, entity: Entity, target: Entity) {
        let Some(flown) = self.ecs.projectiles.get(entity).cloned() else {
            return;
        };
        let def = (self.rules.entity(flown.kind)).and_then(|kind| kind.projectile.clone());
        let Some(def) = def else {
            return;
        };
        if self.ecs.dummies.get(target).is_some() {
            let dealt = self.hurt(target, &def.damage_type, flown.damage);
            self.dummy_struck(target, dealt, DVec3::ZERO);
            return;
        }
        self.land_blow(Blow {
            target,
            by: flown.by,
            from: flown.at - flown.velocity,
            kind: &def.damage_type,
            damage: flown.damage,
            push: def.knockback as f32,
        });
    }

    /// It stays in the block it hit for a while, or breaks there.
    fn plant(&mut self, entity: Entity, at: DVec3) {
        let kind = self.ecs.projectiles.get(entity).map(|flown| flown.kind);
        let def = kind.and_then(|kind| self.rules.entity(kind)?.projectile.as_ref());
        let left = def.map_or(0, |def| (def.stays * TICKS_PER_SECOND as f32) as u32);
        if left == 0 {
            return self.remove_projectile(entity);
        }
        let Some(flown) = self.ecs.projectiles.get_mut(entity) else {
            return;
        };
        let velocity = flown.velocity;
        (flown.at, flown.left) = (at, Some(left));
        self.show_flight(entity, at, velocity);
    }

    fn remove_projectile(&mut self, entity: Entity) {
        self.ecs.despawn(entity);
        self.messages
            .push(ServerMessage::EntityRemoved(entity.net()));
    }
}

//! What creatures throw and what bows shoot: it flies straight on until a block, a body or
//! the end of its time. Only the arrows a player may take back (`arrows`) are saved.

use super::Game;
use super::minds::{Blow, MobGrid, within};
use super::terrain::WorldTerrain;
use crate::clock::TICKS_PER_SECOND;
use crate::ecs::{Entity, Projectile};
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::{EntityTypeId, HitShape};
use strata_core::coords::BlockPos;
use strata_core::inventory::ItemStack;
use strata_core::mind::Noise;
use strata_core::mind::look_angles;
use strata_core::physics::{TICK, Terrain};
use strata_core::raycast::{ray_box, raycast};
use strata_protocol::{Answer, EntityState, NetEntity, ServerMessage, StrikeView};

/// In the air or planted at once; past it, the oldest planted goes, or nothing is thrown.
const MAX: usize = 256;
/// Share of its speed it keeps at each tick in a liquid.
const WET: f64 = 0.8;
/// Room around a body in which it is hit.
const MARGIN: f64 = 0.1;
/// How far beside its line the middle of a body may be, in blocks.
const WIDEST: f64 = 4.0;
/// How far inside its block a planted one is, at least.
const INSIDE: f64 = 0.004;

/// Something about to be thrown; `velocity` in blocks per second.
pub struct Launch {
    pub kind: EntityTypeId,
    pub by: Entity,
    pub from: DVec3,
    pub velocity: DVec3,
    pub damage: f32,
    /// Share of its knockback.
    pub power: f32,
    /// What the player takes back.
    pub item: Option<ItemStack>,
}

enum End {
    /// It cannot go on, nor stay where it was.
    Over,
    Planted(DVec3),
    Hit(Entity),
}

impl Game {
    pub fn launch(&mut self, launch: Launch) -> Option<Entity> {
        self.rules.entity(launch.kind)?.projectile.as_ref()?;
        let sound = launch.from.is_finite() && launch.velocity.is_finite();
        let full = self.ecs.projectiles.len() >= MAX;
        if !sound || full && !self.drop_oldest_planted() {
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
                power: launch.power,
                item: launch.item,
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
        let moving = (self.ecs.projectiles.iter()).any(|(_, flown)| flown.left.is_none());
        let grid = match moving {
            true => self.creatures_by_cell(),
            false => MobGrid::default(),
        };
        for entity in flying {
            let end = self.fly(entity, (loader, &grid));
            match end {
                None => {}
                Some(End::Planted(at)) => self.plant(entity, at),
                Some(End::Hit(target)) => match self.projectile_hits(entity, target) {
                    true => self.remove_projectile(entity),
                    false => self.loosen(entity),
                },
                Some(End::Over) => self.loosen(entity),
            }
        }
        self.gather_arrows();
    }

    /// One tick of flight; how it ended, if it did.
    fn fly(&mut self, entity: Entity, (loader, grid): (&ColumnLoader, &MobGrid)) -> Option<End> {
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let flown = self.ecs.projectiles.get(entity)?.clone();
        let def = self.rules.entity(flown.kind)?.projectile.as_ref()?;
        let lifetime = (def.lifetime * TICKS_PER_SECOND as f32) as u32;
        let line = flown.velocity * TICK;
        let cell = |at: DVec3| at.floor().as_ivec3();
        let (from, to) = (flown.at, flown.at + line);
        let is_loaded = |at: DVec3| {
            let at = cell(at);
            let column = BlockPos::new(at.x, at.y, at.z).column();
            loader.column(column).is_some()
        };
        if flown.left.is_some() {
            return is_loaded(from).then(|| self.wait_planted(entity, &flown, loader))?;
        }
        if flown.age >= lifetime || to.y < 0.0 || !is_loaded(to) {
            return Some(End::Over);
        }
        let here = cell(from);
        let wet = terrain.liquid(here.x, here.y, here.z).is_some();
        let mut velocity = def.slowed(flown.velocity, TICK);
        if wet {
            velocity *= WET;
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
            // Always within the block it hit, even on an edge: it falls with that one.
            let within = |at: u8| (f64::from(at) / 16.0).clamp(INSIDE, 1.0 - INSIDE);
            corner + DVec3::from(hit.at.map(within))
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

    /// One more tick in its block, as long as that one is there. Out of the loaded world,
    /// it waits with its block.
    fn wait_planted(
        &mut self,
        entity: Entity,
        flown: &Projectile,
        loader: &ColumnLoader,
    ) -> Option<End> {
        let terrain = WorldTerrain::new(loader, &self.rules, self.border);
        let inside = flown.at.floor().as_ivec3();
        if !terrain.solid(inside.x, inside.y, inside.z) {
            return Some(End::Over);
        }
        let projectile = self.ecs.projectiles.get_mut(entity)?;
        projectile.age = projectile.age.saturating_add(1);
        let left = projectile.left.as_mut()?;
        *left = left.saturating_sub(1);
        if *left == 0 {
            // Its time on the ground is over: nothing falls.
            projectile.item = None;
            return Some(End::Over);
        }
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
            .filter(|&entity| entity != by && self.is_there(entity) && !self.spares(by, entity));
        living
            .chain(dummies)
            .filter_map(reached)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
            .map(|(_, entity)| entity)
    }

    /// The arrows of a player fly past their own creatures and what they ride.
    fn spares(&self, by: Entity, target: Entity) -> bool {
        self.owner_of(target) == Some(by) || self.ecs.mounts.get(by) == Some(&target)
    }

    /// Whether it broke on them, having hurt them.
    fn projectile_hits(&mut self, entity: Entity, target: Entity) -> bool {
        let Some(flown) = self.ecs.projectiles.get(entity).cloned() else {
            return true;
        };
        let def = (self.rules.entity(flown.kind)).and_then(|kind| kind.projectile.clone());
        let Some(def) = def else {
            return true;
        };
        if self.ecs.dummies.get(target).is_some() {
            let dealt = self.hurt(target, &def.damage_type, flown.damage);
            let total = self.dummy_struck(target, dealt, DVec3::ZERO);
            self.tell_shot(flown.by, target, (dealt, total), Answer::Ordinary);
            // Straw gives arrows back.
            return false;
        }
        let answer = match flown.by == self.player {
            true => self.learn_nature(target, &def.damage_type),
            false => Answer::Ordinary,
        };
        let dealt = self.land_blow(Blow {
            target,
            by: flown.by,
            from: flown.at - flown.velocity,
            kind: &def.damage_type,
            damage: flown.damage,
            push: def.knockback as f32 * flown.power,
        });
        self.tell_shot(flown.by, target, (dealt, 0.0), answer);
        dealt > 0.0
    }

    /// A shot of the player that reached someone counts as their blows do.
    fn tell_shot(
        &mut self,
        by: Entity,
        target: Entity,
        (dealt, total): (f32, f32),
        answer: Answer,
    ) {
        if by != self.player {
            return;
        }
        if let Some(kind) = self.ecs.dummies.get(target).map(|dummy| dummy.kind) {
            self.progress(strata_core::advancement::Event::Struck(kind));
        }
        self.count_health("damage_dealt", dealt);
        self.messages.push(ServerMessage::Struck(StrikeView {
            target: NetEntity(target.to_bits()),
            amount: dealt,
            critical: false,
            answer,
            total,
        }));
    }

    /// It stays in the block it hit for a while, or breaks there.
    fn plant(&mut self, entity: Entity, at: DVec3) {
        let left = (self.ecs.projectiles.get(entity)).and_then(|flown| {
            let def = self.rules.entity(flown.kind)?.projectile.as_ref()?;
            Some(self.planted_for(flown, def))
        });
        let left = left.unwrap_or(0);
        if left == 0 {
            return self.remove_projectile(entity);
        }
        let Some(flown) = self.ecs.projectiles.get_mut(entity) else {
            return;
        };
        let (velocity, by) = (flown.velocity, flown.by);
        (flown.at, flown.left, flown.age) = (at, Some(left), 0);
        self.show_flight(entity, at, velocity);
        if by == self.player {
            self.make_noise(Noise::Clatter, at, by);
        }
    }

    pub(super) fn remove_projectile(&mut self, entity: Entity) {
        self.ecs.despawn(entity);
        self.messages
            .push(ServerMessage::EntityRemoved(entity.net()));
    }
}

//! Blows (left click on an entity): checked against the reach and the line of sight,
//! charged since the last blow (the held weapon's attack speed), critical while
//! falling, pushing the target away; they cost stamina and wear the weapon.

use super::Game;
use crate::ecs::Entity;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::content::HitShape;
use strata_core::mind::Noise;
use strata_core::physics::{Aabb, Terrain};
use strata_core::raycast::{ray_box, raycast};
use strata_core::survival::{CombatRules, blow_damage, charge, engine, is_critical, knockback};
use strata_protocol::{NetEntity, ServerMessage, StrikeView};

/// Room left for rounding between the client's aim and the server's check, in blocks.
const REACH_MARGIN: f64 = 0.5;
/// Where a target is aimed at above its middle, 1 being its very top.
const NEAR_TOP: f64 = 0.9;

/// What the hand strikes with: damage, blows per second, uses a blow takes.
struct Weapon {
    damage: f32,
    speed: f32,
    wear: u16,
    /// Percent added to the chance of a head.
    beheading: f32,
}

impl Game {
    /// Left click on an entity: a blow on a living one; creative takes boats and dummies
    /// away; sneaking takes a dummy down.
    pub fn attack_entity(&mut self, loader: &ColumnLoader, id: NetEntity) -> bool {
        let entity = Entity::from_bits(id.0);
        if self.ecs.boats.get(entity).is_some() {
            return self.remove_boat(loader, entity);
        }
        let sneaking = (self.ecs.controls.get(self.player)).is_some_and(|c| c.sneaking);
        let reachable = self
            .aimed_boxes(entity)
            .iter()
            .any(|space| self.can_strike(loader, space));
        if !reachable || !self.take_action() {
            return false;
        }
        if self.ecs.dummies.get(entity).is_some() && (sneaking || self.is_creative()) {
            self.take_down_dummy(entity);
            return true;
        }
        let swimming = self.in_liquid(loader);
        self.strike(entity, swimming)
    }

    /// Some of the player's body is in a liquid (no critical hit there).
    fn in_liquid(&self, loader: &ColumnLoader) -> bool {
        let Some(body) = self.player_body() else {
            return false;
        };
        let terrain = self.terrain(loader);
        let (min, max) = (body.aabb().min, body.aabb().max);
        let (x, z) = (
            body.position.x.floor() as i32,
            body.position.z.floor() as i32,
        );
        (min.y.floor() as i32..=max.y.floor() as i32).any(|y| terrain.liquid(x, y, z).is_some())
    }

    /// All of a living entity the player may aim at: its head may stick out of its box.
    pub(super) fn aimed_boxes(&self, entity: Entity) -> Vec<Aabb> {
        let mob = self.ecs.mobs.get(entity);
        let species = mob.and_then(|mob| Some((mob, self.rules.entity(mob.kind)?)));
        match species.zip(self.ecs.bodies.get(entity)) {
            Some(((mob, species), body)) => species
                .aimed_boxes(body.position, mob.yaw, f64::from(mob.scale))
                .collect(),
            None => self.target_box(entity).into_iter().collect(),
        }
    }

    /// The box of a living entity that can be struck.
    pub(super) fn target_box(&self, entity: Entity) -> Option<Aabb> {
        self.ecs.healths.get(entity)?;
        if entity == self.player {
            return None;
        }
        self.dummy_box(entity).or_else(|| self.mob_box(entity))
    }

    /// Within reach of the eyes, and no solid block in between.
    fn can_strike(&self, loader: &ColumnLoader, target: &Aabb) -> bool {
        let Some(body) = self.player_body() else {
            return false;
        };
        let eyes = body.eyes();
        let reach = self.rules.survival.rules.combat.reach + REACH_MARGIN;
        let closest = eyes.clamp(target.min, target.max);
        if closest.distance(eyes) > reach {
            return false;
        }
        let centre = (target.min + target.max) / 2.0;
        // Its head may show above a wall that hides its middle.
        let head = centre.lerp(centre.with_y(target.max.y), NEAR_TOP);
        [centre, head]
            .into_iter()
            .any(|aim| self.in_view(loader, (eyes, aim), target, reach))
    }

    /// No solid block between the eyes and `target`, looking at `aim`.
    fn in_view(
        &self,
        loader: &ColumnLoader,
        (eyes, aim): (DVec3, DVec3),
        target: &Aabb,
        reach: f64,
    ) -> bool {
        let Some(direction) = (aim - eyes).try_normalize() else {
            return true;
        };
        let Some(entry) = ray_box(eyes, direction, target.min, target.max, reach * 2.0) else {
            return true;
        };
        let terrain = self.terrain(loader);
        let wall = raycast(eyes, direction, entry, |pos| {
            let shape = terrain.shape(pos.x, pos.y, pos.z);
            (!shape.is_empty()).then_some(HitShape::Shape(shape))
        });
        wall.is_none()
    }

    pub(super) fn strike(&mut self, target: Entity, swimming: bool) -> bool {
        let rules = self.rules.survival.rules.combat.clone();
        let weapon = self.held_weapon(&rules);
        let tick = self.tick;
        let Some(control) = self.ecs.controls.get_mut(self.player) else {
            return false;
        };
        let since = control
            .last_attack
            .map_or(u64::MAX, |last| tick.saturating_sub(last));
        control.last_attack = Some(tick);
        control.exertion.attacks = control.exertion.attacks.saturating_add(1);
        let charge = charge(since, weapon.speed);
        let Some(body) = self.player_body().copied() else {
            return false;
        };
        // In the saddle the fall is that of the mount: it gives nothing.
        let own_legs = !body.on_ground && !body.flying && !self.is_riding();
        let falling = own_legs && !swimming && body.velocity.y < 0.0;
        let critical = is_critical(charge, falling, &rules);
        let amount = blow_damage(weapon.damage, charge, critical, &rules);
        let dealt = self.hurt(target, &engine("attack"), amount);
        let answer = self.learn_nature(target, &engine("attack"));
        let resistance = (self.dummy_resistance(target))
            .or_else(|| self.mob_resistance(target))
            .unwrap_or(0.0);
        let to = self.target_box(target).map_or(body.position, |b| base(&b));
        let landed = dealt > 0.0;
        let push = if landed {
            knockback(body.position, to, charge, resistance, &rules)
        } else {
            DVec3::ZERO
        };
        let total = self.dummy_struck(target, dealt, push);
        if landed {
            self.mob_struck(target, push);
            self.aim_at_neck(target, weapon.beheading);
            self.offend(target, self.player);
            self.leave_effects(target);
            self.wear_held(weapon.wear);
        }
        self.count("blows", 1);
        self.make_noise(Noise::Blow, body.position, self.player);
        if let Some(kind) = self.ecs.dummies.get(target).map(|dummy| dummy.kind) {
            self.progress(strata_core::advancement::Event::Struck(kind));
        }
        self.count_health("damage_dealt", dealt);
        self.messages.push(ServerMessage::Struck(StrikeView {
            target: NetEntity(target.to_bits()),
            amount: dealt,
            critical,
            answer,
            total,
        }));
        self.settle_mob(target);
        true
    }

    /// Another hotbar slot: the next blow charges from now (as the client counts it).
    pub(super) fn restart_recharge(&mut self) {
        let tick = self.tick;
        if let Some(control) = self.ecs.controls.get_mut(self.player) {
            control.last_attack = Some(tick);
        }
    }

    /// The held stack as a weapon: its damage and speed, or a fist's (a tool still wears).
    fn held_weapon(&self, rules: &CombatRules) -> Weapon {
        let held = self.held_stats();
        let weapon = held.as_ref().and_then(|(_, stats)| stats.weapon);
        let durable = held
            .as_ref()
            .is_some_and(|(stack, _)| stack.durability.is_some());
        match weapon {
            Some(weapon) => Weapon {
                damage: weapon.damage,
                speed: weapon.attack_speed,
                wear: rules.weapon_wear,
                beheading: weapon.beheading,
            },
            None => Weapon {
                damage: rules.fist_damage,
                speed: rules.fist_speed,
                wear: if durable { rules.tool_wear } else { 0 },
                beheading: 0.0,
            },
        }
    }
}

/// Where a box stands: the middle of its base.
fn base(aabb: &Aabb) -> DVec3 {
    DVec3::new(
        (aabb.min.x + aabb.max.x) / 2.0,
        aabb.min.y,
        (aabb.min.z + aabb.max.z) / 2.0,
    )
}

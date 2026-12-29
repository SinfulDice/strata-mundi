//! The noises creatures may hear, kept until the slowest to think have.

use super::Game;
use crate::ecs::Entity;
use glam::DVec3;
use strata_core::coords::BlockPos;
use strata_core::mind::Noise;
use strata_core::physics::TICK;

/// Ticks a noise is kept (`Detail::period` at most).
const KEPT: u64 = 12;
const MAX: usize = 64;
/// What creatures leave free for the player, and ticks between two steps of one heard.
const PLAYER_ROOM: usize = 16;
const STEPS_EVERY: u64 = 8;
/// Slower than this, in blocks per tick, steps make no noise; a landing after such a fall
/// does.
const STILL: f64 = 0.02;
const FALL: f64 = 1.0;

#[derive(Debug, Clone, Copy)]
pub struct Heard {
    pub noise: Noise,
    pub at: DVec3,
    pub by: Entity,
    /// How far it carries, in blocks.
    pub reach: f64,
    pub tick: u64,
}

#[derive(Debug, Default)]
pub struct Noises(Vec<Heard>);

impl Noises {
    pub fn since(&self, tick: u64) -> impl Iterator<Item = &Heard> {
        self.0.iter().filter(move |heard| heard.tick >= tick)
    }

    pub(super) fn fade(&mut self, now: u64) {
        self.0.retain(|heard| now.saturating_sub(heard.tick) < KEPT);
    }

    /// The same noise again by the same one takes the place of the last.
    fn add(&mut self, heard: Heard, room: usize) {
        self.0
            .retain(|old| (old.by, old.noise) != (heard.by, heard.noise));
        if self.0.len() + room < MAX {
            self.0.push(heard);
        }
    }
}

impl Game {
    /// `by` makes a noise. Those nothing may hurt pass unheard.
    pub fn make_noise(&mut self, noise: Noise, at: DVec3, by: Entity) {
        if self.is_invulnerable_entity(by) {
            return;
        }
        let reach = self.rules.perception.loudness(noise) * self.noticed(by);
        let tick = self.tick;
        let room = if by == self.player { 0 } else { PLAYER_ROOM };
        let heard = Heard {
            noise,
            at,
            by,
            reach,
            tick,
        };
        self.noises.add(heard, room);
    }

    /// The steps, landings and falls of the creatures some mind listens to.
    pub(in crate::game) fn mob_noises(&mut self) {
        if !self.thinking || !self.rules.is_any_heard() {
            return;
        }
        let heard: Vec<(Noise, DVec3, Entity)> = (self.ecs.mobs.iter())
            .filter(|(_, mob)| mob.awake && !mob.dormant && self.rules.is_heard(mob.kind))
            .filter_map(|(entity, mob)| {
                let body = self.ecs.bodies.get(entity)?;
                let turn = self.tick.wrapping_add(entity.index() as u64);
                let steps = turn.is_multiple_of(STEPS_EVERY) && body.on_ground;
                let moves = body.velocity.with_y(0.0).length() * TICK > STILL;
                let runs = self.ecs.intents.get(entity).is_some_and(|i| i.run);
                let noise = match (mob.fallen > FALL, runs) {
                    (true, _) => Noise::Land,
                    (_, true) => Noise::Run,
                    _ => Noise::Step,
                };
                let sounds = noise == Noise::Land || steps && moves;
                sounds.then_some((noise, body.position, entity))
            })
            .collect();
        for (noise, at, by) in heard {
            self.make_noise(noise, at, by);
        }
    }

    pub(in crate::game) fn block_noise(&mut self, noise: Noise, pos: BlockPos) {
        let at = DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z)) + 0.5;
        self.make_noise(noise, at, self.player);
    }

    /// The steps and landings of the player, who was at `before`.
    pub(in crate::game) fn player_noises(&mut self, before: Option<DVec3>) {
        let (Some(before), Some(body)) = (before, self.player_body().copied()) else {
            return;
        };
        let Some(control) = self.ecs.controls.get(self.player) else {
            return;
        };
        let moved = (body.position - before).with_y(0.0).length() > STILL;
        let on_foot = body.on_ground && self.ecs.mounts.get(self.player).is_none();
        let step = match (control.sneaking, control.exertion.sprint_ticks > 0) {
            (true, _) => Noise::Crouch,
            (_, true) => Noise::Run,
            _ => Noise::Step,
        };
        if control.fallen > FALL {
            self.make_noise(Noise::Land, body.position, self.player);
        }
        if moved && on_foot {
            self.make_noise(step, body.position, self.player);
        }
    }
}

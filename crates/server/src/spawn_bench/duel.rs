//! One companion alone against zombies, to measure what it wears: one, then two, then three
//! at a time until it is beaten. Its owner is there, and nobody minds them.

use super::team::pieces;
use super::{Gear, Ground, Part, Wilds};
use crate::ecs::Entity;
use glam::DVec3;
use strata_core::companion::Order;
use strata_core::content::Content;
use strata_core::rng::Rng;
use strata_protocol::GameMode;

const VIEW: u32 = 2;
/// Zombies at once at most, and how far from the middle they come, in blocks.
const CROWD: usize = 3;
const AWAY: f64 = 6.0;
/// Ticks between two waves, and after which it is over anyway.
const PAUSE: u32 = 20;
const LONGEST: u32 = 24_000;

#[derive(Debug, Clone, Copy, Default)]
pub struct Duel {
    /// Zombies killed, seconds fought, and health lost.
    pub kills: f32,
    pub seconds: f32,
    pub lost: f32,
}

impl Wilds {
    pub fn duel(
        ground: &Ground,
        content: &Content,
        species: &str,
        worn: (Gear, Part),
        seed: u64,
    ) -> Option<Duel> {
        let mut wilds = Self::of(ground, content, seed, VIEW)?;
        wilds.clear_all();
        wilds.game.set_creature_spawning(false);
        wilds.set_night(true);
        let middle = wilds.platform(content)?;
        wilds.game.set_mode(GameMode::Creative);
        let player = wilds.game.player;
        wilds.game.ecs.bodies.get_mut(player)?.position = middle;
        let kind = content.entities.key(&species.parse().ok()?)?;
        let pet = wilds.game.spawn_mob(kind, middle, 0.0)?;
        wilds.game.give_owner(pet);
        wilds.game.dress(pet, pieces(content, species, worn));
        wilds.live();
        let health = wilds.game.ecs.healths.get_mut(pet)?;
        health.current = health.max;
        wilds.game.told_to(pet, Order::Defend);
        wilds.last(content, pet, (middle, seed))
    }

    /// Until it is beaten.
    fn last(
        &mut self,
        content: &Content,
        pet: Entity,
        (middle, seed): (DVec3, u64),
    ) -> Option<Duel> {
        let zombie = content.entities.key(&"strata:zombie".parse().ok()?)?;
        let mut rng = Rng::new(seed);
        let (mut duel, mut foes, mut wave) = (Duel::default(), Vec::new(), 0);
        let (mut health, mut wait) = (self.vigour(pet)?, 0);
        for _ in 0..LONGEST {
            if foes.is_empty() {
                wait += 1;
                if wait >= PAUSE {
                    wait = 0;
                    wave = (wave + 1).min(CROWD);
                    for _ in 0..wave {
                        let angle = f64::from(rng.unit()) * std::f64::consts::TAU;
                        let at = middle + DVec3::new(angle.cos(), 0.0, angle.sin()) * AWAY;
                        foes.extend(self.game.spawn_mob(zombie, at, rng.unit()));
                    }
                }
            } else {
                duel.seconds += 0.05;
            }
            self.live();
            let before = foes.len();
            foes.retain(|&foe| self.game.ecs.mobs.get(foe).is_some());
            duel.kills += (before - foes.len()) as f32;
            let Some(now) = self.vigour(pet) else {
                duel.lost += health;
                return Some(duel);
            };
            duel.lost += f32::max(health - now, 0.0);
            health = now;
        }
        Some(duel)
    }

    fn vigour(&self, pet: Entity) -> Option<f32> {
        self.game.ecs.mobs.get(pet)?;
        Some(self.game.ecs.healths.get(pet)?.current)
    }

    fn clear_all(&mut self) {
        let all: Vec<Entity> = self
            .game
            .ecs
            .mobs
            .iter()
            .map(|(entity, _)| entity)
            .collect();
        all.into_iter()
            .for_each(|entity| self.game.remove_mob(entity));
    }
}

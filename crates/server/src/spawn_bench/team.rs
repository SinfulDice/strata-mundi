//! Companions around the player of a simulation: what they bring, and what they cost.

use super::{Gear, Wilds};
use crate::ecs::Entity;
use glam::DVec3;
use std::time::{Duration, Instant};
use strata_core::content::Content;
use strata_core::coords::BlockPos;
use strata_core::inventory::ItemStack;
use strata_core::survival::engine;
use strata_core::upgrade::with_upgrade;

/// A monster gone this near the player was killed, not forgotten.
const NEAR: f64 = 16.0;
/// A flat place above the ground, half its side, and the round the player walks there.
const PLATFORM: (i32, i32) = (18, 24);
const ROUND: (f64, f64) = (12.0, 4.3);

/// Of a tick of the whole game.
#[derive(Debug, Clone, Copy)]
pub struct Cost {
    pub mean: Duration,
    /// One tick in a hundred takes longer.
    pub worst: Duration,
}

/// Item, then its upgrades.
type Piece = (&'static str, Vec<&'static str>);

/// As a player would choose them for this species.
fn pieces(content: &Content, species: &str, gear: Gear) -> Vec<ItemStack> {
    let bell = match species {
        "strata:parrot" => "companion_song",
        "strata:giant_tortoise" => "companion_provocation",
        _ => "companion_vigour",
    };
    let (level, worn): (u8, Vec<Piece>) = match gear {
        Gear::None => return Vec::new(),
        Gear::Iron => (
            1,
            vec![
                ("iron_companion_armor", vec!["companion_padding"]),
                ("leather_collar", vec![bell]),
                ("companion_harness", vec!["companion_fangs"]),
            ],
        ),
        Gear::Diamond => (
            3,
            vec![
                (
                    "diamond_companion_armor",
                    vec!["companion_padding", "companion_vigour"],
                ),
                ("gold_collar", vec![bell]),
                ("reinforced_companion_harness", vec!["companion_fangs"]),
            ],
        ),
    };
    let named = |name| engine(name);
    (worn.into_iter())
        .filter_map(|(item, upgrades)| {
            let stack = ItemStack::new(content.items.key(&named(item))?, 1, &content.items);
            let upgraded = |stack, name| with_upgrade(&stack, &named(name), level);
            Some(upgrades.into_iter().fold(stack, upgraded))
        })
        .collect()
}

impl Wilds {
    /// Creatures of these species come to the player, theirs from now on.
    pub fn befriend(&mut self, content: &Content, team: &[&str], gear: Gear) {
        let Some(at) = self.place(self.game.player) else {
            return;
        };
        for name in team {
            let kind = (name.parse().ok()).and_then(|name| content.entities.key(&name));
            if let Some(one) = kind.and_then(|kind| self.game.spawn_mob(kind, at, 0.0)) {
                self.game.give_owner(one);
                self.game.dress(one, pieces(content, name, gear));
            }
        }
    }

    pub(super) fn monsters_near(&self) -> Vec<Entity> {
        let player = self.place(self.game.player).unwrap_or_default();
        (self.game.ecs.mobs.iter())
            .filter(|(_, mob)| mob.kind == self.monster)
            .map(|(entity, _)| entity)
            .filter(|&entity| (self.place(entity)).is_some_and(|at| at.distance(player) < NEAR))
            .collect()
    }

    /// Up on a flat place, the player walks in circles with this team, for so many ticks.
    pub fn cost(&mut self, content: &Content, team: &[&str], ticks: u32) -> Option<Cost> {
        let stone = content.blocks.key(&"strata:stone".parse().ok()?)?;
        let feet = self.place(self.game.player)?.floor();
        let (side, up) = PLATFORM;
        let middle = feet + DVec3::new(0.5, f64::from(up) + 1.0, 0.5);
        for (x, z) in (-side..=side).flat_map(|x| (-side..=side).map(move |z| (x, z))) {
            let at = BlockPos::new(feet.x as i32 + x, feet.y as i32 + up, feet.z as i32 + z);
            self.loader.set_block(at, stone);
        }
        self.game.set_companion_limit(Some(team.len() as u32));
        let (radius, speed) = ROUND;
        let mut spent = Vec::new();
        for tick in 0..ticks {
            let angle = f64::from(tick) * speed / 20.0 / radius;
            let at = middle + DVec3::new(angle.cos(), 0.0, angle.sin()) * radius;
            if let Some(body) = self.game.ecs.bodies.get_mut(self.game.player) {
                (body.position, body.velocity) = (at, DVec3::ZERO);
                body.on_ground = true;
            }
            if tick == 0 {
                self.befriend(content, team, Gear::None);
            }
            let start = Instant::now();
            self.live();
            spent.push(start.elapsed());
        }
        spent.sort();
        Some(Cost {
            mean: spent.iter().sum::<Duration>() / ticks.max(1),
            worst: *spent.get(spent.len() * 99 / 100)?,
        })
    }
}

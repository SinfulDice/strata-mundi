//! Leading animals (`strata_core::leash`): held, they walk after the player; tied, they stay
//! around their post. Past its length the leash pulls their body, which no wall lets
//! through; farther still, it comes off and falls there. A creature that goes, however it
//! goes, leaves its leash behind (`Game::remove_mob`).

use super::Game;
use crate::ecs::{Aim, Entity, Mob};
use crate::loader::ColumnLoader;
use crate::save::{SavedData, SavedValue};
use glam::DVec3;
use strata_core::content::ItemId;
use strata_core::coords::BlockPos;
use strata_core::inventory::ItemStack;
use strata_core::leash::Leash;
use strata_core::survival::engine;
use strata_protocol::{GameMode, LeashEnd, LeashView};

/// Led back, it stops at this part of the distance that set it off.
const CLOSE: f64 = 0.6;
/// Blocks per second given by each block past the length, and at most.
const PULL: f64 = 2.5;
const STRONGEST: f64 = 6.0;

/// The leash an animal is on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tether {
    pub item: ItemId,
    /// Where it is tied; in the hand of the player without it.
    pub post: Option<BlockPos>,
    /// From a creative hand, which lost nothing: it leaves nothing.
    pub free: bool,
    /// On its way back to the other end.
    pub led: bool,
}

impl Tether {
    pub fn view(&self) -> LeashView {
        LeashView {
            item: self.item,
            end: self.post.map_or(LeashEnd::Yours, LeashEnd::Post),
        }
    }
}

impl Game {
    pub(in crate::game) fn tether(&self, entity: Entity) -> Option<Tether> {
        self.ecs.mobs.get(entity)?.tether
    }

    pub(in crate::game) fn is_led(&self, entity: Entity) -> bool {
        self.tether(entity).is_some_and(|tether| tether.led)
    }

    /// Whether `holder` has the other end of the leash of `entity` in hand.
    pub(in crate::game) fn leads(&self, holder: Entity, entity: Entity) -> bool {
        let held = |tether: Tether| tether.post.is_none();
        holder == self.player && self.tether(entity).is_some_and(held)
    }

    pub(super) fn is_leash(&self, item: ItemId) -> bool {
        self.rules.husbandry.leashes.contains_key(&item)
    }

    /// Puts the leash in hand on it.
    pub(super) fn leash_mob(&mut self, entity: Entity, item: ItemId) -> bool {
        let leads = self.is_leash(item)
            && self.livestock_of(entity).is_some_and(|kind| kind.leashable)
            && self.tether(entity).is_none();
        let free = self.is_creative();
        let Some(mob) = self.ecs.mobs.get_mut(entity).filter(|_| leads) else {
            return false;
        };
        mob.tether = Some(Tether {
            item,
            post: None,
            free,
            led: false,
        });
        self.keep(entity);
        self.consume_held();
        true
    }

    /// Takes the leash off, back into the hands of the player.
    pub(super) fn unleash(&mut self, entity: Entity) -> bool {
        let Some(tether) = self.take_tether(entity) else {
            return false;
        };
        let left = (self.leash_stack(tether)).and_then(|stack| self.give(stack));
        self.throw_all(left);
        true
    }

    fn take_tether(&mut self, entity: Entity) -> Option<Tether> {
        self.ecs.mobs.get_mut(entity)?.tether.take()
    }

    fn leash_stack(&self, tether: Tether) -> Option<ItemStack> {
        (!tether.free).then(|| ItemStack::new(tether.item, 1, &self.rules))
    }

    /// The leash falls where the animal is.
    pub(in crate::game) fn drop_leash(&mut self, entity: Entity) {
        let at = self.middle_of(entity);
        let stack = (self.take_tether(entity)).and_then(|tether| self.leash_stack(tether));
        if let Some(at) = at {
            self.spill(stack, at);
        }
    }

    /// Right click on a post: ties there the animals led, or takes back in hand those tied.
    pub(in crate::game) fn use_post(&mut self, loader: &ColumnLoader, pos: BlockPos) -> bool {
        let Some(block) = loader.block(pos) else {
            return false;
        };
        let leashes = self.rules.husbandry.leashes.clone();
        let suits = |tether: &Tether| {
            let leash = leashes.get(&tether.item);
            leash.is_some_and(|leash| leash.posts.contains(&block))
        };
        let on_leash = |wanted: Option<BlockPos>| -> Vec<Entity> {
            (self.ecs.mobs.iter())
                .filter(|(_, mob)| mob.tether.is_some_and(|t| t.post == wanted && suits(&t)))
                .map(|(entity, _)| entity)
                .collect()
        };
        let led = on_leash(None);
        let (whom, post) = match led.is_empty() {
            false => (led, Some(pos)),
            true => (on_leash(Some(pos)), None),
        };
        if whom.is_empty() || !self.in_reach(pos) || !self.take_action() {
            return false;
        }
        for entity in whom {
            if let Some(tether) = self.tether_mut(entity) {
                (tether.post, tether.led) = (post, false);
            }
        }
        true
    }

    fn tether_mut(&mut self, entity: Entity) -> Option<&mut Tether> {
        self.ecs.mobs.get_mut(entity)?.tether.as_mut()
    }

    pub(super) fn leash_tick(&mut self, loader: &ColumnLoader) {
        let leashed: Vec<(Entity, Tether)> = (self.ecs.mobs.iter())
            .filter(|(_, mob)| mob.awake)
            .filter_map(|(entity, mob)| Some((entity, mob.tether?)))
            .collect();
        for (entity, tether) in leashed {
            let leash = self.rules.husbandry.leashes.get(&tether.item).cloned();
            let (Some(leash), Some(at)) = (leash, self.ecs.bodies.get(entity)) else {
                continue;
            };
            let at = at.position;
            match self.other_end(&tether, &leash, loader) {
                End::Unknown => {}
                End::At(end) if end.distance(at) <= leash.breaks => {
                    self.lead(entity, (tether, &leash), (at, end));
                }
                End::At(_) | End::Gone => self.drop_leash(entity),
            }
        }
    }

    fn other_end(&self, tether: &Tether, leash: &Leash, loader: &ColumnLoader) -> End {
        let Some(post) = tether.post else {
            let holds = self.mode() != GameMode::Spectator && !self.is_dead();
            let body = self.player_body().filter(|_| holds);
            return body.map_or(End::Gone, |body| End::At(body.position));
        };
        match loader.block(post) {
            None => End::Unknown,
            Some(block) if leash.posts.contains(&block) => {
                let corner = DVec3::new(f64::from(post.x), f64::from(post.y), f64::from(post.z));
                End::At(corner + DVec3::new(0.5, 0.0, 0.5))
            }
            Some(_) => End::Gone,
        }
    }

    /// Walks it towards the other end when it is too far, and pulls it past the length.
    fn lead(
        &mut self,
        entity: Entity,
        (tether, leash): (Tether, &Leash),
        (at, end): (DVec3, DVec3),
    ) {
        let away = end.distance(at);
        let roams = match tether.post {
            Some(_) => leash.length,
            None => leash.slack,
        };
        let within = roams * CLOSE;
        let led = away > if tether.led { within + 0.5 } else { roams };
        if led != tether.led {
            if let Some(tether) = self.tether_mut(entity) {
                tether.led = led;
            }
            self.hold_mind(entity);
        }
        if led {
            let aim = match tether.post {
                Some(_) => Aim::Place { at: end, within },
                None => Aim::Entity {
                    entity: self.player,
                    within,
                },
            };
            self.mob_go(entity, aim, away > (roams + leash.length) / 2.0);
        }
        let over = away - leash.length;
        if let Some(body) = self.ecs.bodies.get_mut(entity).filter(|_| over > 0.0) {
            let towards = (end - at) / away;
            let wanted = (over * PULL).min(STRONGEST);
            let missing = wanted - body.velocity.dot(towards);
            body.velocity += towards * missing.max(0.0);
        }
    }

    /// Its column goes away. In the hand of the player, the leash stays with them.
    pub(in crate::game) fn part_with_leash(&mut self, entity: Entity) {
        if self.tether(entity).is_some_and(|t| t.post.is_none()) {
            self.unleash(entity);
        }
    }
}

enum End {
    At(DVec3),
    /// Its column is not there.
    Unknown,
    Gone,
}

const ITEM: &str = "leash";
const POST: &str = "leash_post";
const FREE: &str = "leash_free";

impl Game {
    /// `data` with the leash of `mob`; one from a pack that is gone stays as it was.
    pub(super) fn save_tether(&self, mob: &Mob, data: &mut SavedData) {
        let Some(tether) = mob.tether else {
            if self.leash_in(data).is_some() {
                for key in [ITEM, POST, FREE] {
                    data.0.remove(&engine(key));
                }
            }
            return;
        };
        let Some(id) = self.rules.items().identifier(tether.item) else {
            return;
        };
        let int = |value: i32| SavedValue::Int(value.into());
        let post = tether
            .post
            .map(|at| SavedValue::List([at.x, at.y, at.z].map(int).to_vec()));
        let values = [
            (ITEM, Some(SavedValue::Id(id.clone()))),
            (POST, post),
            (FREE, tether.free.then_some(SavedValue::Int(1))),
        ];
        for (key, value) in values {
            match value {
                Some(value) => data.0.insert(engine(key), value),
                None => data.0.remove(&engine(key)),
            };
        }
    }

    pub(super) fn tether_from(&self, data: &SavedData) -> Option<Tether> {
        let coordinate = |value: &SavedValue| match value {
            SavedValue::Int(value) => i32::try_from(*value).ok(),
            _ => None,
        };
        let post = match data.0.get(&engine(POST)) {
            Some(SavedValue::List(at)) => match at.as_slice() {
                [x, y, z] => Some(BlockPos::new(
                    coordinate(x)?,
                    coordinate(y)?,
                    coordinate(z)?,
                )),
                _ => None,
            },
            _ => None,
        };
        Some(Tether {
            item: self.leash_in(data)?,
            post,
            free: data.0.contains_key(&engine(FREE)),
            led: false,
        })
    }

    fn leash_in(&self, data: &SavedData) -> Option<ItemId> {
        let Some(SavedValue::Id(id)) = data.0.get(&engine(ITEM)) else {
            return None;
        };
        let item = self.rules.items().key(id)?;
        self.rules
            .husbandry
            .leashes
            .contains_key(&item)
            .then_some(item)
    }
}

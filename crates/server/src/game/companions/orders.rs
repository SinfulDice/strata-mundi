//! What companions are told, and how many of them may go along.

use super::away::Absence;
use super::{Game, Order, WATCH};
use crate::ecs::Entity;
use crate::game::minds::ticks;
use glam::DVec3;
use strata_core::content::Instrument;
use strata_protocol::{CompanionKey, CompanionRequest};

/// Blocks a voice reaches, and those within which the ones seated get up for an order to
/// all.
const VOICE: f64 = 48.0;
const NEAR: f64 = 16.0;
/// Seconds one told to attack stands still without a blow before it gives up, and how far it
/// goes meanwhile, in blocks.
const GIVES_UP: f32 = 5.0;
const MOVES: f64 = 1.5;
/// Seconds without a blow after which it gives up, however much it runs about.
const GIVES_UP_CHASING: f32 = 20.0;

/// Where one told to attack stands, since when, and when a blow of its last landed (or it
/// began).
#[derive(Debug)]
pub(super) struct Stall {
    one: Entity,
    target: Entity,
    at: DVec3,
    since: u64,
    landed: u64,
    seen: u64,
}

impl Game {
    pub(in crate::game) fn companion_limit(&self) -> u32 {
        let limit = self.companions.limit;
        limit.unwrap_or(self.rules.companions.active)
    }

    pub(super) fn has_room_for_one(&self) -> bool {
        self.active_count() < self.companion_limit()
    }

    /// Those on their way back count: they are expected.
    fn active_count(&self) -> u32 {
        let coming = (self.companions.away.iter())
            .filter(|one| one.absence == Absence::Lost && !self.is_young_away(one));
        (self.active_ones().len() + coming.count()) as u32
    }

    pub fn companion_request(&mut self, request: CompanionRequest) {
        if self.owner_place().is_none() {
            return;
        }
        match request {
            CompanionRequest::Order {
                whom,
                order,
                target,
            } => {
                let target = target.map(|id| Entity::from_bits(id.0));
                match whom {
                    Some(CompanionKey::Here(id)) => {
                        let one = Entity::from_bits(id.0);
                        if self.hears(one) {
                            self.command(&[one], order, target);
                        }
                    }
                    Some(CompanionKey::Away(_)) => {}
                    None => self.command_all(order, target),
                }
            }
            CompanionRequest::Whistle => self.whistle(),
            CompanionRequest::PutAway(CompanionKey::Here(id)) => {
                self.put_away(Entity::from_bits(id.0));
            }
            CompanionRequest::Call(CompanionKey::Away(id)) => self.call_back(id),
            CompanionRequest::PutAway(_) | CompanionRequest::Call(_) => {}
        }
    }

    pub(super) fn hears(&self, entity: Entity) -> bool {
        self.is_companion(entity) && self.is_within_voice(entity, VOICE)
    }

    fn is_within_voice(&self, entity: Entity, reach: f64) -> bool {
        let body = self.ecs.bodies.get(entity);
        (self.owner_of(entity) == Some(self.player))
            && (self.owner_place().zip(body))
                .is_some_and(|(owner, body)| owner.distance(body.position) <= reach)
    }

    /// Those seated within `reach`, the nearest first.
    fn seated(&self, reach: f64) -> Vec<Entity> {
        let owner = self.owner_place().unwrap_or_default();
        let mut seated: Vec<(f64, Entity)> = (self.ecs.mobs.iter())
            .filter(|(_, mob)| mob.rearing.tame && mob.rearing.order == Order::Stay)
            .map(|(entity, _)| entity)
            .filter(|&one| self.is_companion(one) && self.is_within_voice(one, reach))
            .filter_map(|one| Some((self.ecs.bodies.get(one)?.position.distance(owner), one)))
            .collect();
        seated.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        seated.into_iter().map(|(_, entity)| entity).collect()
    }

    /// To those that go along; or else to those seated near, as many as may.
    fn command_all(&mut self, order: Order, target: Option<Entity>) {
        let mut all = self.active_ones();
        if all.is_empty() && order != Order::Stay {
            all = self.seated(NEAR);
            all.truncate(self.companion_limit() as usize);
        }
        if all.is_empty() {
            return self.tell_player(false, "companion-nobody", &[]);
        }
        self.command(&all, order, target);
    }

    fn command(&mut self, all: &[Entity], order: Order, target: Option<Entity>) {
        if order != Order::Attack {
            for &one in all {
                if !self.tell(one, order) {
                    return;
                }
            }
            return;
        }
        let fighters: Vec<Entity> = (all.iter().copied())
            .filter(|&one| self.can_fight(one))
            .collect();
        if fighters.is_empty() {
            return self.tell_player(false, "companion-no-fighter", &[]);
        }
        let Some(target) = target.or_else(|| self.last_foe()) else {
            return self.tell_player(false, "companion-no-target", &[]);
        };
        if !self.may_be_target(target) {
            return self.tell_player(false, "companion-spares", &[]);
        }
        for one in fighters {
            // One told to keep still or away would do nothing.
            let holds = matches!(self.order_of(one), Order::Stay | Order::StandBack);
            if holds && !self.tell(one, Order::Follow) {
                return;
            }
            // Told again, it tries again from the start.
            self.companions.stalled.retain(|stall| stall.one != one);
            if let Some(rearing) = self.rearing_mut(one) {
                rearing.target = Some(target);
            }
        }
        self.point_out(target);
    }

    fn can_fight(&self, entity: Entity) -> bool {
        let kind = self.ecs.mobs.get(entity).map(|mob| mob.kind);
        let mind = kind.and_then(|kind| self.rules.entity(kind)?.mind.as_ref());
        mind.is_some_and(|mind| mind.fights())
    }

    fn may_be_target(&self, target: Entity) -> bool {
        let chase = self.rules.companions.chase;
        let fair = (self.ecs.mobs.get(target)).is_some_and(|mob| {
            let hostile = self.rules.mob(mob.kind).is_some_and(|def| def.hostile);
            !mob.rearing.tame && (hostile || !mob.is_kept())
        });
        let near = (self.owner_place().zip(self.ecs.bodies.get(target)))
            .is_some_and(|(owner, body)| owner.distance(body.position) <= chase);
        fair && near && self.is_there(target)
    }

    /// Gives one its order; `false` when too many would go along.
    pub(in crate::game) fn tell(&mut self, entity: Entity, order: Order) -> bool {
        let gets_up = order != Order::Stay && self.is_companion(entity) && !self.is_active(entity);
        if gets_up && !self.has_room_for_one() {
            self.tell_limit("companion-limit");
            return false;
        }
        if let Some(rearing) = self.rearing_mut(entity) {
            (rearing.order, rearing.target) = (order, None);
        }
        true
    }

    pub(super) fn tell_limit(&mut self, key: &str) {
        let limit = self.companion_limit().to_string();
        self.tell_player(false, key, &[("limit", limit)]);
    }

    /// It has just been won over: it goes along if it may, and waits otherwise. Too young,
    /// it takes nobody's place yet.
    pub(in crate::game) fn welcome(&mut self, entity: Entity) {
        if !self.is_attached(entity) {
            return;
        }
        let species = self.species_key(entity);
        self.count("tamed", 1);
        if !self.is_companion(entity) || self.active_count() <= self.companion_limit() {
            return self.tell_player(true, "companion-new", &[("species", species)]);
        }
        self.tell(entity, Order::Stay);
        self.tell_limit("companion-waits");
    }

    /// One grew up or the world changed its mind: the last ones of too many sit down.
    pub(super) fn keep_to_limit(&mut self) {
        let limit = self.companion_limit();
        let mut extra = self.active_count().saturating_sub(limit);
        if extra == 0 {
            return;
        }
        self.tell_limit("companion-waits");
        for one in self.active_ones().into_iter().rev() {
            if extra == 0 {
                return;
            }
            extra -= 1;
            self.tell(one, Order::Stay);
        }
        for one in &mut self.companions.away {
            if extra > 0 && one.absence == Absence::Lost {
                extra -= 1;
                one.absence = Absence::Resting(0);
            }
        }
    }

    /// Those whose target is gone, too far, lost from sight, or where no way leads take
    /// their order again.
    pub(super) fn end_attacks(&mut self) {
        for one in self.active_ones() {
            let Some(target) = self.rearing(one).and_then(|rearing| rearing.target) else {
                continue;
            };
            let knows = (self.ecs.thoughts.get(one)).is_some_and(|t| t.of(target).is_some());
            let goes_on = knows
                && self.is_there(target)
                && !self.holds_back(one, target, (false, true))
                && !self.is_stalled(one, target);
            if goes_on {
                continue;
            }
            self.companions.stalled.retain(|stall| stall.one != one);
            if let Some(rearing) = self.rearing_mut(one) {
                rearing.target = None;
            }
        }
    }

    /// Whether it has stood still for a while without a blow landed: something keeps it from
    /// its target.
    fn is_stalled(&mut self, one: Entity, target: Entity) -> bool {
        let Some(at) = self.ecs.bodies.get(one).map(|body| body.position) else {
            return true;
        };
        let now = self.tick;
        let stalled = &mut self.companions.stalled;
        // Those that stopped attacking are no longer looked at.
        stalled.retain(|stall| now.saturating_sub(stall.seen) <= 2 * WATCH);
        let stall = stalled.iter_mut().find(|stall| stall.one == one);
        let Some(stall) = stall.filter(|stall| stall.target == target) else {
            stalled.retain(|stall| stall.one != one);
            stalled.push(Stall {
                one,
                target,
                at,
                since: now,
                landed: now,
                seen: now,
            });
            return false;
        };
        stall.seen = now;
        if stall.at.distance(at) > MOVES || stall.landed > stall.since {
            (stall.at, stall.since) = (at, now);
        }
        now - stall.since > ticks(GIVES_UP) || now - stall.landed > ticks(GIVES_UP_CHASING)
    }

    /// A blow of `one` landed on `target`.
    pub(in crate::game) fn note_landed(&mut self, one: Entity, target: Entity) {
        let now = self.tick;
        let mut stalled = self.companions.stalled.iter_mut();
        if let Some(stall) = stalled.find(|stall| stall.one == one && stall.target == target) {
            stall.landed = now;
        }
    }

    pub(super) fn carries_whistle(&self) -> bool {
        let stacks = self.ecs.inventories.get(self.player);
        stacks.is_some_and(|inventory| {
            (inventory.slots.slots.iter().flatten()).any(|stack| self.is_whistle(stack.item))
        })
    }

    fn is_whistle(&self, item: strata_core::content::ItemId) -> bool {
        let item = self.rules.items().get(item);
        item.is_some_and(|item| item.utility.instrument == Some(Instrument::Whistle))
    }

    /// Everyone comes, as many as may: first those that wait near, then those away.
    fn whistle(&mut self) {
        if !self.carries_whistle() {
            return self.tell_player(false, "companion-no-whistle", &[]);
        }
        if !self.take_action() {
            return;
        }
        let before = self.active_count();
        for one in self.seated(VOICE) {
            if !self.has_room_for_one() {
                break;
            }
            self.tell(one, Order::Follow);
        }
        let calm = self.is_calm();
        let mut room = self.companion_limit().saturating_sub(self.active_count());
        let mut barred = false;
        for one in &mut self.companions.away {
            if matches!(one.absence, Absence::PutAway | Absence::Resting(0)) && room > 0 {
                barred |= !calm;
                if calm {
                    one.absence = Absence::Lost;
                    room -= 1;
                }
            }
        }
        if barred {
            self.tell_player(false, "companion-fighting", &[]);
        } else if self.active_count() == 0 {
            self.tell_player(false, "companion-nobody", &[]);
        } else if self.active_count() == before {
            self.tell_player(true, "companion-all-here", &[]);
        }
    }
}

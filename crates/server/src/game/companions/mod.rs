//! Companions: tamed creatures that go along with their owner (`strata_core::companion`).
//! `orders`: what they are told, and how many may go along. `foes`: who they fight. `away`:
//! those with no entity, put away, lost or beaten, and how they come back. `view`: what the
//! client shows of them. What some do for their owner is in `minds/aid`.
//!
//! What each species does is in its mind; nothing here knows any of them.

mod away;
mod foes;
mod orders;
mod view;

pub use away::{Absence, Away};

use super::Game;
use crate::clock::TICKS_PER_SECOND;
use crate::ecs::{Entity, Rearing};
use crate::game::mobs::known_deed;
use crate::loader::ColumnLoader;
use foes::Foe;
use orders::Stall;
use strata_core::companion::{CompanionDef, Order};
use strata_core::companion_gear::Deed;
use strata_protocol::commands::Feedback;
use strata_protocol::{CompanionsView, ServerMessage};

/// Ticks between two looks at the dangers around the owner, and at what the client shows.
const WATCH: u64 = 10;
const SECOND: u64 = TICKS_PER_SECOND as u64;

#[derive(Debug)]
pub struct Companions {
    /// World options: how many go along at once (`None`: as the packs say), and whether one
    /// beaten only rests.
    limit: Option<u32>,
    rest: bool,
    foes: Vec<Foe>,
    stalled: Vec<Stall>,
    /// No one comes back beside their owner before this tick.
    troubled_until: u64,
    away: Vec<Away>,
    next_id: u32,
    sent: CompanionsView,
}

impl Default for Companions {
    fn default() -> Self {
        Self {
            limit: None,
            rest: true,
            foes: Vec::new(),
            stalled: Vec::new(),
            troubled_until: 0,
            away: Vec::new(),
            next_id: 0,
            sent: CompanionsView::default(),
        }
    }
}

impl Game {
    /// World option: how many companions go along at once.
    pub fn set_companion_limit(&mut self, limit: Option<u32>) {
        self.companions.limit = limit;
    }

    /// World option: companions beaten rest at home instead of dying.
    pub fn set_companions_rest(&mut self, rest: bool) {
        self.companions.rest = rest;
    }

    fn companion_def(&self, entity: Entity) -> Option<&CompanionDef> {
        self.livestock_of(entity)?
            .taming
            .as_ref()?
            .companion
            .as_ref()
    }

    /// Of a species that goes along with its owner, and has one; maybe too young for more.
    fn is_attached(&self, entity: Entity) -> bool {
        self.is_tame(entity) && self.companion_def(entity).is_some()
    }

    /// One that takes orders: grown up, with an owner.
    pub(super) fn is_companion(&self, entity: Entity) -> bool {
        self.is_attached(entity) && self.rearing(entity).is_some_and(|r| !r.is_young())
    }

    pub(super) fn order_of(&self, entity: Entity) -> Order {
        self.rearing(entity).map(|r| r.order).unwrap_or_default()
    }

    /// Going along with its owner now.
    pub(super) fn is_active(&self, entity: Entity) -> bool {
        self.is_companion(entity) && self.order_of(entity) != Order::Stay
    }

    /// Both going along with the same owner.
    pub(super) fn are_comrades(&self, one: Entity, other: Entity) -> bool {
        one != other
            && self.is_active(one)
            && self.is_active(other)
            && self.owner_of(one) == self.owner_of(other)
    }

    fn active_ones(&self) -> Vec<Entity> {
        (self.ecs.mobs.iter())
            .filter(|(_, mob)| mob.rearing.tame)
            .map(|(entity, _)| entity)
            .filter(|&entity| self.is_active(entity))
            .collect()
    }

    pub(super) fn companions_tick(&mut self, loader: &mut ColumnLoader) {
        if self.tick.is_multiple_of(WATCH) {
            self.watch_foes(loader);
            self.end_attacks();
            self.watch_companions();
            self.report_companions();
        }
        if self.tick % SECOND == 5 {
            self.keep_to_limit();
            self.rest_away();
            self.bring_back(loader);
        }
    }

    /// What those that go along wear is better understood with time, like one's own armour.
    pub(super) fn study_companion_gear(&mut self) {
        for one in self.active_ones() {
            self.study_tack(one);
        }
    }

    /// Seen running, or shining, beside its owner.
    fn watch_companions(&mut self) {
        for one in self.active_ones() {
            let runs = (self.ecs.trips.get(one)).is_some_and(|trip| trip.run);
            let speed = if runs { Rearing::SPEED } else { 0 };
            self.learn_of(one, speed | known_deed(Deed::Shines));
        }
    }

    fn tell_player(&mut self, good: bool, key: &str, args: &[(&str, String)]) {
        let told = match good {
            true => Feedback::ok(key, args),
            false => Feedback::error(key, args),
        };
        self.messages.push(ServerMessage::Notice(told));
    }

    /// Its species, to be translated by the client.
    fn species_key(&self, entity: Entity) -> String {
        let kind = self.ecs.mobs.get(entity).map(|mob| mob.kind);
        (kind.and_then(|kind| self.rules.entities.identifier(kind)))
            .map_or_else(String::new, |id| id.translation_key("entity"))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod aid_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod away_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod fetch_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod gear_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod lasting_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod order_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod relay_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(in crate::game) mod species_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod stall_tests;

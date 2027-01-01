//! Beds: put down in two halves, used (right click) to set the respawn point and, at
//! night with no danger around, to sleep until the morning. A bed broken or obstructed
//! sends the player back to the world's spawn point, with a message.

use super::Game;
use crate::loader::{Bounded, ColumnLoader};
use glam::DVec3;
use strata_core::content::{BedHalf, BlockId, Face, Form};
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::survival::Comfort;
use strata_core::updates::BlockChange;
use strata_protocol::ServerMessage;
use strata_protocol::commands::Feedback;

const SIDES: [Face; 4] = [Face::North, Face::South, Face::East, Face::West];

impl Game {
    /// The foot of the bed the player comes back to, if it lies in this dimension.
    pub fn bed(&self) -> Option<BlockPos> {
        let (dimension, foot) = self.bed.as_ref()?;
        (*dimension == self.dimension).then_some(*foot)
    }

    /// The bed to save: its dimension and foot (none in a world without dimension).
    pub fn respawn_bed(&self) -> Option<(Identifier, BlockPos)> {
        let (dimension, foot) = self.bed.as_ref()?;
        Some((dimension.clone()?, *foot))
    }

    pub fn set_bed(&mut self, bed: Option<(Identifier, BlockPos)>) {
        self.bed = bed.map(|(dimension, foot)| (Some(dimension), foot));
        self.landmarks_stale = true;
    }

    pub(super) fn notice(&mut self, key: &str) {
        self.messages
            .push(ServerMessage::Notice(Feedback::ok(key, &[])));
    }

    /// Right click on a bed half at `pos`; `false` if it is no bed.
    pub(super) fn use_bed(&mut self, loader: &ColumnLoader, pos: BlockPos) -> bool {
        let Some(half) = loader.block(pos).and_then(|b| self.rules.beds.get(b)) else {
            return false;
        };
        let foot = half.foot(pos);
        if !self.near_sleeping_place(pos) || !self.take_action() {
            return true;
        }
        if self.bed() != Some(foot) {
            self.bed = Some((self.dimension.clone(), foot));
            self.landmarks_stale = true;
            self.notice("bed-set");
        }
        self.try_sleep(foot);
        true
    }

    /// Within reach of a bed, a tent or a sleeping bag at `pos` (a message otherwise).
    pub(super) fn near_sleeping_place(&mut self, pos: BlockPos) -> bool {
        let reach = self.rules.survival.rules.sleep.reach;
        let near = self.player_body().is_some_and(|body| {
            let centre = DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z)) + 0.5;
            body.eyes().distance(centre) <= reach + 0.5
        });
        if !near {
            self.notice("bed-too-far");
        }
        near
    }

    /// Sleeps at `at` if it is night and nothing dangerous is near (a message otherwise).
    pub(super) fn try_sleep(&mut self, at: BlockPos) {
        let rules = self.rules.survival.rules.sleep.clone();
        if self.daylight > rules.max_daylight {
            self.notice("bed-too-early");
        } else if self.danger_near(at, rules.danger_radius) {
            self.notice("bed-danger");
        } else if !self.is_creative() {
            self.fall_asleep(at);
        }
    }

    /// A hostile creature close to `at`.
    pub(super) fn danger_near(&self, at: BlockPos, radius: f64) -> bool {
        let centre = DVec3::new(f64::from(at.x), f64::from(at.y), f64::from(at.z)) + 0.5;
        self.ecs.mobs.iter().any(|(entity, mob)| {
            let hostile = (self.rules.mob(mob.kind)).is_some_and(|def| def.hostile);
            let close = (self.ecs.bodies.get(entity))
                .is_some_and(|body| body.position.distance(centre) <= radius);
            hostile && close
        })
    }

    fn fall_asleep(&mut self, foot: BlockPos) {
        self.leave_mount(self.player);
        if let Some(control) = self.ecs.controls.get_mut(self.player) {
            control.sleeping = Some((foot, 0));
            self.messages.push(ServerMessage::Sleeping(true));
        }
    }

    /// Out of bed (moved, hurt, or the morning came).
    pub(super) fn wake_up(&mut self) {
        let awake = (self.ecs.controls.get_mut(self.player))
            .and_then(|control| control.sleeping.take())
            .is_none();
        if !awake {
            self.messages.push(ServerMessage::Sleeping(false));
        }
    }

    /// Counts the night in bed; once every player has slept long enough, the morning is
    /// due (`take_morning`) and they wake (a sleeping bag rolls itself up). The bed gone
    /// wakes the sleeper.
    pub(super) fn sleep_tick(&mut self, loader: &mut ColumnLoader) -> Vec<BlockChange> {
        let needed = self.rules.survival.rules.sleep.ticks;
        let Some((foot, slept)) = self.ecs.controls.get(self.player).and_then(|c| c.sleeping)
        else {
            return Vec::new();
        };
        let spot = loader.block(foot).and_then(|b| self.rules.sleeping_spot(b));
        if spot.is_none() && !self.bed_whole(loader, foot) {
            self.wake_up();
            return Vec::new();
        }
        let slept = slept.saturating_add(1);
        if let Some(control) = self.ecs.controls.get_mut(self.player) {
            control.sleeping = Some((foot, slept));
        }
        if slept < needed {
            return Vec::new();
        }
        self.morning_due = true;
        self.count("nights_slept", 1);
        let rested = Comfort {
            rested: true,
            ..Comfort::default()
        };
        self.lift_curses(self.player, rested);
        let place = match spot {
            Some(_) => strata_core::advancement::SleepPlace::Shelter,
            None => strata_core::advancement::SleepPlace::Bed,
        };
        self.progress(strata_core::advancement::Event::Slept(place));
        self.wake_up();
        match spot {
            Some(spot) if spot.pack_up => self.pack_up(loader, foot),
            _ => Vec::new(),
        }
    }

    /// Whether the night was slept through since the last call (the server moves the
    /// time to the morning).
    pub fn take_morning(&mut self) -> bool {
        std::mem::take(&mut self.morning_due)
    }

    fn bed_whole(&self, loader: &ColumnLoader, foot: BlockPos) -> bool {
        let Some(block) = loader.block(foot) else {
            return false;
        };
        let Some(half) = self.rules.beds.get(block) else {
            return false;
        };
        let head = half.other_pos(foot);
        loader
            .block(head)
            .is_some_and(|other| self.rules.beds.is_whole(block, other))
    }

    /// Where the player comes back: beside their bed if it is whole and has room, at the
    /// starting camp's tent or the world's spawn point otherwise (with a message). A bed whose column is not loaded
    /// yet is checked once it arrives (`check_bed_arrival`): the player waits on it.
    pub(super) fn respawn_point(&mut self, loader: &ColumnLoader) -> DVec3 {
        let Some(foot) = self.bed() else {
            return self.camp_respawn(loader).unwrap_or(self.spawn);
        };
        if loader.block(foot).is_none() {
            self.bed_check = true;
            return feet_on(foot.neighbour(Face::Up));
        }
        self.spot_by_bed(loader, foot)
    }

    /// Beside the whole bed at `foot`, or the spawn point (the bed forgotten, a message).
    fn spot_by_bed(&mut self, loader: &ColumnLoader, foot: BlockPos) -> DVec3 {
        let spot = self
            .bed_whole(loader, foot)
            .then(|| self.room_around_bed(loader, foot))
            .flatten();
        match spot {
            Some(spot) => feet_on(spot),
            None => {
                self.bed = None;
                self.landmarks_stale = true;
                self.notice("bed-missing");
                self.camp_respawn(loader).unwrap_or(self.spawn)
            }
        }
    }

    /// The player came back on a bed out of the loaded world: once its column is there,
    /// they move beside it, or to the spawn point if it is gone or obstructed.
    pub(super) fn check_bed_arrival(&mut self, loader: &ColumnLoader) {
        let Some(foot) = self.bed().filter(|_| self.bed_check) else {
            self.bed_check = false;
            return;
        };
        if loader.block(foot).is_none() {
            return;
        }
        self.bed_check = false;
        let spot = self.spot_by_bed(loader, foot);
        if let Some(body) = self.ecs.bodies.get_mut(self.player) {
            body.position = spot;
            body.velocity = DVec3::ZERO;
        }
    }

    /// A cell for the feet beside the bed or on it, with room for the body.
    pub(super) fn room_around_bed(
        &self,
        loader: &ColumnLoader,
        foot: BlockPos,
    ) -> Option<BlockPos> {
        let head = loader
            .block(foot)
            .and_then(|b| self.rules.beds.get(b))?
            .other_pos(foot);
        let free = |pos: BlockPos| {
            loader
                .block(pos)
                .is_some_and(|block| !self.rules.is_solid(block))
        };
        let floor = |pos: BlockPos| {
            loader
                .block(pos.neighbour(Face::Down))
                .map(|block| self.rules.shape(block))
                .is_some_and(|shape| shape.holds(Face::Up) && !shape.overflows())
        };
        let beside = [foot, head]
            .into_iter()
            .flat_map(|half| SIDES.map(|side| half.neighbour(side)))
            .filter(|&pos| pos != foot && pos != head && floor(pos));
        let on_top = [foot, head].map(|half| half.neighbour(Face::Up));
        beside
            .chain(on_top)
            .find(|&pos| free(pos) && free(pos.neighbour(Face::Up)))
    }

    /// The other half of a bed foot or a door `variant` put down at `target`:
    /// `Some(None)` for other blocks, `None` when it has no room.
    pub(super) fn second_half(
        &self,
        loader: &ColumnLoader,
        target: BlockPos,
        variant: BlockId,
    ) -> Option<Option<(BlockPos, BlockId)>> {
        let door = self.rules.form(variant).and_then(Form::other_half);
        let bed = (self.rules.beds.get(variant)).map(|half| (half.other_pos(target), half.other));
        let second = door.map(|(side, other)| (target.neighbour(side), other));
        let Some((pos, other)) = second.or(bed) else {
            return Some(None);
        };
        let current = loader.block(pos)?;
        let room = (current == BlockId::AIR || self.rules.is_replaceable(current))
            && pos.is_valid(self.border)
            && !self.blocks_a_player(pos, other);
        room.then_some(Some((pos, other)))
    }

    /// A bed half gone takes the other with it (without loot: the half broken gives the
    /// bed back).
    pub(super) fn settle_beds(
        &mut self,
        loader: &mut ColumnLoader,
        from: usize,
        changes: &mut Vec<BlockChange>,
    ) {
        let beds = std::sync::Arc::clone(&self.rules.beds);
        let mut orphans = Vec::new();
        for &(pos, block) in &changes[from..] {
            if beds.get(block).is_some() {
                continue;
            }
            for side in SIDES {
                let near = pos.neighbour(side);
                let half: Option<BedHalf> = loader.block(near).and_then(|b| beds.get(b));
                let Some(half) = half.filter(|half| half.other_pos(near) == pos) else {
                    continue;
                };
                orphans.push(near);
                if self.bed() == Some(half.foot(near)) {
                    self.bed = None;
                    self.landmarks_stale = true;
                }
            }
        }
        let border = self.border;
        for pos in orphans {
            let mut world = Bounded { loader, border };
            self.updates
                .set_block(&mut world, pos, BlockId::AIR, changes);
        }
    }
}

/// Standing in the middle of `cell`.
fn feet_on(cell: BlockPos) -> DVec3 {
    DVec3::new(
        f64::from(cell.x) + 0.5,
        f64::from(cell.y),
        f64::from(cell.z) + 0.5,
    )
}

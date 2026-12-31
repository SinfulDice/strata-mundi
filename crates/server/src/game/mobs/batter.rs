//! Creatures that break down the doors shut before who they hunt (`batters` in `path`),
//! where the world lets them. Cracks and thumps tell of it long before the door gives way.

use super::Game;
use crate::ecs::Entity;
use crate::loader::ColumnLoader;
use std::collections::BTreeMap;
use strata_core::content::BlockId;
use strata_core::coords::BlockPos;
use strata_core::mind::Noise;
use strata_core::spawning::MonsterDoors;
use strata_core::updates::BlockChange;
use strata_protocol::{EntityAction, NetEntity, ServerMessage};

/// Ticks between two thumps.
const THUMP: u32 = 20;
/// Left alone for so many ticks, a door is whole again.
const LEFT: u64 = 60;
/// How often the cracks are told, in ticks.
const TOLD: u32 = 5;

/// The doors under attack, by their lower half.
#[derive(Default)]
pub(crate) struct Battered {
    allowed: MonsterDoors,
    doors: BTreeMap<BlockPos, Blows>,
}

struct Blows {
    /// Ticks it has been struck, however many strike it together.
    taken: u32,
    last: u64,
    /// Under whose name the cracks are told.
    breaker: NetEntity,
}

impl Game {
    /// World option: whether monsters break down doors.
    pub fn set_monster_doors(&mut self, allowed: MonsterDoors) {
        self.battered.allowed = allowed;
    }

    /// The ticks this one takes to break down a door, if it would now.
    pub(super) fn batters(&self, entity: Entity) -> Option<(u32, f32)> {
        let allowed = match self.battered.allowed {
            MonsterDoors::Never => false,
            MonsterDoors::Hard => self.is_hard(),
            MonsterDoors::Always => true,
        };
        if !allowed || !self.creatures_change_blocks {
            return None;
        }
        let batters = self.mob_def(entity)?.path.batters?;
        let moves = self.ecs.thoughts.get(entity)?.moves.as_ref()?;
        moves.plan.whom?;
        let ticks = (batters.seconds / strata_core::physics::TICK as f32) as u32;
        Some((ticks.max(1), batters.cost))
    }

    pub(super) fn batter(
        &mut self,
        loader: &mut ColumnLoader,
        (entity, ticks): (Entity, u32),
        door: BlockPos,
        changes: &mut Vec<BlockChange>,
    ) {
        let door = self.foot_of(loader, door);
        let (tick, breaker) = (self.tick, entity.net());
        let blows = self.battered.doors.entry(door).or_insert(Blows {
            taken: 0,
            last: 0,
            breaker,
        });
        if blows.last == tick {
            return;
        }
        blows.last = tick;
        blows.taken += 1;
        let (taken, breaker) = (blows.taken, blows.breaker);
        if taken % THUMP == 1 {
            self.mob_acted(entity, EntityAction::Batter);
            if let Some(at) = self.ecs.bodies.get(entity).map(|body| body.position) {
                self.make_noise(Noise::Door, at, entity);
            }
        }
        if taken >= ticks {
            self.break_down(loader, door, changes);
        } else if taken % TOLD == 0 {
            let progress = Some((taken * 255 / ticks) as u8);
            self.messages.push(ServerMessage::Cracking {
                breaker,
                pos: door,
                progress,
            });
        }
    }

    fn break_down(
        &mut self,
        loader: &mut ColumnLoader,
        door: BlockPos,
        changes: &mut Vec<BlockChange>,
    ) {
        self.forget_door(door);
        let Some(block) = loader.block(door) else {
            return;
        };
        let loot = self.roll_loot_with(block, door, None);
        self.set_block(loader, door, BlockId::AIR, changes);
        self.spawn_loot(loot, door);
    }

    fn forget_door(&mut self, door: BlockPos) {
        if let Some(blows) = self.battered.doors.remove(&door) {
            self.messages.push(ServerMessage::Cracking {
                breaker: blows.breaker,
                pos: door,
                progress: None,
            });
        }
    }

    /// Doors nobody strikes any more.
    pub(super) fn mend_doors(&mut self) {
        let tick = self.tick;
        let left: Vec<BlockPos> = (self.battered.doors.iter())
            .filter(|(_, blows)| tick.saturating_sub(blows.last) > LEFT)
            .map(|(&door, _)| door)
            .collect();
        for door in left {
            self.forget_door(door);
        }
    }
}

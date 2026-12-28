//! What a dark room built by a player brings, among the real caves of the world.

use super::Wilds;
use crate::ecs::Entity;
use glam::{DVec3, IVec3};
use strata_core::content::Content;
use strata_core::coords::BlockPos;

/// Inside, in blocks, and how far from the player the nearest wall is.
const ROOM: IVec3 = IVec3::new(20, 3, 20);
const AWAY: i32 = 30;
/// Lived by day before counting: the caves around are full by then.
const BEFORE: u32 = 7200;
/// Ticks between two harvests.
const HARVEST: u32 = 200;

/// Monsters a minute, and how many there are elsewhere at the end.
#[derive(Debug, Clone, Copy)]
pub struct Harvest {
    pub a_minute: f32,
    pub outside: usize,
    pub covered: usize,
}

impl Wilds {
    /// A closed room of planks beside the player, who stays outside, by day or by night.
    pub fn farm(&mut self, content: &Content, night: bool, minutes: u32) -> Option<Harvest> {
        self.game.set_spawn(DVec3::new(4000.0, 100.0, 0.0));
        let planks = (content.blocks).key(&"strata:oak_planks".parse().ok()?)?;
        let feet = self.game.player_body()?.position.floor().as_ivec3();
        let low = feet + IVec3::new(AWAY, 1, -ROOM.z / 2);
        for x in -1..=ROOM.x {
            for y in -1..=ROOM.y {
                for z in -1..=ROOM.z {
                    let at = IVec3::new(x, y, z);
                    let inside = at.cmpge(IVec3::ZERO).all() && at.cmplt(ROOM).all();
                    let block = match inside {
                        true => strata_core::content::BlockId::AIR,
                        false => planks,
                    };
                    let at = low + at;
                    self.loader
                        .set_block(BlockPos::new(at.x, at.y, at.z), block);
                }
            }
        }
        self.set_night(night);
        (0..BEFORE).for_each(|_| self.live());
        self.harvest(low);
        let mut caught = 0;
        for _ in 0..minutes * 1200 / HARVEST {
            (0..HARVEST).for_each(|_| self.live());
            caught += self.harvest(low);
        }
        let census = self.census();
        Some(Harvest {
            a_minute: caught as f32 / minutes as f32,
            outside: census.outside,
            covered: census.monsters - census.outside,
        })
    }

    /// Takes away those in the room, as a farm does, and counts them.
    fn harvest(&mut self, low: IVec3) -> usize {
        let (low, high) = (low.as_dvec3(), (low + ROOM).as_dvec3());
        let monsters = self.game.ecs.mobs.iter();
        let monsters = monsters.filter(|(_, mob)| mob.kind == self.monster);
        let inside: Vec<Entity> = monsters
            .map(|(entity, _)| entity)
            .filter(|&entity| {
                (self.place(entity)).is_some_and(|at| at.cmpge(low).all() && at.cmplt(high).all())
            })
            .collect();
        for &entity in &inside {
            self.game.remove_mob(entity);
        }
        inside.len()
    }
}

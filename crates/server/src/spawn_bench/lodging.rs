//! Where the player of a simulation spends the night.

use super::Wilds;
use glam::DVec3;
use strata_core::content::{BlockId, Content};
use strata_core::coords::BlockPos;

/// The camp of someone at home, around where they stand, without a wall.
const HOME: [(i32, i32, &str); 6] = [
    (4, 4, "strata:torch"),
    (-4, 4, "strata:torch"),
    (4, -4, "strata:torch"),
    (-4, -4, "strata:torch"),
    (3, 0, "strata:chest"),
    (-3, 0, "strata:crafting_table"),
];
/// Half the side of the house around that camp, walls included, and its height.
const HOUSE: (i32, i32) = (5, 4);
/// Heights at which a cave is looked for, and how far from where the world begins.
const DEEP: (i32, i32) = (14, 52);
const WIDE: i32 = 90;
/// Blocks between two places looked at, and how many of the cells around must be free.
const STEP: usize = 3;
const ROOMY: usize = 60;
/// As far as the monsters come from, in blocks.
const CLEAR: f64 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lodging {
    Wild,
    Camp,
    House,
    /// A natural cave, dark or with a torch, where the player mines; by day.
    Cave,
    LitCave,
}

impl Lodging {
    pub fn is_a_cave(self) -> bool {
        matches!(self, Self::Cave | Self::LitCave)
    }
}

impl Wilds {
    /// Whether there was such a place.
    pub(super) fn lodge(&mut self, content: &Content, lodging: Lodging) -> bool {
        match lodging {
            Lodging::Wild => {}
            Lodging::Camp => self.settle_down(content),
            Lodging::House => self.move_in(content),
            Lodging::Cave | Lodging::LitCave => return self.go_down(content, lodging),
        }
        true
    }

    /// Those that gathered around the player while nothing could hurt them go away.
    pub(super) fn clear_around(&mut self) {
        let player = self.place(self.game.player).unwrap_or_default();
        let near: Vec<_> = (self.game.ecs.mobs.iter())
            .filter(|(_, mob)| self.is_monster(mob))
            .map(|(entity, _)| entity)
            .filter(|&entity| (self.place(entity)).is_some_and(|at| at.distance(player) < CLEAR))
            .collect();
        near.into_iter()
            .for_each(|entity| self.game.remove_mob(entity));
    }

    fn go_down(&mut self, content: &Content, lodging: Lodging) -> bool {
        let Some(cell) = self.find_a_cave() else {
            return false;
        };
        let feet = DVec3::new(cell.x.into(), cell.y.into(), cell.z.into());
        if let Some(body) = self.game.ecs.bodies.get_mut(self.game.player) {
            (body.position, body.velocity) = (feet + DVec3::new(0.5, 0.0, 0.5), DVec3::ZERO);
        }
        let torch = "strata:torch".parse().ok();
        if let Some(torch) = torch.and_then(|torch| content.blocks.key(&torch))
            && lodging == Lodging::LitCave
        {
            self.loader.set_block(cell, torch);
        }
        true
    }

    /// The nearest roomy cave, always the same in a world.
    fn find_a_cave(&self) -> Option<BlockPos> {
        let from = self.place(self.game.player)?.floor().as_ivec3();
        let across = || (-WIDE..=WIDE).step_by(STEP);
        let mut columns: Vec<(i32, i32)> = across()
            .flat_map(|x| across().map(move |z| (x, z)))
            .collect();
        columns.sort_by_key(|&(x, z)| (x * x + z * z, x, z));
        columns.into_iter().find_map(|(x, z)| {
            (DEEP.0..DEEP.1)
                .map(|y| BlockPos::new(from.x + x, y, from.z + z))
                .find(|&cell| self.is_roomy(cell) && self.game.in_a_cave(cell, &self.loader))
        })
    }

    fn is_roomy(&self, cell: BlockPos) -> bool {
        let air = |x: i32, y: i32, z: i32| {
            self.loader
                .block(BlockPos::new(cell.x + x, cell.y + y, cell.z + z))
                == Some(BlockId::AIR)
        };
        let ground = self.loader.block(BlockPos::new(cell.x, cell.y - 1, cell.z));
        let stands = ground.is_some_and(|ground| self.game.rules.shape(ground).is_full());
        let around = || (-3..=3).flat_map(|x| (-3..=3).map(move |z| (x, z)));
        stands
            && air(0, 0, 0)
            && air(0, 1, 0)
            && (0..2)
                .flat_map(|y| around().map(move |(x, z)| (x, y, z)))
                .filter(|&(x, y, z)| air(x, y, z))
                .count()
                >= ROOMY
    }

    fn settle_down(&mut self, content: &Content) {
        let Some(feet) = self
            .game
            .player_body()
            .map(|body| body.position.floor().as_ivec3())
        else {
            return;
        };
        for (x, z, name) in HOME {
            let block = (name.parse().ok()).and_then(|name| content.blocks.key(&name));
            let free = |y: &i32| {
                let block = self.loader.block(BlockPos::new(feet.x + x, *y, feet.z + z));
                block.is_some_and(|block| self.game.rules.shape(block).is_empty())
            };
            let ground = (feet.y - 6..feet.y + 6).find(free);
            if let (Some(block), Some(y)) = (block, ground) {
                self.loader
                    .set_block(BlockPos::new(feet.x + x, y, feet.z + z), block);
            }
        }
    }

    /// The same camp in a house of planks, its door shut.
    fn move_in(&mut self, content: &Content) {
        let id = "strata:oak_planks".parse().ok();
        let planks = id.and_then(|id| content.blocks.key(&id));
        let feet = self.game.player_body().map(|body| body.position.floor());
        let (Some(planks), Some(feet)) = (planks, feet) else {
            return;
        };
        let (feet, (side, height)) = (feet.as_ivec3(), HOUSE);
        for x in -side..=side {
            for z in -side..=side {
                for y in -1..=height {
                    let wall = x.abs() == side || z.abs() == side || y == -1 || y == height;
                    let at = BlockPos::new(feet.x + x, feet.y + y, feet.z + z);
                    let block = if wall { planks } else { BlockId::AIR };
                    self.loader.set_block(at, block);
                }
            }
        }
        for (up, half) in [(0, ""), (1, "_upper")] {
            let name = format!("strata:oak_door__west{half}").parse().ok();
            if let Some(half) = name.and_then(|name| content.blocks.key(&name)) {
                let at = BlockPos::new(feet.x + side, feet.y + up, feet.z);
                self.loader.set_block(at, half);
            }
        }
        self.settle_down(content);
    }
}

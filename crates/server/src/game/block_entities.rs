//! Block entities restored from a save, and those whose block went away.

use super::Game;
use super::containers::block_centre;
use super::entity_map::BlockEntities;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::coords::BlockPos;
use strata_core::updates::BlockChange;
use strata_protocol::ServerMessage;

impl Game {
    /// Restores the saved contents, made valid for the current packs (what no longer
    /// fits falls where the container is).
    pub fn set_block_entities(&mut self, entities: BlockEntities) {
        self.block_entities = entities;
        self.furnaces.clear();
        self.waiting_furnaces.clear();
        let mut thrown = Vec::new();
        for (&pos, entity) in self.block_entities.iter_mut() {
            let mut left = entity.container.normalize(&self.rules);
            left.extend(entity.upgrades.normalize(&self.rules));
            thrown.extend(left.into_iter().map(|stack| (pos, stack)));
        }
        for (pos, stack) in thrown {
            self.spawn_drop(stack, block_centre(pos), DVec3::ZERO);
        }
        let furnaces: Vec<BlockPos> = self
            .block_entities
            .iter()
            .filter(|(_, entity)| entity.furnace.is_some())
            .map(|(&pos, _)| pos)
            .collect();
        for pos in furnaces {
            self.wake_furnace(pos);
        }
        self.find_magnets();
        self.find_grills();
    }

    /// A container block or a furnace that went away (broken, burnt, or replaced by a
    /// block holding another kind of entity) throws its contents where it was.
    pub(super) fn settle_block_entities(&mut self, loader: &ColumnLoader, changes: &[BlockChange]) {
        for &(pos, block) in changes {
            let kept = self.block_entities.get(&pos).is_some_and(|entity| {
                let grill = super::grill::is_grill_entity(entity);
                if grill {
                    return self.rules.cooking.grill(block).is_some();
                }
                if self.keeps_display(entity, block) {
                    return true;
                }
                self.rules.layout(block).is_some()
                    && entity.furnace.is_some() == self.rules.furnace(block).is_some()
            });
            if !kept && let Some(mut entity) = self.block_entities.remove(&pos) {
                self.magnets.at.remove(&pos);
                self.messages
                    .push(ServerMessage::BlockShows { pos, display: None });
                let centre = block_centre(pos);
                if let Some(bag) = self.bag_taken_up(&mut entity) {
                    self.spawn_drop(bag, centre, DVec3::ZERO);
                    continue;
                }
                self.spill_furnace_xp(entity.furnace.as_ref(), pos);
                self.spill_grave_xp(&entity, pos);
                let mut stacks = entity.container.drain();
                stacks.extend(entity.upgrades.drain());
                for stack in stacks {
                    self.spawn_drop(stack, centre, DVec3::ZERO);
                }
            }
        }
        let open = self.ecs.windows.get(self.player).cloned();
        let broken = open.is_some_and(|window| {
            window
                .halves
                .iter()
                .any(|&half| loader.block(half) != Some(window.block))
        });
        if broken {
            self.close_container();
        }
        self.check_station(loader);
    }
}

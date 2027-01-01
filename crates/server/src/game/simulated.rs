//! What the simulations of `spawn_bench` do and read inside the game.

use super::Game;
use crate::ecs::Entity;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::companion::Order;
use strata_core::content::ItemId;
use strata_core::coords::BlockPos;
use strata_core::physics::Body;

/// Who last hurt the player.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Harm {
    By(Entity),
    /// Nobody: a type of damage.
    Of(String),
}

impl Game {
    /// Within the tick that asks.
    pub(crate) fn find_ways_at_once(&mut self) {
        self.paths.inline = true;
    }

    pub(crate) fn draw_bow(&mut self, bow: ItemId, slot: usize) {
        self.start_draw(bow, slot);
    }

    pub(crate) fn loose(&mut self) {
        self.release_use();
    }

    pub(crate) fn in_hand(&self) -> Option<ItemId> {
        self.held_item()
    }

    pub(crate) fn take_in_hand(&mut self, slot: usize) {
        if self.selected() == slot {
            return;
        }
        self.stop_use();
        if let Some(inventory) = self.ecs.inventories.get_mut(self.player) {
            inventory.selected = slot as u8;
        }
    }

    pub(crate) fn spots(&self, loader: &ColumnLoader, eyes: DVec3, body: &Body) -> bool {
        self.shows(loader, eyes, body)
    }

    pub(crate) fn is_under_water(&self, loader: &ColumnLoader) -> bool {
        self.surroundings(self.player, loader).underwater
    }

    pub(crate) fn told_to(&mut self, entity: Entity, order: Order) {
        self.tell(entity, order);
    }

    pub(crate) fn in_a_cave(&self, cell: BlockPos, loader: &ColumnLoader) -> bool {
        self.is_in_a_cave(cell, loader)
    }

    /// For a player hurt since this tick.
    pub(crate) fn harm_since(&self, tick: u64) -> Harm {
        let kind = self.last_harm.as_ref().map_or("", |kind| kind.name());
        match self.offender_since(tick) {
            Some(by) if kind != "explosion" => Harm::By(by),
            _ => Harm::Of(kind.to_owned()),
        }
    }
}

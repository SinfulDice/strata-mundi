//! The starting camp: its chest stocked and the journal's first lines written when it
//! is laid out; then, until the player has a bed, its tent is where they come back
//! (a mechanism of its own: tents never set the respawn point, D115).

use super::Game;
use super::containers::BlockEntity;
use crate::loader::ColumnLoader;
use glam::DVec3;
use strata_core::camp::StartCamp;
use strata_core::content::Face;
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::inventory::{Container, ItemStack};
use strata_core::messages::write_note;

/// The camp laid out in a world: its dimension, its tent and where the player wakes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampSite {
    pub dimension: Identifier,
    pub tent: BlockPos,
    pub wake: BlockPos,
}

impl Game {
    pub fn set_camp(&mut self, camp: Option<CampSite>) {
        self.camp = camp;
        self.landmarks_stale = true;
    }

    /// The camp, while its tent is the way back.
    pub fn camp(&self) -> Option<&CampSite> {
        self.camp.as_ref()
    }

    /// The camp's tent, if it stands in the player's dimension.
    pub(super) fn camp_tent_here(&self) -> Option<BlockPos> {
        let camp = self.camp.as_ref()?;
        (self.dimension.as_ref() == Some(&camp.dimension)).then_some(camp.tent)
    }

    /// The camp just laid out: its chest gets the supplies, the notes and the map to
    /// `hint`; the journal gets its first lines.
    pub fn stock_camp(
        &mut self,
        camp: &StartCamp,
        chest: Option<BlockPos>,
        hint: Option<BlockPos>,
    ) {
        if let Some(chest) = chest {
            let stacks = self.camp_supplies(camp, hint);
            self.fill_chest(chest, stacks);
        }
        self.write_journal(&camp.journal);
        self.notice("camp-woke");
    }

    fn camp_supplies(&self, camp: &StartCamp, hint: Option<BlockPos>) -> Vec<ItemStack> {
        let items = camp.supplies.iter();
        let mut stacks: Vec<ItemStack> = items
            .map(|&(item, count)| ItemStack::new(item, count, &self.rules))
            .collect();
        for (message, item) in &camp.notes {
            let mut note = ItemStack::new(*item, 1, &self.rules);
            write_note(&mut note.data, message, None);
            stacks.push(note);
        }
        if let (Some(map), Some(at)) = (&camp.hint, hint) {
            let mut note = ItemStack::new(map.item, 1, &self.rules);
            write_note(&mut note.data, &map.message, Some([at.x, at.y, at.z]));
            stacks.push(note);
        }
        stacks
    }

    fn fill_chest(&mut self, pos: BlockPos, stacks: Vec<ItemStack>) {
        let size = stacks.len().max(1);
        let mut container = Container::new(size);
        for (slot, stack) in container.slots.iter_mut().zip(stacks) {
            *slot = Some(stack);
        }
        self.block_entities.insert(
            pos,
            BlockEntity {
                container,
                ..BlockEntity::default()
            },
        );
    }

    /// Where a player without a bed comes back: in front of the camp's tent if it still
    /// stands (a camp whose tent is gone is forgotten, with a message). A tent whose
    /// column is not loaded is trusted.
    pub(super) fn camp_respawn(&mut self, loader: &ColumnLoader) -> Option<DVec3> {
        let tent = self.camp_tent_here()?;
        let wake = self.camp.as_ref()?.wake;
        if let Some(block) = loader.block(tent)
            && self.rules.sleeping_spot(block).is_none()
        {
            self.set_camp(None);
            self.notice("camp-tent-missing");
            return None;
        }
        let free = |pos: BlockPos| loader.block(pos).is_none_or(|b| !self.rules.is_solid(b));
        let room = free(wake) && free(wake.neighbour(Face::Up));
        room.then(|| {
            DVec3::new(
                f64::from(wake.x) + 0.5,
                f64::from(wake.y),
                f64::from(wake.z) + 0.5,
            )
        })
    }
}

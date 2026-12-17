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
use strata_core::inventory::{Container, ItemRules, ItemStack};
use strata_core::messages::{NoteMark, write_note};

/// The camp laid out in a world: its dimension, its tent (none, no way back) and where
/// the player wakes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CampSite {
    pub dimension: Identifier,
    pub tent: Option<BlockPos>,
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
        (self.dimension.as_ref() == Some(&camp.dimension))
            .then_some(camp.tent)
            .flatten()
    }

    /// The camp just laid out: its chest gets the supplies, the notes and the map to
    /// `hint` (the player's bag, if it has no chest); the journal gets its first lines.
    pub fn stock_camp(
        &mut self,
        camp: &StartCamp,
        chest: Option<BlockPos>,
        hint: Option<BlockPos>,
    ) {
        let stacks = self.camp_supplies(camp, hint);
        match chest {
            Some(chest) => self.fill_chest(chest, stacks),
            None => self.give_back(stacks),
        }
        self.write_journal(&camp.journal);
        self.notice("camp-woke");
    }

    fn camp_supplies(&self, camp: &StartCamp, hint: Option<BlockPos>) -> Vec<ItemStack> {
        let rules = &self.rules;
        let mut stacks: Vec<ItemStack> = (camp.supplies.iter())
            .flat_map(|&(item, count)| {
                let most = rules.max_stack(item).max(1);
                let piles = (0..count.div_ceil(most)).map(move |i| most.min(count - i * most));
                piles.map(move |pile| ItemStack::new(item, pile, rules))
            })
            .collect();
        for (message, item) in &camp.notes {
            let mut note = ItemStack::new(*item, 1, &self.rules);
            write_note(&mut note.data, message, None);
            stacks.push(note);
        }
        if let (Some(map), Some(at)) = (&camp.hint, hint) {
            let mut note = ItemStack::new(map.item, 1, &self.rules);
            let mark = NoteMark {
                dimension: self.dimension.clone(),
                pos: [at.x, at.y, at.z],
            };
            write_note(&mut note.data, &map.message, Some(&mark));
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
    /// stands (a camp whose tent is gone is forgotten, with a message). Like a bed, a
    /// tent whose column is not loaded yet is checked once it arrives
    /// (`check_camp_arrival`): the player waits at the camp.
    pub(super) fn camp_respawn(&mut self, loader: &ColumnLoader) -> Option<DVec3> {
        let tent = self.camp_tent_here()?;
        let wake = self.camp.as_ref()?.wake;
        match loader.block(tent) {
            None => self.camp_check = true,
            Some(block) if self.rules.sleeping_spot(block).is_none() => {
                self.forget_camp();
                return None;
            }
            Some(_) => {}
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

    fn forget_camp(&mut self) {
        self.set_camp(None);
        self.notice("camp-tent-missing");
    }

    /// The player came back to a camp out of the loaded world: once the tent's column is
    /// there, a tent gone sends them to the spawn point.
    pub(super) fn check_camp_arrival(&mut self, loader: &ColumnLoader) {
        let Some(tent) = self.camp_tent_here().filter(|_| self.camp_check) else {
            self.camp_check = false;
            return;
        };
        let Some(block) = loader.block(tent) else {
            return;
        };
        self.camp_check = false;
        if self.rules.sleeping_spot(block).is_some() {
            return;
        }
        self.forget_camp();
        let spawn = self.spawn;
        if let Some(body) = self.ecs.bodies.get_mut(self.player) {
            body.position = spawn;
            body.velocity = DVec3::ZERO;
        }
    }
}

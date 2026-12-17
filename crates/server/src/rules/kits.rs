//! Upgrade kits on blocks: the block of the same family one tier up.

use super::BlockRules;
use strata_core::content::BlockId;
use strata_core::cooking::{KitDef, KitTarget};
use strata_core::id::Identifier;

impl BlockRules {
    /// What `kit` makes of `block`: the block of the same family one tier up, with the
    /// same front and light; `None` if the kit does not fit it.
    pub fn upgraded_by(&self, block: BlockId, kit: &KitDef) -> Option<BlockId> {
        match kit.on {
            KitTarget::Furnace => {
                (self.furnace(block)?.tier == kit.from).then_some(())?;
                self.furnace_of_tier(block, &kit.to)
            }
            KitTarget::Storage => {
                let from = self.container(block)?.upgradable.as_ref()?;
                (from.tier == kit.from).then_some(())?;
                let index = self.containers.iter().position(|other| {
                    let up = other.as_ref().and_then(|o| o.upgradable.as_ref());
                    up.is_some_and(|up| up.family == from.family && up.tier == kit.to)
                })?;
                Some(BlockId(u16::try_from(index).ok()?))
            }
        }
    }

    /// The block of the same furnace family and of `tier`, with the same front and light.
    fn furnace_of_tier(&self, block: BlockId, tier: &Identifier) -> Option<BlockId> {
        let family = &self.furnace(block)?.family;
        let facing = self.facing(block);
        let index = self.furnaces.iter().position(|other| {
            other
                .as_ref()
                .is_some_and(|o| o.family == *family && o.tier == *tier)
        })?;
        let found = BlockId(u16::try_from(index).ok()?);
        let Some(facing) = facing else {
            return Some(found);
        };
        let variants = self.facing(found)?;
        Some(variants.variant(facing.front, facing.lit))
    }
}

//! Beds (`beds/<name>.ron`): two facing blocks side by side, the foot (placed by the
//! item, toward the player) and the head behind it. Either half gone takes the other.

use super::block::{Block, Face};
use super::facing::FRONTS;
use super::registry::{BlockId, Registry};
use crate::coords::BlockPos;
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Bed", deny_unknown_fields)]
struct BedDef {
    foot: Identifier,
    head: Identifier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BedPart {
    Foot,
    Head,
}

/// One half of a bed, turned one way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BedHalf {
    pub part: BedPart,
    /// Where the foot's front looks (toward the player who put the bed down).
    pub front: Face,
    /// The other half, turned the same way.
    pub other: BlockId,
}

impl BedHalf {
    /// Where the other half lies from this one at `pos`.
    pub fn other_pos(&self, pos: BlockPos) -> BlockPos {
        match self.part {
            BedPart::Foot => pos.neighbour(self.front.opposite()),
            BedPart::Head => pos.neighbour(self.front),
        }
    }

    /// The foot of the bed whose half this is, at `pos`.
    pub fn foot(&self, pos: BlockPos) -> BlockPos {
        match self.part {
            BedPart::Foot => pos,
            BedPart::Head => self.other_pos(pos),
        }
    }
}

/// Every bed half by block.
#[derive(Debug, Clone, Default)]
pub struct Beds {
    halves: BTreeMap<BlockId, BedHalf>,
}

impl Beds {
    pub fn get(&self, block: BlockId) -> Option<BedHalf> {
        self.halves.get(&block).copied()
    }

    /// Whether `block` at `pos` and `other` at the place of its other half make a bed.
    pub fn is_whole(&self, block: BlockId, other: BlockId) -> bool {
        self.get(block).is_some_and(|half| half.other == other)
    }
}

pub(super) fn load_beds(
    packs: &PackSet,
    blocks: &Registry<BlockId, Block>,
    errors: &mut Vec<PackError>,
) -> Beds {
    let mut beds = Beds::default();
    for (_, Sourced { value, source }) in packs.layered::<BedDef>("beds", errors) {
        let facing = |id: &Identifier| {
            let block = blocks.key(id)?;
            Some(blocks.get(block)?.facing?.variants[0])
        };
        let (Some(feet), Some(heads)) = (facing(&value.foot), facing(&value.head)) else {
            errors.push(PackError::invalid(
                &source,
                "foot and head must be blocks with `placement: Facing()`",
            ));
            continue;
        };
        for (index, front) in FRONTS.into_iter().enumerate() {
            let (foot, head) = (feet[index], heads[index]);
            let half = |part, other| BedHalf { part, front, other };
            beds.halves.insert(foot, half(BedPart::Foot, head));
            beds.halves.insert(head, half(BedPart::Head, foot));
        }
    }
    beds
}

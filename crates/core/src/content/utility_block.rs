//! Blocks of the exploring utilities: ropes and folding ladders (`unrolls`), tents and
//! sleeping bags (`sleeping_spot`).

use super::block::{Block, Face};
use super::registry::{BlockId, Registry};
use crate::id::Identifier;
use crate::pack::PackError;
use serde::Deserialize;
use std::path::PathBuf;

/// A tent or a sleeping bag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SleepingSpot {
    /// Rolled up into the sleeper's inventory when the morning comes (a sleeping bag).
    #[serde(default)]
    pub pack_up: bool,
}

/// How a rope or a folding ladder lays itself out, as written.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unroll {
    /// Unfolds upward from where it is put (a ladder), instead of hanging down (a rope).
    #[serde(default)]
    pub upward: bool,
    /// `None`: one item per length, as far as the held stack goes, and breaking a length
    /// takes back the ones beyond it (a rope). `Some(n)`: one item unfolds up to `n`
    /// lengths, and breaking any of them folds the whole thing back into one item.
    #[serde(default)]
    pub length: Option<u16>,
    /// A ladder's other lengths (they give nothing back on their own: only this block,
    /// its foot, holds the item); absent, every length is this block (a rope).
    #[serde(default)]
    pub rest: Option<Identifier>,
}

/// Which length of a rope or ladder a block is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnrollPart {
    /// The length put down: held by the solid block it hangs from or stands on, the same
    /// block, or a solid wall beside it; it holds the item.
    Foot,
    /// A further length of a ladder: held only by the length before it.
    Rest,
}

/// A rope or ladder, resolved.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unrolled {
    pub upward: bool,
    pub length: Option<u16>,
    pub foot: BlockId,
    /// The block of the further lengths (the foot itself for a rope).
    pub rest: BlockId,
    pub part: UnrollPart,
}

impl Unrolled {
    /// The side it grows toward.
    pub const fn toward(self) -> Face {
        if self.upward { Face::Up } else { Face::Down }
    }

    /// Whether `block` is a length of the same rope or ladder.
    pub fn is_length(self, block: BlockId) -> bool {
        block == self.foot || block == self.rest
    }
}

pub(super) type UnrollRefs = Vec<(Identifier, Unroll, PathBuf)>;

/// Gives each rope or ladder block, and the further lengths it names, their `Unrolled`.
pub(super) fn resolve_unrolls(
    blocks: &mut Registry<BlockId, Block>,
    refs: UnrollRefs,
    errors: &mut Vec<PackError>,
) {
    for (id, def, source) in refs {
        let Some(foot) = blocks.key(&id) else {
            continue;
        };
        let rest = match &def.rest {
            None => Some(foot),
            Some(_) if def.length.is_none() => {
                errors.push(PackError::invalid(&source, "unrolls: a rope has no `rest`"));
                None
            }
            Some(rest) => blocks.key(rest).filter(|&key| {
                let valid = key != foot && blocks.get(key).is_some_and(|b| !b.solid);
                if !valid {
                    errors.push(PackError::invalid(
                        &source,
                        format!("unrolls: `{rest}` is no other non-solid block"),
                    ));
                }
                valid
            }),
        };
        let Some(rest) = rest else {
            continue;
        };
        let unrolled = |part| Unrolled {
            upward: def.upward,
            length: def.length,
            foot,
            rest,
            part,
        };
        if let Some(block) = blocks.get_mut(rest) {
            block.unrolls = Some(unrolled(UnrollPart::Rest));
        }
        if let Some(block) = blocks.get_mut(foot) {
            block.unrolls = Some(unrolled(UnrollPart::Foot));
        }
    }
}

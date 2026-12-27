//! Blocks that come back by themselves (`regrowth/<name>.ron`): bare dirt beside grass
//! turns green again. The server looks at a few places in the open air at each tick.

use crate::content::{Block, BlockId, Registry};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Regrowth", deny_unknown_fields)]
struct RegrowthDef {
    /// The block that changes, in the open air with nothing on it.
    on: Identifier,
    becomes: Identifier,
    /// One of these must be beside it, at most one block higher or lower.
    beside: Vec<Identifier>,
    /// Chance each time it is looked at, 0 to 1.
    chance: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Regrowth {
    pub becomes: BlockId,
    pub beside: Vec<BlockId>,
    pub chance: f32,
}

/// By the block that changes.
pub type Regrowths = BTreeMap<BlockId, Regrowth>;

pub(crate) fn load_regrowths(
    packs: &PackSet,
    blocks: &Registry<BlockId, Block>,
    errors: &mut Vec<PackError>,
) -> Regrowths {
    let mut found = Regrowths::new();
    for (_, Sourced { value, source }) in packs.layered::<RegrowthDef>("regrowth", errors) {
        let named: Vec<&Identifier> = [&value.on, &value.becomes]
            .into_iter()
            .chain(&value.beside)
            .collect();
        for unknown in (named.into_iter()).filter(|id| blocks.key(id).is_none()) {
            errors.push(PackError::invalid(
                &source,
                format!("unknown block `{unknown}`"),
            ));
        }
        if !(0.0..=1.0).contains(&value.chance) {
            errors.push(PackError::invalid(&source, "chance between 0 and 1"));
            continue;
        }
        if let (Some(on), Some(becomes)) = (blocks.key(&value.on), blocks.key(&value.becomes)) {
            let beside = value.beside.iter().filter_map(|id| blocks.key(id));
            let regrowth = Regrowth {
                becomes,
                beside: beside.collect(),
                chance: value.chance,
            };
            found.insert(on, regrowth);
        }
    }
    found
}

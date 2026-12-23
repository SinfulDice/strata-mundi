//! Blocks water sets into another one (concrete powder into concrete).

use super::block::Block;
use super::registry::{BlockId, Registry};
use crate::id::Identifier;
use crate::pack::PackError;
use std::path::PathBuf;

pub(super) fn resolve(
    blocks: &mut Registry<BlockId, Block>,
    hardens: Vec<(Identifier, Identifier, PathBuf)>,
    errors: &mut Vec<PackError>,
) {
    for (id, into, source) in hardens {
        let found = blocks.key(&into);
        if found.is_none() {
            let message = format!("hardens: unknown block `{into}`");
            errors.push(PackError::invalid(&source, message));
        }
        if let Some(block) = blocks.key(&id).and_then(|key| blocks.get_mut(key)) {
            block.hardens = found;
        }
    }
}

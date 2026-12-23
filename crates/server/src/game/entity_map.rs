//! The block entities of a dimension, by position, with those of each column at hand:
//! sending a column never goes through all of them.

use super::containers::BlockEntity;
use std::collections::{HashMap, HashSet};
use std::ops::Deref;
use strata_core::coords::{BlockPos, ColumnPos};

/// Read like a map; only changed through its own functions, which keep the columns.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlockEntities {
    by_pos: HashMap<BlockPos, BlockEntity>,
    by_column: HashMap<ColumnPos, HashSet<BlockPos>>,
}

impl BlockEntities {
    pub fn insert(&mut self, pos: BlockPos, entity: BlockEntity) -> Option<BlockEntity> {
        self.by_column.entry(pos.column()).or_default().insert(pos);
        self.by_pos.insert(pos, entity)
    }

    pub fn remove(&mut self, pos: &BlockPos) -> Option<BlockEntity> {
        let removed = self.by_pos.remove(pos)?;
        let column = pos.column();
        if let Some(kept) = self.by_column.get_mut(&column) {
            kept.remove(pos);
            if kept.is_empty() {
                self.by_column.remove(&column);
            }
        }
        Some(removed)
    }

    pub fn get_mut(&mut self, pos: &BlockPos) -> Option<&mut BlockEntity> {
        self.by_pos.get_mut(pos)
    }

    /// The entity at `pos`, an empty one if there was none.
    pub fn at_or_new(&mut self, pos: BlockPos) -> &mut BlockEntity {
        self.by_column.entry(pos.column()).or_default().insert(pos);
        self.by_pos.entry(pos).or_default()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&BlockPos, &mut BlockEntity)> {
        self.by_pos.iter_mut()
    }

    pub fn in_column(&self, column: ColumnPos) -> impl Iterator<Item = BlockPos> + '_ {
        (self.by_column.get(&column).into_iter()).flat_map(|kept| kept.iter().copied())
    }
}

impl Deref for BlockEntities {
    type Target = HashMap<BlockPos, BlockEntity>;

    fn deref(&self) -> &Self::Target {
        &self.by_pos
    }
}

impl FromIterator<(BlockPos, BlockEntity)> for BlockEntities {
    fn from_iter<I: IntoIterator<Item = (BlockPos, BlockEntity)>>(entities: I) -> Self {
        let mut all = Self::default();
        for (pos, entity) in entities {
            all.insert(pos, entity);
        }
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_follow_every_change() {
        let (a, b) = (BlockPos::new(3, 60, 3), BlockPos::new(3, 61, 3));
        let far = BlockPos::new(-1, 60, 3);
        let mut all = BlockEntities::default();
        all.insert(a, BlockEntity::default());
        all.at_or_new(b);
        all.at_or_new(b);
        all.insert(far, BlockEntity::default());
        let count = |all: &BlockEntities, pos: BlockPos| all.in_column(pos.column()).count();
        assert_eq!((count(&all, a), count(&all, far)), (2, 1));
        assert!(all.remove(&a).is_some() && all.remove(&a).is_none());
        all.remove(&far);
        assert_eq!((count(&all, a), count(&all, far)), (1, 0));
        assert_eq!(all, [(b, BlockEntity::default())].into_iter().collect());
    }
}

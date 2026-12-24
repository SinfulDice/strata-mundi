//! The blocks changed lately: whoever keeps something worked out from the blocks (a path)
//! asks here whether it may still be right.

use std::collections::VecDeque;
use strata_core::coords::BlockPos;

/// Older changes are forgotten: who has not looked since then must suppose the worst.
const KEPT: usize = 2048;

#[derive(Debug, Default)]
pub struct Changes {
    recent: VecDeque<BlockPos>,
    count: u64,
}

/// A box of blocks, both corners in it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zone {
    pub min: BlockPos,
    pub max: BlockPos,
}

impl Zone {
    pub fn holds(&self, pos: BlockPos) -> bool {
        (self.min.x..=self.max.x).contains(&pos.x)
            && (self.min.y..=self.max.y).contains(&pos.y)
            && (self.min.z..=self.max.z).contains(&pos.z)
    }
}

impl Changes {
    pub fn record(&mut self, pos: BlockPos) {
        if self.recent.len() == KEPT {
            self.recent.pop_front();
        }
        self.recent.push_back(pos);
        self.count += 1;
    }

    /// How many changes there have been: a mark for `touched`.
    pub fn count(&self) -> u64 {
        self.count
    }

    /// Whether a block of the zone may have changed since the mark `since`.
    pub fn touched(&self, since: u64, zone: &Zone) -> bool {
        let new = self.count.saturating_sub(since);
        let recent = self.recent.len();
        new > recent as u64
            || self
                .recent
                .range(recent - new as usize..)
                .any(|&pos| zone.holds(pos))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_is_told_once_to_who_marks_it_and_too_many_touch_everything() {
        let mut changes = Changes::default();
        let zone = Zone {
            min: BlockPos::new(0, 0, 0),
            max: BlockPos::new(4, 4, 4),
        };
        changes.record(BlockPos::new(9, 0, 0));
        assert!(!changes.touched(0, &zone));
        changes.record(BlockPos::new(4, 0, 4));
        assert!(changes.touched(0, &zone) && changes.touched(1, &zone));
        assert!(!changes.touched(changes.count(), &zone));
        let mark = changes.count();
        (0..=KEPT).for_each(|_| changes.record(BlockPos::new(99, 0, 0)));
        assert!(changes.touched(mark, &zone), "forgotten");
        assert!(!changes.touched(mark + 1, &zone));
        assert_eq!(changes.recent.len(), KEPT);
    }
}

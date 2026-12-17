//! Where each advancement of a tab stands in its tree: one column per generation, one
//! row per leaf, a parent level with its first child (lines stay straight).

use super::{AdvancementId, Advancements};
use crate::id::Identifier;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodePlace {
    pub advancement: AdvancementId,
    pub column: u16,
    pub row: u16,
}

/// The advancements shown in a tab, placed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TreeLayout {
    pub nodes: Vec<NodePlace>,
    pub columns: u16,
    pub rows: u16,
}

impl TreeLayout {
    pub fn place(&self, advancement: AdvancementId) -> Option<NodePlace> {
        self.nodes
            .iter()
            .copied()
            .find(|n| n.advancement == advancement)
    }
}

impl Advancements {
    /// The tree of `tab`, with only the advancements `shown` lets through (a hidden one
    /// takes no room, nor do its children).
    pub fn layout(&self, tab: &Identifier, shown: impl Fn(AdvancementId) -> bool) -> TreeLayout {
        let mut layout = TreeLayout::default();
        for root in self.roots(tab).into_iter().filter(|&r| shown(r)) {
            self.place(root, 0, &shown, &mut layout);
        }
        layout
    }

    fn place(
        &self,
        advancement: AdvancementId,
        column: u16,
        shown: &impl Fn(AdvancementId) -> bool,
        layout: &mut TreeLayout,
    ) -> u16 {
        let slot = layout.nodes.len();
        layout.nodes.push(NodePlace {
            advancement,
            column,
            row: layout.rows,
        });
        layout.columns = layout.columns.max(column + 1);
        let mut first = None;
        for &child in self.children(advancement).iter().filter(|&&c| shown(c)) {
            let row = self.place(child, column + 1, shown, layout);
            first.get_or_insert(row);
        }
        let row = match first {
            Some(row) => row,
            None => {
                layout.rows += 1;
                layout.rows - 1
            }
        };
        if let Some(node) = layout.nodes.get_mut(slot) {
            node.row = row;
        }
        row
    }
}

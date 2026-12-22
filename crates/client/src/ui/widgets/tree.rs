//! A tree of nodes in a panned window: lines from each parent to its children, then the
//! nodes. Only what lies inside the window is drawn; nodes outside still get a hit of no
//! size where they are, so the arrows and the gamepad can reach them (the model then pans).

use super::items::draw_slot;
use super::{Draw, HitKind, Node, Rect};
use crate::ui::def::SLOT;
use crate::ui::{NodeState, TreeView};
use strata_core::texture::Rgba;

pub(super) fn tree(d: &mut Draw<'_, '_>, node: &Node, parent: Rect) {
    let Node::Tree {
        id,
        anchor,
        at,
        size,
    } = node
    else {
        return;
    };
    let view = parent.place(*anchor, d.ctx.offset(id, *at), *size);
    let theme = d.theme();
    let (fill, light, dark) = (theme.slot.0, theme.panel_light.0, theme.panel_dark.0);
    d.painter.fill(view, fill);
    d.painter.bevel(view, dark, light);
    let inner = Rect::new(
        view.x + 1,
        view.y + 1,
        view.w.saturating_sub(2),
        view.h.saturating_sub(2),
    );
    let Some(tree) = d.model.tree(id, (inner.w, inner.h)) else {
        return;
    };
    let place = |index: usize| node_rect(&tree, index, inner);
    for &(from, to) in &tree.links {
        let (Some(a), Some(b)) = (place(from), place(to)) else {
            continue;
        };
        let done = tree
            .nodes
            .get(to)
            .is_some_and(|n| n.state == NodeState::Done);
        let color = if done {
            d.theme().accent.0
        } else {
            d.theme().text_dim.0
        };
        for segment in elbow(a, b) {
            if let Some(clipped) = clip(segment, inner) {
                d.painter.fill(clipped, color);
            }
        }
    }
    for index in 0..tree.nodes.len() {
        let Some(rect) = place(index) else {
            continue;
        };
        if inside(rect, inner) {
            draw_node(d, &tree, index, rect, id);
            d.hit(id, index, rect, HitKind::Button);
        } else {
            let (x, y) = rect.center();
            d.hit(id, index, Rect::new(x, y, 0, 0), HitKind::Button);
        }
    }
}

fn node_rect(tree: &TreeView, index: usize, inner: Rect) -> Option<Rect> {
    let node = tree.nodes.get(index)?;
    let x = inner.x + tree.offset.0 + i32::from(node.column) * tree.step.0 as i32;
    let y = inner.y + tree.offset.1 + i32::from(node.row) * tree.step.1 as i32;
    Some(Rect::new(x, y, tree.size, tree.size))
}

fn draw_node(d: &mut Draw<'_, '_>, tree: &TreeView, index: usize, rect: Rect, id: &str) {
    let Some(node) = tree.nodes.get(index) else {
        return;
    };
    let focused = d.is_focused(id, index);
    let theme = d.theme();
    let (accent, text, dim, shade) = (
        theme.accent.0,
        theme.text.0,
        theme.text_dim.0,
        theme.shade.0,
    );
    if tree.size >= SLOT {
        draw_slot(
            d,
            rect,
            Some(node.item),
            focused,
            node.state == NodeState::Done,
        );
        if node.state == NodeState::Locked {
            d.painter.fill(rect, shade);
        }
        return;
    }
    let color: Rgba = match node.state {
        NodeState::Done => accent,
        NodeState::Open => text,
        NodeState::Locked => dim,
    };
    d.painter.fill(rect, color);
    if focused {
        let frame = Rect::new(rect.x - 1, rect.y - 1, rect.w + 2, rect.h + 2);
        let focus = d.theme().focus.0;
        d.painter.bevel(frame, focus, focus);
    }
}

/// The line from the middle of `a`'s right side to the middle of `b`'s left side: out,
/// down (or up) half-way between them, then in.
fn elbow(a: Rect, b: Rect) -> [Rect; 3] {
    let (ay, by) = (a.y + a.h as i32 / 2, b.y + b.h as i32 / 2);
    let start = a.x + a.w as i32;
    let middle = start + (b.x - start) / 2;
    let span = |from: i32, to: i32| (from.min(to), (to - from).unsigned_abs() + 1);
    let (x0, w0) = span(start, middle);
    let (y1, h1) = span(ay, by);
    let (x2, w2) = span(middle, b.x);
    [
        Rect::new(x0, ay, w0, 1),
        Rect::new(middle, y1, 1, h1),
        Rect::new(x2, by, w2, 1),
    ]
}

fn inside(rect: Rect, view: Rect) -> bool {
    rect.x >= view.x
        && rect.y >= view.y
        && rect.x + rect.w as i32 <= view.x + view.w as i32
        && rect.y + rect.h as i32 <= view.y + view.h as i32
}

fn clip(rect: Rect, view: Rect) -> Option<Rect> {
    let x0 = rect.x.max(view.x);
    let y0 = rect.y.max(view.y);
    let x1 = (rect.x + rect.w as i32).min(view.x + view.w as i32);
    let y1 = (rect.y + rect.h as i32).min(view.y + view.h as i32);
    (x1 > x0 && y1 > y0).then(|| Rect::new(x0, y0, (x1 - x0) as u32, (y1 - y0) as u32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_go_out_down_and_in_and_stay_in_the_window() {
        let parent = Rect::new(0, 0, 20, 20);
        let child = Rect::new(40, 30, 20, 20);
        let [out, down, into] = elbow(parent, child);
        assert_eq!(out, Rect::new(20, 10, 11, 1));
        assert_eq!(down, Rect::new(30, 10, 1, 31));
        assert_eq!(into, Rect::new(30, 40, 11, 1));
        let view = Rect::new(0, 0, 25, 25);
        assert_eq!(clip(out, view), Some(Rect::new(20, 10, 5, 1)));
        assert_eq!(clip(into, view), None);
        assert!(inside(Rect::new(2, 2, 20, 20), view));
        assert!(!inside(Rect::new(10, 2, 20, 20), view));
    }
}

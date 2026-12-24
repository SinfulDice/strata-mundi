//! A palette: small squares of colour, the one in use framed.

use super::{Draw, HitKind, Node, Rect};

pub(super) fn swatches(d: &mut Draw<'_, '_>, node: &Node, parent: Rect) {
    let Node::Swatches {
        id,
        anchor,
        at,
        size,
        columns,
    } = node
    else {
        return;
    };
    let colors = d.model.swatches(id);
    let columns = (*columns).max(1);
    let rows = (colors.len() as u32).div_ceil(columns);
    let whole = (columns * size.0, rows * size.1);
    let rect = parent.place(*anchor, d.ctx.offset(id, *at), whole);
    let selected = d.model.selected(id);
    for (index, color) in colors.into_iter().enumerate() {
        let (column, row) = (index as u32 % columns, index as u32 / columns);
        let x = rect.x + (column * size.0) as i32;
        let y = rect.y + (row * size.1) as i32;
        let cell = Rect::new(x, y, size.0, size.1);
        let theme = d.theme();
        let (dark, focus, accent) = (theme.panel_dark.0, theme.focus.0, theme.accent.0);
        let frame = match (d.is_focused(id, index), selected == Some(index)) {
            (true, _) => focus,
            (false, true) => accent,
            (false, false) => dark,
        };
        d.painter.fill(cell, frame);
        let inside = Rect::new(x + 2, y + 2, size.0 - 4, size.1 - 4);
        d.painter.fill(inside, dark);
        let inside = Rect::new(x + 3, y + 3, size.0 - 6, size.1 - 6);
        d.painter.fill(inside, color);
        d.hit(id, index, cell, HitKind::Button);
    }
}

//! The companions that go along: a line of text each, over a thin gauge of their health.

use super::{Draw, Node, Rect};

const GAUGE: u32 = 3;

pub(super) fn party(d: &mut Draw<'_, '_>, node: &Node, parent: Rect) {
    let Node::Party {
        id,
        anchor,
        at,
        size,
    } = node
    else {
        return;
    };
    let rect = parent.place(*anchor, d.ctx.offset(id, *at), *size);
    let line = d.painter.line_height();
    let step = line + GAUGE + 3;
    let rows = d.model.party(id);
    let theme = d.ctx.theme;
    let fits = (rect.h / step.max(1)) as usize;
    for (index, row) in rows.iter().take(fits).enumerate() {
        let y = rect.y + (index as u32 * step) as i32;
        let color = if row.dim { theme.text_dim } else { theme.text }.0;
        let width = d.painter.text_width(&row.text) + 4;
        (d.painter).fill(Rect::new(rect.x, y, width, line + 1), theme.shade.0);
        (d.painter).text(rect.x + 2, y + 1, &row.text, color, theme.text_shadow.0);
        let bar = Rect::new(rect.x, y + line as i32 + 1, rect.w, GAUGE);
        d.painter.fill(bar, theme.field.0);
        let filled = (rect.w as f32 * row.health.clamp(0.0, 1.0)).round() as u32;
        let color = theme.bars.get(id).unwrap_or(&theme.accent).0;
        d.painter.fill(Rect { w: filled, ..bar }, color);
    }
    if d.ctx.editing {
        d.element(id, Rect { h: step, ..rect });
    }
}

//! A heading strip: a dark band across the top of the screen, with the letters of the
//! points, small ticks between them and coloured diamonds for the landmarks.

use super::{Draw, Node, Rect};
use crate::ui::model::MarkLook;

pub(super) fn heading(d: &mut Draw<'_, '_>, node: &Node, parent: Rect) {
    let Node::Heading {
        id,
        anchor,
        at,
        size,
    } = node
    else {
        return;
    };
    let rect = parent.place(*anchor, d.ctx.offset(id, *at), *size);
    let marks = d.model.heading(id);
    if marks.is_none() && !d.ctx.editing {
        return;
    }
    let theme = d.ctx.theme;
    d.painter.fill(rect, theme.shade.0);
    d.painter
        .bevel(rect, theme.panel_dark.0, theme.panel_dark.0);
    let centre = rect.x + rect.w as i32 / 2;
    let half = (rect.w as i32 / 2 - 4).max(1) as f32;
    let mut marks = marks.unwrap_or_default();
    marks.sort_by_key(|mark| matches!(mark.look, MarkLook::Diamond(_)));
    for mark in marks {
        let x = centre + (mark.at.clamp(-1.0, 1.0) * half).round() as i32;
        match mark.look {
            MarkLook::Tick => tick(d, rect, x),
            MarkLook::Label { text, major } => point(d, rect, x, &text, major),
            MarkLook::Diamond(color) => diamond(d, rect, x, &color),
        }
    }
    d.painter
        .fill(Rect::new(centre, rect.y, 1, 2), theme.text.0);
    if d.ctx.editing {
        d.element(id, rect);
    }
}

fn tick(d: &mut Draw<'_, '_>, rect: Rect, x: i32) {
    let color = d.ctx.theme.text_dim.0;
    let y = rect.y + rect.h as i32 - 4;
    d.painter.fill(Rect::new(x, y, 1, 2), color);
}

fn point(d: &mut Draw<'_, '_>, rect: Rect, x: i32, text: &str, major: bool) {
    let theme = d.ctx.theme;
    let (color, shadow) = if major {
        (theme.text.0, theme.text_shadow.0)
    } else {
        (theme.text_dim.0, theme.text_shadow.0)
    };
    let width = d.painter.text_width(text) as i32;
    let y = rect.y + (rect.h as i32 - d.painter.line_height() as i32) / 2 + 1;
    d.painter.text(x - width / 2, y, text, color, shadow);
}

/// Five pixels high with a dark outline, near the bottom of the strip.
fn diamond(d: &mut Draw<'_, '_>, rect: Rect, x: i32, color: &str) {
    let theme = d.ctx.theme;
    let fill = theme.bars.get(color).unwrap_or(&theme.accent).0;
    let outline = theme.panel_dark.0;
    let top = rect.y + rect.h as i32 - 9;
    let mut row = |y: i32, half: i32, color| {
        let width = (2 * half + 1) as u32;
        d.painter.fill(Rect::new(x - half, y, width, 1), color);
    };
    for (index, half) in [0, 1, 2, 3, 2, 1, 0].into_iter().enumerate() {
        row(top + index as i32, half, outline);
    }
    for (index, half) in [0, 1, 2, 1, 0].into_iter().enumerate() {
        row(top + 1 + index as i32, half, fill);
    }
}

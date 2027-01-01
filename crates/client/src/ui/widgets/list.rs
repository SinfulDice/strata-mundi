use super::items::draw_slot;
use super::{Draw, HitKind, Node, Rect};
use crate::ui::def::SLOT;
use crate::ui::model::Tone;
use crate::ui::pointer::row_zones;
use strata_core::texture::Rgba;

/// Rows of `row_height` pixels: icon on the left (16:9), title and detail beside it.
pub(super) fn list(d: &mut Draw<'_, '_>, node: &Node, parent: Rect) {
    let Node::List {
        id,
        anchor,
        at,
        size,
        row_height,
    } = node
    else {
        return;
    };
    let rect = parent.place(*anchor, d.ctx.offset(id, *at), *size);
    let theme = d.theme();
    let (field, light, dark) = (theme.field.0, theme.panel_light.0, theme.panel_dark.0);
    d.painter.fill(rect, field);
    d.painter.bevel(rect, dark, light);
    let selected = d.model.selected(id);
    let fitting = (rect.h / row_height.max(&1)) as usize;
    for (index, row) in d.model.rows(id).into_iter().take(fitting).enumerate() {
        let y = rect.y + (index as u32 * row_height) as i32;
        let line = Rect::new(rect.x + 1, y + 1, rect.w - 2, row_height - 2);
        let focused = d.is_focused(id, index);
        let theme = d.theme();
        let (accent, focus, panel) = (theme.accent.0, theme.focus.0, theme.panel.0);
        let title_color = match (row.dim, focused) {
            (true, _) => theme.text_dim.0,
            (false, true) => accent,
            (false, false) => theme.text.0,
        };
        let (dim, shadow) = (theme.text_dim.0, theme.text_shadow.0);
        if selected == Some(index) {
            d.painter.fill(line, panel);
        }
        let icon_h = row_height - 4;
        let icon_w = match row.item {
            Some(_) => SLOT,
            None if row.unknown => SLOT,
            None => icon_h * 16 / 9,
        };
        let icon_rect = Rect::new(line.x + 1, line.y + 1, icon_w, icon_h);
        match (row.item, row.icon) {
            (item, _) if item.is_some() || row.unknown => {
                let slot = Rect::new(
                    line.x,
                    line.y + (*row_height as i32 - 2 - SLOT as i32) / 2,
                    SLOT,
                    SLOT,
                );
                draw_slot(d, slot, item, false, false);
                if item.is_none() {
                    let middle = (slot.x + SLOT as i32 / 2 - 2, slot.y + 5);
                    d.painter.text(middle.0, middle.1, "?", dim, shadow);
                }
            }
            (_, Some(source)) => d.painter.image(icon_rect, source),
            _ => d.painter.fill(icon_rect, dark),
        }
        let text_x = icon_rect.x + icon_w as i32 + 4;
        let title_w = d
            .painter
            .text(text_x, line.y + 1, &row.title, title_color, shadow);
        let mut badge_x = text_x + title_w as i32 + 3;
        for &badge in &row.badges {
            draw_badge(d, badge, badge_x, line.y + 2);
            badge_x += BADGE_WIDTH + 2;
        }
        let detail_y = line.y + d.painter.line_height() as i32 + 1;
        d.painter.text(text_x, detail_y, &row.detail, dim, shadow);
        if focused {
            d.painter.bevel(line, focus, focus);
        } else if selected == Some(index) {
            d.painter.bevel(line, accent, accent);
        }
        d.hit(id, index, line, HitKind::Button);
    }
}

const BADGE_WIDTH: i32 = 7;
const HEART: [&str; 6] = [
    ".XX.XX.", "XXXXXXX", "XXXXXXX", ".XXXXX.", "..XXX..", "...X...",
];
const PROMPT: [&str; 6] = [
    "X......", ".X.....", "..X....", ".X.....", "X......", "...XXXX",
];

/// A pixel-art mark, in the theme's colours.
fn draw_badge(d: &mut Draw<'_, '_>, badge: crate::ui::model::Badge, x: i32, y: i32) {
    use crate::ui::model::Badge;
    let theme = d.theme();
    let (pixels, color) = match badge {
        Badge::Hardcore => (HEART, theme.bad.0),
        Badge::Locked => (HEART, theme.text_dim.0),
        Badge::Commands => (PROMPT, theme.accent.0),
    };
    for (row, line) in pixels.iter().enumerate() {
        for (column, pixel) in line.chars().enumerate() {
            if pixel == 'X' {
                let at = Rect::new(x + column as i32, y + row as i32, 1, 1);
                d.painter.fill(at, color);
            }
        }
    }
}

/// Settings rows: name left, value right, a gauge under ranges.
pub(super) fn options(d: &mut Draw<'_, '_>, node: &Node, parent: Rect) {
    let Node::OptionList {
        id,
        anchor,
        at,
        size,
        row_height,
    } = node
    else {
        return;
    };
    let rect = parent.place(*anchor, d.ctx.offset(id, *at), *size);
    let fitting = (rect.h / (*row_height).max(1)) as usize;
    for (index, row) in d
        .model
        .option_rows(id)
        .into_iter()
        .take(fitting)
        .enumerate()
    {
        let y = rect.y + (index as u32 * row_height) as i32;
        let line = Rect::new(rect.x, y, rect.w, row_height - 1);
        let focused = d.is_focused(id, index);
        let theme = d.theme();
        let fill = if focused {
            theme.panel_light.0
        } else {
            theme.panel_dark.0
        };
        let (text, accent, shadow, field) = (
            theme.text.0,
            theme.accent.0,
            theme.text_shadow.0,
            theme.field.0,
        );
        let value_color = if row.highlight || focused {
            accent
        } else {
            text
        };
        d.painter.fill(line, fill);
        let text_y = y + (*row_height as i32 - d.painter.line_height() as i32) / 2;
        d.painter.text(line.x + 4, text_y, &row.label, text, shadow);
        let zones = row_zones(line);
        let value_width = d.painter.text_width(&row.value) as i32;
        let mut value_x = line.x + line.w as i32 - value_width - 4;
        if let Some(gauge) = row.gauge {
            let bar = zones.gauge;
            let filled = (gauge.clamp(0.0, 1.0) * bar.w as f32).round() as u32;
            d.painter.fill(bar, field);
            d.painter
                .fill(Rect::new(bar.x, bar.y, filled, bar.h), d.theme().gauge.0);
        } else if row.arrows {
            arrows(d, zones.previous, zones.next, value_color);
            value_x = zones.value.center().0 - value_width / 2;
        }
        d.painter
            .text(value_x, text_y, &row.value, value_color, shadow);
        d.hit(id, index, line, HitKind::Option);
    }
}

/// Small ‹ › triangles, 3 pixels wide, centred in their click areas.
fn arrows(d: &mut Draw<'_, '_>, previous: Rect, next: Rect, color: Rgba) {
    for (area, left) in [(previous, true), (next, false)] {
        let (cx, cy) = area.center();
        for column in 0..3 {
            let height = if left { 1 + 2 * column } else { 5 - 2 * column };
            let x = cx - 1 + column;
            d.painter
                .fill(Rect::new(x, cy - height / 2, 1, height as u32), color);
        }
    }
}

/// As many of the newest lines as fit, over a shade, bottom-aligned.
pub(super) fn log(d: &mut Draw<'_, '_>, node: &Node, parent: Rect) {
    let Node::Log {
        id,
        anchor,
        at,
        size,
    } = node
    else {
        return;
    };
    let rect = parent.place(*anchor, d.ctx.offset(id, *at), *size);
    let height = d.painter.line_height() as i32 + 1;
    let fits = (rect.h as i32 / height).max(0) as usize;
    let lines = d.model.log_lines(id);
    let shown = &lines[lines.len().saturating_sub(fits)..];
    if !shown.is_empty() {
        let used = shown.len() as i32 * height + 2;
        let top = rect.y + rect.h as i32 - used;
        d.painter.fill(
            Rect::new(rect.x, top, rect.w, used as u32),
            d.theme().shade.0,
        );
    }
    let theme = d.theme();
    let (normal, dim, error) = (theme.text.0, theme.text_dim.0, theme.accent.0);
    let shadow = theme.text_shadow.0;
    for (row, line) in shown.iter().enumerate() {
        let color = match line.tone {
            Tone::Normal => normal,
            Tone::Dim => dim,
            Tone::Error => error,
        };
        let y = rect.y + rect.h as i32 - (shown.len() - row) as i32 * height;
        d.painter.text(rect.x + 2, y, &line.text, color, shadow);
    }
}

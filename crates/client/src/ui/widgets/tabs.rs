//! A row of tabs. When they do not all fit, they come in pages: that of the selected tab
//! shows, with an arrow at each end toward the others.

use super::{Draw, HitKind, Node, Rect};
use std::ops::Range;

const TAB_GAP: u32 = 2;
/// Room kept at each end for the arrows between pages.
const ARROW: u32 = 10;
const PADDING: u32 = 4;

pub(super) fn tabs(d: &mut Draw<'_, '_>, node: &Node, parent: Rect) {
    let Node::Tabs {
        id,
        anchor,
        at,
        size,
    } = node
    else {
        return;
    };
    let rect = parent.place(*anchor, d.ctx.offset(id, *at), *size);
    let selected = d.model.selected(id);
    let titles = d.model.tabs(id);
    let texts: Vec<u32> = titles.iter().map(|t| d.painter.text_width(t)).collect();
    let pad = tab_padding(&texts, rect.w);
    let widths: Vec<u32> = texts.iter().map(|text| text + 2 * pad).collect();
    let page = page_of(&widths, rect.w, selected.unwrap_or(0));
    let mut x = rect.x;
    if let Some(before) = page.start.checked_sub(1) {
        tab(
            d,
            (id, before),
            Rect::new(x, rect.y, ARROW, rect.h),
            ("<", 2),
        );
        x += (ARROW + TAB_GAP) as i32;
    }
    for index in page.clone() {
        let cell = Rect::new(x, rect.y, widths[index], rect.h);
        tab(d, (id, index), cell, (&titles[index], pad));
        x += (widths[index] + TAB_GAP) as i32;
    }
    if page.end < titles.len() {
        let x = rect.x + rect.w.saturating_sub(ARROW) as i32;
        tab(
            d,
            (id, page.end),
            Rect::new(x, rect.y, ARROW, rect.h),
            (">", 2),
        );
    }
}

/// One tab, or an arrow: a click on it selects tab `index`.
fn tab(d: &mut Draw<'_, '_>, (id, index): (&str, usize), rect: Rect, (title, pad): (&str, u32)) {
    let active = d.model.selected(id) == Some(index);
    let focused = d.is_focused(id, index);
    let theme = d.theme();
    let fill = if active {
        theme.panel_light.0
    } else {
        theme.panel_dark.0
    };
    let color = if active || focused {
        theme.accent.0
    } else {
        theme.text.0
    };
    let (shadow, focus) = (theme.text_shadow.0, theme.focus.0);
    d.painter.fill(rect, fill);
    d.painter
        .text(rect.x + pad as i32, rect.y + 1, title, color, shadow);
    if focused {
        d.painter.bevel(rect, focus, focus);
    }
    d.hit(id, index, rect, HitKind::Button);
}

/// Room on each side of a tab title: less when the tabs would not fit otherwise.
fn tab_padding(texts: &[u32], width: u32) -> u32 {
    let count = texts.len().max(1) as u32;
    let taken = texts.iter().sum::<u32>() + TAB_GAP * (count - 1);
    match width.checked_sub(taken).map(|spare| spare / (2 * count)) {
        Some(pad @ 1..) => pad.min(PADDING),
        _ => PADDING,
    }
}

/// The tabs shown with `selected`: all of them if they fit in `width`.
fn page_of(widths: &[u32], width: u32, selected: usize) -> Range<usize> {
    let row = |tabs: &[u32]| tabs.iter().map(|w| w + TAB_GAP).sum::<u32>();
    if row(widths) <= width + TAB_GAP {
        return 0..widths.len();
    }
    let room = width.saturating_sub(2 * (ARROW + TAB_GAP));
    let mut start = 0;
    loop {
        let mut end = start + 1;
        while end < widths.len() && row(&widths[start..=end]) <= room + TAB_GAP {
            end += 1;
        }
        if selected < end || end >= widths.len() {
            return start..end.min(widths.len());
        }
        start = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_that_do_not_fit_come_in_pages() {
        let widths = [40; 10];
        assert_eq!(page_of(&widths, 500, 9), 0..10, "all fit");
        assert_eq!(page_of(&widths, 200, 0), 0..4);
        assert_eq!(page_of(&widths, 200, 3), 0..4);
        assert_eq!(page_of(&widths, 200, 4), 4..8);
        assert_eq!(page_of(&widths, 200, 9), 8..10);
        assert_eq!(page_of(&[], 200, 0), 0..0);
        assert_eq!(page_of(&[900, 900], 200, 1), 1..2, "never none");
    }
}

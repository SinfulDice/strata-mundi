use super::def::Anchor;

/// Rectangle in interface pixels (before scaling).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, px: i32, py: i32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.w as i32 && py < self.y + self.h as i32
    }

    pub fn center(&self) -> (i32, i32) {
        (self.x + self.w as i32 / 2, self.y + self.h as i32 / 2)
    }

    /// A child of size `size` attached to `anchor` of `self`, moved by `offset`.
    pub fn place(&self, anchor: Anchor, offset: (i32, i32), size: (u32, u32)) -> Rect {
        let (w, h) = (size.0 as i32, size.1 as i32);
        let (pw, ph) = (self.w as i32, self.h as i32);
        let (fx, fy) = fractions(anchor);
        let x = self.x + (pw - w) * fx / 2 + offset.0;
        let y = self.y + (ph - h) * fy / 2 + offset.1;
        Rect::new(x, y, size.0, size.1)
    }

    /// The rect placed by `place(anchor, …)`, moved so that its `origin` point (rather
    /// than its `anchor` point) sits where `anchor` put it.
    pub fn pinned(self, anchor: Anchor, origin: Anchor) -> Rect {
        let (ax, ay) = fractions(anchor);
        let (ox, oy) = fractions(origin);
        let (w, h) = (self.w as i32, self.h as i32);
        let x = self.x + (ax - ox) * w / 2;
        let y = self.y + (ay - oy) * h / 2;
        Rect::new(x, y, self.w, self.h)
    }
}

/// Where an anchor sits along each axis, in halves: 0 start, 1 middle, 2 end.
fn fractions(anchor: Anchor) -> (i32, i32) {
    match anchor {
        Anchor::TopLeft => (0, 0),
        Anchor::Top => (1, 0),
        Anchor::TopRight => (2, 0),
        Anchor::Left => (0, 1),
        Anchor::Center => (1, 1),
        Anchor::Right => (2, 1),
        Anchor::BottomLeft => (0, 2),
        Anchor::Bottom => (1, 2),
        Anchor::BottomRight => (2, 2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchors_place_children_on_any_screen_ratio() {
        let screen = Rect::new(0, 0, 400, 240);
        assert_eq!(
            screen.place(Anchor::Bottom, (0, -3), (182, 22)),
            Rect::new(109, 215, 182, 22)
        );
        assert_eq!(
            screen.place(Anchor::TopRight, (-4, 4), (10, 10)),
            Rect::new(386, 4, 10, 10)
        );
        assert_eq!(
            screen.place(Anchor::Center, (0, 0), (2, 2)),
            Rect::new(199, 119, 2, 2)
        );
        assert!(
            Rect::new(10, 10, 5, 5).contains(14, 14) && !Rect::new(10, 10, 5, 5).contains(15, 10)
        );
    }

    #[test]
    fn a_pinned_rect_keeps_its_origin_in_place() {
        let screen = Rect::new(0, 0, 320, 200);
        let short = screen.place(Anchor::Bottom, (-100, -20), (10, 12));
        let long = screen.place(Anchor::Bottom, (-100, -20), (30, 12));
        let right = |rect: Rect| rect.pinned(Anchor::Bottom, Anchor::Right);
        let edge = |rect: Rect| rect.x + rect.w as i32;
        assert_eq!(
            edge(right(short)),
            edge(right(long)),
            "the right edge stays"
        );
        assert_eq!(edge(right(short)), 160 - 100);
        let middle = right(short).y + right(short).h as i32 / 2;
        assert_eq!(middle, 200 - 20, "its middle on the anchor's height");
    }
}

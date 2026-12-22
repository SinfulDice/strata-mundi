use crate::shape::{Shape, WallShape};

/// What a wall joins, and what lies on it. A straight wall has no post unless something
/// on top needs one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WallState {
    /// Bits north 1, south 2, east 4, west 8 (the order of `FRONTS`).
    pub links: u8,
    pub post: bool,
    pub raised: bool,
}

const NORTH_SOUTH: u8 = 0b0011;
const EAST_WEST: u8 = 0b1100;

impl WallState {
    /// Sixteen links, and the two straight walls again with a post; each low, then raised.
    const LOW: u8 = 18;
    pub const COUNT: u8 = Self::LOW * 2;

    pub fn new(links: u8, wants_post: bool, raised: bool) -> Self {
        let links = links & 15;
        let straight = matches!(links, NORTH_SOUTH | EAST_WEST);
        Self {
            links,
            post: !straight || wants_post,
            raised,
        }
    }

    pub fn code(self) -> u8 {
        let low = match (self.links, self.post) {
            (NORTH_SOUTH, true) => 16,
            (EAST_WEST, true) => 17,
            (links, _) => links,
        };
        low + if self.raised { Self::LOW } else { 0 }
    }

    pub fn from_code(code: u8) -> Self {
        let (low, raised) = (code % Self::LOW, code >= Self::LOW);
        match low {
            16 => Self::new(NORTH_SOUTH, true, raised),
            17 => Self::new(EAST_WEST, true, raised),
            links => Self::new(links, false, raised),
        }
    }

    pub(super) fn suffix(self) -> String {
        let mut suffix = String::from("__");
        for (side, letter) in ['n', 's', 'e', 'w'].into_iter().enumerate() {
            if self.links & (1 << side) != 0 {
                suffix.push(letter);
            }
        }
        if self.post {
            suffix.push_str("_post");
        }
        if self.raised {
            suffix.push_str("_raised");
        }
        suffix
    }

    pub fn shape(self) -> Shape {
        Shape::Wall(WallShape {
            links: self.links,
            post: self.post,
            raised: self.raised,
        })
    }
}

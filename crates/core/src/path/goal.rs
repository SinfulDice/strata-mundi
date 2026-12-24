use glam::{DVec2, DVec3};

/// Extra cost per block closer to what is fled.
const TOWARDS_DANGER: f64 = 4.0;
/// For who walks, how far above or below its goal it may stop.
const REACH_UP: f64 = 1.5;
const DIAGONAL: f64 = std::f64::consts::SQRT_2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Goal {
    /// Feet at most `within` blocks from `at` (never asked closer than the next cell).
    Reach { at: DVec3, within: f64 },
    /// At least `distance` blocks away from `from`, seen from above.
    Flee { from: DVec3, distance: f64 },
}

fn flat(offset: DVec3) -> DVec2 {
    DVec2::new(offset.x, offset.z)
}

/// Shortest way over a grid with diagonals.
fn octile(offset: DVec2) -> f64 {
    let (a, b) = (offset.x.abs(), offset.y.abs());
    a.max(b) + (DIAGONAL - 1.0) * a.min(b)
}

impl Goal {
    /// The place it is about.
    pub fn center(&self) -> DVec3 {
        match *self {
            Self::Reach { at, .. } => at,
            Self::Flee { from, .. } => from,
        }
    }

    /// `free`: moves up and down as it likes.
    pub fn is_met(&self, feet: DVec3, free: bool) -> bool {
        match *self {
            Self::Reach { at, within } => {
                let offset = feet - at;
                match free {
                    true => offset.length() <= within.max(0.9),
                    false => {
                        flat(offset).length() <= within.max(DIAGONAL / 2.0 + 1e-6)
                            && offset.y.abs() <= REACH_UP
                    }
                }
            }
            Self::Flee { from, distance } => flat(feet - from).length() >= distance,
        }
    }

    /// About what is left to walk: less than a block too much.
    pub(super) fn estimate(&self, feet: DVec3, free: bool) -> f64 {
        match *self {
            Self::Reach { at, within } => {
                let offset = feet - at;
                let over = octile(flat(offset));
                let left = if free { over.max(offset.y.abs()) } else { over };
                (left - (within - 1.0).max(0.0) * DIAGONAL).max(0.0)
            }
            Self::Flee { from, distance } => (distance - flat(feet - from).length()).max(0.0),
        }
    }

    /// How far from being met, to choose the best place of a path that does not get there.
    pub(super) fn shortfall(&self, feet: DVec3) -> f64 {
        match *self {
            Self::Reach { at, .. } => feet.distance(at),
            Self::Flee { from, .. } => -flat(feet - from).length(),
        }
    }

    pub(super) fn detour(&self, from: DVec3, to: DVec3) -> f64 {
        match *self {
            Self::Reach { .. } => 0.0,
            Self::Flee { .. } => {
                (self.shortfall(to) - self.shortfall(from)).max(0.0) * TOWARDS_DANGER
            }
        }
    }
}

//! The way from one place to another for a creature: A* over the blocks (`search`), from
//! one resting place to the next (`ground` for those who walk, `open` for those who swim or
//! fly), then straightened (`route`). Pure: it only reads a `Grid`, which may be a `Region`
//! of the world handed to another thread.

mod block;
mod follow;
mod goal;
mod ground;
mod open;
mod probe;
mod region;
mod route;
mod search;
#[cfg(test)]
mod tests;
mod walker;

pub use block::{Grid, PathBlock, PathBlocks};
pub use follow::{Follow, Progress, Stride};
pub use goal::Goal;
pub use region::Region;
pub use route::{End, Route, Step, Waypoint};
pub use search::{Limits, find};
pub use walker::Walker;

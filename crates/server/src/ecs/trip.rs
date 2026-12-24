//! Where a creature is going (`game/mobs/travel.rs` takes it there).

use super::Entity;
use crate::loader::Zone;
use glam::DVec3;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use strata_core::path::{Follow, Goal};

/// What a creature is asked to reach. Distances in blocks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Aim {
    /// Feet within `within` of a place.
    Place { at: DVec3, within: f64 },
    /// Near another entity, wherever it goes.
    Entity { entity: Entity, within: f64 },
    /// So far away from a place, whichever way.
    Away { from: DVec3, distance: f64 },
}

/// How it is getting on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Travel {
    /// Going nowhere.
    #[default]
    Idle,
    /// Its way is being looked for; it stands still.
    Searching,
    Going,
    /// There. Near an entity, it sets off again when that one moves away.
    Arrived,
    /// As near as it can get. It tries again now and then, and when a block changes.
    Partial,
    /// No way at all, or held back by something. It tries again now and then.
    Blocked,
    /// The entity it went to is gone.
    Lost,
}

/// A search going on; letting go of it cancels it.
#[derive(Debug)]
pub struct Ticket {
    pub id: u64,
    pub cancelled: Arc<AtomicBool>,
}

impl Drop for Ticket {
    fn drop(&mut self) {
        self.cancelled.store(true, Ordering::Relaxed);
    }
}

/// The travel of a creature towards its aim.
#[derive(Debug)]
pub struct Trip {
    pub aim: Aim,
    pub run: bool,
    pub state: Travel,
    pub follow: Option<Follow>,
    pub search: Option<Ticket>,
    /// What the last search was asked for.
    pub sought: Option<Goal>,
    /// The blocks have been looked at up to this change (`Changes::count`).
    pub looked: u64,
    /// No new search before this tick, unless something moved since the last one.
    pub not_before: u64,
    pub asked: u64,
    /// Having failed, the blocks whose change may open a way.
    pub watched: Option<Zone>,
    /// Failures in a row, and where the last one was: getting on from there clears them.
    pub failures: u32,
    pub failed_at: DVec3,
}

impl Trip {
    pub fn new(aim: Aim, run: bool) -> Self {
        Self {
            aim,
            run,
            state: Travel::Searching,
            follow: None,
            search: None,
            sought: None,
            looked: 0,
            not_before: 0,
            asked: 0,
            watched: None,
            failures: 0,
            failed_at: DVec3::ZERO,
        }
    }
}

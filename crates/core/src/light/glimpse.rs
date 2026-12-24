//! How bright one place is, for who does not keep the light of the whole world: a short
//! search around it, much cheaper than lighting its columns.

use super::{Channel, LightTable, MAX_LIGHT};
use crate::content::{BlockId, Face};
use crate::coords::{BlockPos, WORLD_HEIGHT};
use std::collections::{HashSet, VecDeque};

/// Farthest the lamps and the open sky are looked for, in steps.
const REACH: u8 = 10;
/// The sky is looked for above one place in so many each way.
const EVERY: i32 = 3;
/// Share of the daylight there is at night.
const MOONLIGHT: f64 = 0.25;

/// The light at `at`, 0 to 15, near what `Lighting` would tell. `daylight`: 0 at night, 1 by
/// day. `None` for a block not loaded, which stops all light.
pub fn glimpse(
    at: BlockPos,
    table: &LightTable,
    daylight: f64,
    block: impl Fn(BlockPos) -> Option<BlockId>,
) -> f64 {
    let sun = MOONLIGHT + (1.0 - MOONLIGHT) * daylight.clamp(0.0, 1.0);
    let is_open = |from: BlockPos| {
        (from.y + 1..WORLD_HEIGHT).all(|y| {
            block(BlockPos { y, ..from }).is_some_and(|above| table.opacity(above) < MAX_LIGHT)
        })
    };
    let Some(here) = block(at) else {
        return 0.0;
    };
    let mut best = f64::from(table.emission(here));
    let mut seen = HashSet::from([at]);
    // The light left of a full lamp here once it has come to `at`: the way is the same.
    let mut queue = VecDeque::from([(at, here, MAX_LIGHT)]);
    while let Some((pos, id, left)) = queue.pop_front() {
        let sky = f64::from(left) * sun;
        let looked = (pos.x - at.x) % EVERY == 0 && (pos.z - at.z) % EVERY == 0 && pos.y == at.y;
        if looked && sky > best && is_open(pos) {
            best = sky;
        }
        for face in Face::ALL {
            let next = pos.neighbour(face);
            let Some(other) = block(next) else {
                continue;
            };
            let lost = MAX_LIGHT - left;
            let shine = f64::from(table.emission(other).saturating_sub(lost + 1));
            best = best.max(shine);
            let level = table.passing(Channel::Block, left, (id, face), other);
            if level > MAX_LIGHT - REACH && f64::from(level) > best && seen.insert(next) {
                queue.push_back((next, other, level));
            }
        }
    }
    best
}

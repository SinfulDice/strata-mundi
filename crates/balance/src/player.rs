//! The average player of the estimates. Written before looking at the results, and printed
//! in the report: change the packs to reach a target, never these.

use crate::csv::number;

/// Every guess the simulations rest on.
#[derive(Debug, Clone, Copy)]
pub struct Player {
    /// Blocks per second on foot (`physics`).
    pub walk: f64,
    /// Seconds to aim at the next block.
    pub aim: f64,
    /// Seconds per craft at a table, its ingredients laid by the recipe book.
    pub craft: f64,
    /// Share of a furnace's time spent waiting for it rather than doing something else.
    pub furnace_wait: f64,
    /// Width of ground looked at while walking on the surface, in blocks.
    pub sight: f64,
    /// New blocks of cave floor covered per second: torches, detours, dead ends.
    pub cave_floor: f64,
    /// Share of the underground time spent digging a tunnel; the rest in caves.
    pub tunnel_share: f64,
    /// Ways down to the ores (and back up) per stage.
    pub trips: f64,
    /// Time played for one second of work towards the goal: nights, food, building,
    /// tidying up, getting lost, looking around.
    pub detours: f64,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            walk: 4.3,
            aim: 0.25,
            craft: 2.0,
            furnace_wait: 0.25,
            sight: 16.0,
            cave_floor: 3.0,
            tunnel_share: 0.5,
            trips: 2.0,
            detours: 2.0,
        }
    }
}

impl Player {
    /// The assumptions as lines of the report.
    pub fn describe(&self) -> Vec<String> {
        vec![
            format!("marche à {} blocs/s", number(self.walk)),
            format!("{} s pour viser le bloc suivant", number(self.aim)),
            format!("{} s par fabrication", self.craft),
            format!(
                "attend devant le four {:.0} % du temps de cuisson",
                self.furnace_wait * 100.0
            ),
            format!(
                "en surface, voit une bande de {} blocs de large",
                self.sight
            ),
            format!(
                "en grotte, découvre {} blocs de sol par seconde (torches, détours, culs-de-sac)",
                self.cave_floor
            ),
            format!(
                "sous terre, passe {:.0} % du temps en tunnel (2 × 1), le reste en grotte",
                self.tunnel_share * 100.0
            ),
            format!(
                "creuse un escalier jusqu'aux minerais, le prolonge pour descendre plus bas, et y \
                 fait {} allers-retours par palier",
                self.trips
            ),
            format!(
                "joue {} s pour 1 s de travail utile (nuits, repas, construction, rangement, hésitations)",
                self.detours
            ),
        ]
    }
}

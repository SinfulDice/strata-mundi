use crate::pack::PackError;
use serde::Deserialize;

/// Slots of a container block, in rows of nine.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename = "Container", deny_unknown_fields)]
pub struct ContainerDef {
    /// 1 to 6; an upgradable container has its tier's rows instead.
    #[serde(default)]
    pub rows: u8,
    /// Two of them side by side open as one (double chest).
    #[serde(default)]
    pub joins: bool,
    /// Its family and storage tier: rows, upgrade slots, kits.
    #[serde(default)]
    pub upgradable: Option<crate::storage::Upgradable>,
}

impl ContainerDef {
    pub const COLUMNS: usize = 9;
    pub const MAX_ROWS: u8 = 6;

    pub fn slots(&self) -> usize {
        usize::from(self.rows) * Self::COLUMNS
    }
}

/// What a work station block opens.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub enum StationDef {
    /// A crafting grid of this side (3 for the crafting table).
    Crafting(u8),
    /// One input cut into the variant chosen in a list (`stonecutting/` recipes).
    Stonecutter,
    /// An item and a material: upgrades (`upgrades/`) and repairs.
    Anvil,
    /// Four cells and a list of recipes (`bench_recipes/` naming this bench).
    Bench(crate::id::Identifier),
    /// A banner, a dye and a list of patterns (`banner_patterns/`).
    BannerLoom,
    /// One cell: studying what lies in it reveals its recipes and numbers (milestone 13).
    Study,
}

/// A crafting grid of 1 to 3 cells a side; other stations need nothing.
pub(super) fn valid_station(
    station: &StationDef,
    source: &std::path::Path,
    errors: &mut Vec<PackError>,
) -> bool {
    let StationDef::Crafting(side) = *station else {
        return true;
    };
    let valid = (1..=crate::crafting::MAX_GRID as u8).contains(&side);
    if !valid {
        errors.push(PackError::invalid(source, "crafting grid: 1 to 3 cells"));
    }
    valid
}

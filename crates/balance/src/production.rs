//! What stations and tools turn out per hour.

use crate::csv::{Table, number};
use crate::mining::{World, ore_rate};
use crate::tables::Book;
use std::collections::BTreeMap;
use std::fmt::Write;
use strata_core::content::TICKS_PER_SECOND;
use strata_core::cooking::{DEFAULT_COOK_TIME, FurnaceStats};

const HOUR: f64 = 3600.0;

pub fn describe(text: &mut String, book: &Book<'_>) -> anyhow::Result<()> {
    writeln!(
        text,
        "## Production\n\n### Fours\n\nSans module, une cuisson ordinaire de {} s :\n",
        number(f64::from(DEFAULT_COOK_TIME) / f64::from(TICKS_PER_SECOND)),
    )?;
    text.push_str(&furnaces(book.world).markdown());
    writeln!(
        text,
        "\n### Minage\n\nBlocs de minerai par heure de travail utile, tunnels et grottes \
         mêlés, avec la pioche de chaque palier (vide : palier trop faible) :\n"
    )?;
    text.push_str(&mining(book).markdown());
    writeln!(
        text,
        "\nAucune machine n'existe encore : la cible de la voie mécanique se mesurera avec elles.\n"
    )?;
    Ok(())
}

/// One line per furnace block, its turned and lit variants left out.
fn furnaces(world: &World<'_>) -> Table {
    let content = &world.game.content;
    let mut table = Table::new(&[
        "Four",
        "Cuissons par heure",
        "Cuissons par charbon",
        "Une pile de 64 (min)",
    ]);
    let mut rows: BTreeMap<String, [f64; 2]> = BTreeMap::new();
    for (block, _, entry) in content.blocks.iter() {
        let Some(def) = &entry.furnace else {
            continue;
        };
        let Some(tier) = content.cooking.tier(&def.tier) else {
            continue;
        };
        let stats = FurnaceStats::new(def, tier, &[]);
        let cook = f64::from(DEFAULT_COOK_TIME) * stats.time_factor;
        let coal = content.cooking.reference_fuel().unwrap_or(0);
        let per_hour = HOUR * f64::from(TICKS_PER_SECOND) / cook;
        let per_coal = f64::from(stats.burn_ticks(coal)) / cook;
        let name = content
            .block_name(block)
            .map_or_else(String::new, ToString::to_string);
        rows.insert(name, [per_hour, per_coal]);
    }
    for (name, [per_hour, per_coal]) in rows {
        table.row([
            format!("`{name}`"),
            number(per_hour),
            number(per_coal),
            number(64.0 * 60.0 / per_hour),
        ]);
    }
    table
}

fn mining(book: &Book<'_>) -> Table {
    let world = book.world;
    let names = world
        .ores
        .iter()
        .map(|ore| world.game.block_id(ore.blocks[0]));
    let header: Vec<String> = std::iter::once("Pioche".to_owned()).chain(names).collect();
    let header: Vec<&str> = header.iter().map(String::as_str).collect();
    let mut table = Table::new(&header);
    for stage in book.stages {
        let tool = stage
            .pickaxe
            .and_then(|item| world.game.content.items.get(item)?.tool.as_ref());
        let Some(tool) = tool else {
            continue;
        };
        let rate = |ore: &crate::mining::Ore| {
            let blocks = ore_rate(&world.mine(ore.heights.clone(), tool), ore) * HOUR;
            if blocks > 0.0 {
                number(blocks.round())
            } else {
                String::new()
            }
        };
        let cells = world.ores.iter().map(rate);
        table.row(std::iter::once(stage.tier.name().to_owned()).chain(cells));
    }
    table
}

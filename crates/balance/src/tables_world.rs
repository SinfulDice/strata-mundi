//! The tables of what the world gives: raw items per tier, ores per height.

use crate::csv::{Table, number};
use crate::tables::Book;
use std::collections::BTreeMap;
use strata_core::content::BlockId;

/// Width of the height bands of `minerais.csv`.
const BAND: i32 = 16;

impl Book<'_> {
    /// Each raw item with the tools of each tier, where it can be had.
    pub fn farming(&self) -> Table {
        let mut table = Table::new(&[
            "objet",
            "nom",
            "outils",
            "bloc",
            "outil",
            "objets_par_bloc",
            "casse_s",
            "recherche_s",
            "usure_s",
            "secondes_par_objet",
            "objets_par_heure",
        ]);
        let game = self.world.game;
        let hands = ("mains nues".to_owned(), Vec::new());
        let sets = self
            .stages
            .iter()
            .map(|s| (s.tier.name().to_owned(), s.tools.clone()));
        let mut rows = Vec::new();
        for (rank, (set, tools)) in std::iter::once(hands).chain(sets).enumerate() {
            for (item, source) in self.world.sources(&tools, &self.ledger.prices) {
                // Bare hands already do it: the tier changes nothing.
                if rank > 0 && source.tool.is_none() {
                    continue;
                }
                let tool = source
                    .tool
                    .map_or_else(String::new, |tool| game.item_id(tool));
                let row = vec![
                    game.item_id(item),
                    self.name(item),
                    set.clone(),
                    game.block_id(source.block),
                    tool,
                    number(source.drops),
                    number(source.breaking),
                    number(source.finding),
                    number(source.wear),
                    number(source.seconds()),
                    number((3600.0 / source.seconds()).round()),
                ];
                rows.push(((game.item_id(item), rank), row));
            }
        }
        rows.sort();
        rows.into_iter().for_each(|(_, row)| table.row(row));
        table
    }

    /// What the generator puts at each height, measured.
    pub fn ores(&self) -> Table {
        let mut table = Table::new(&[
            "minerai",
            "hauteurs",
            "blocs_par_colonne",
            "par_100_m_de_tunnel",
            "par_1000_blocs_de_sol_de_grotte",
        ]);
        let survey = self.world.survey;
        let top = survey.layers.keys().last().copied().unwrap_or(0);
        for ore in self.world.ores {
            let sum = |counts: &BTreeMap<BlockId, u64>| {
                let count = |block| counts.get(block).copied().unwrap_or(0);
                ore.blocks.iter().map(count).sum::<u64>() as f64
            };
            let density: f64 = ore.blocks.iter().map(|&block| survey.density(block)).sum();
            for low in (0..top).step_by(BAND as usize) {
                let tunnels = survey.tunnels_between(low..low + BAND);
                let caves = survey.caves_between(low..low + BAND);
                if sum(&tunnels.ores) + sum(&caves.ores) == 0.0 {
                    continue;
                }
                table.row([
                    self.world.game.block_id(ore.blocks[0]),
                    format!("{low} à {}", low + BAND - 1),
                    number(density),
                    number(100.0 * sum(&tunnels.ores) / tunnels.metres.max(1) as f64),
                    number(1000.0 * sum(&caves.ores) / caves.floor.max(1) as f64),
                ]);
            }
        }
        table
    }
}

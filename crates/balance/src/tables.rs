//! The CSV files of `docs/equilibrage/`.

use crate::combat;
use crate::cost::{Bill, Origin};
use crate::csv::{Table, number};
use crate::economy::Ledger;
use crate::gear::Stage;
use crate::mining::World;
use std::path::Path;
use strata_core::content::{BlockId, Item, ItemId};
use strata_core::id::Identifier;

/// What every table reads.
pub struct Book<'a> {
    pub world: &'a World<'a>,
    pub stages: &'a [Stage],
    pub ledger: &'a Ledger,
}

impl Book<'_> {
    /// `(file, table)`, in a stable order.
    pub fn tables(&self) -> Vec<(&'static str, Table)> {
        vec![
            ("armes.csv", self.weapons()),
            ("outils.csv", self.tools()),
            ("armures.csv", self.armor()),
            ("paliers.csv", self.tiers()),
            ("recettes.csv", self.recipes()),
            ("couts.csv", self.items()),
            ("temps-de-farm.csv", self.farming()),
            ("minerais.csv", self.ores()),
        ]
    }

    pub fn write(&self, dir: &Path) -> anyhow::Result<()> {
        std::fs::create_dir_all(dir)?;
        for (file, table) in self.tables() {
            table.write(&dir.join(file))?;
        }
        Ok(())
    }

    /// Items that are `kind`, by mining level then by name.
    fn sorted(&self, kind: impl Fn(&Item) -> bool) -> Vec<(ItemId, &Identifier, &Item)> {
        let content = &self.world.game.content;
        let level = |item: &Item| {
            let tier = item.gear.tier.as_ref();
            tier.and_then(|tier| Some(content.gear.tiers.get(tier)?.level))
        };
        let all = content.items.iter();
        let mut items: Vec<_> = all.filter(|(_, _, item)| kind(item)).collect();
        items.sort_by_key(|&(_, id, item)| (level(item), item.gear.tier.clone(), id.clone()));
        items
    }

    pub fn name(&self, item: ItemId) -> String {
        self.world.game.content.item_name(item, "fr")
    }

    fn raws(&self, bill: Option<&Bill>) -> String {
        let mut parts: Vec<(String, f64)> = (bill.into_iter())
            .flat_map(|bill| &bill.raws)
            .map(|(&item, &count)| (self.world.game.item_id(item), count))
            .collect();
        parts.sort_by(|a, b| a.0.cmp(&b.0));
        let parts: Vec<String> = (parts.into_iter())
            .map(|(id, count)| format!("{} {id}", number(count)))
            .collect();
        parts.join(" + ")
    }

    /// Seconds and raw materials of one `item`.
    fn cost(&self, item: ItemId) -> [String; 2] {
        let costs = &self.ledger.costs;
        [
            costs.seconds(item).map_or_else(String::new, number),
            self.raws(costs.bill(item)),
        ]
    }

    fn weapons(&self) -> Table {
        let mut table = Table::new(&[
            "objet",
            "nom",
            "palier",
            "degats",
            "coups_par_s",
            "degats_par_s",
            "utilisations",
            "coups_pour_tuer_sans_armure",
            "secondes_pour_tuer_sans_armure",
            "cout_s",
            "matieres_premieres",
        ]);
        for (key, id, item) in self.sorted(|item| item.gear.weapon.is_some()) {
            let Some(weapon) = item.gear.weapon else {
                continue;
            };
            let duel = combat::duel(self.world.game, Some(key), &[]);
            let row = [
                id.to_string(),
                self.name(key),
                tier(item),
                number(f64::from(weapon.damage)),
                number(f64::from(weapon.attack_speed)),
                number(f64::from(weapon.per_second())),
                item.durability
                    .map_or_else(String::new, |uses| uses.to_string()),
                duel.map_or_else(String::new, |duel| duel.blows.to_string()),
                duel.map_or_else(String::new, |duel| number(duel.seconds)),
            ];
            table.row(row.into_iter().chain(self.cost(key)));
        }
        table
    }

    fn tools(&self) -> Table {
        let mut table = Table::new(&[
            "objet",
            "nom",
            "palier",
            "genres",
            "niveau",
            "vitesse",
            "utilisations",
            "pierre_s",
            "pierre_profonde_s",
            "cout_s",
            "matieres_premieres",
        ]);
        let terrain = &self.world.game.worldgen.terrain;
        for (key, id, item) in self.sorted(|item| item.tool.is_some()) {
            let Some(tool) = &item.tool else {
                continue;
            };
            let kinds: Vec<&str> = tool.kinds.iter().map(Identifier::name).collect();
            let breaking = |block: BlockId| {
                let harvested = self.world.harvest_seconds(block, Some(tool));
                harvested.map_or_else(String::new, |s| number(s - self.world.player.aim))
            };
            let row = [
                id.to_string(),
                self.name(key),
                tier(item),
                kinds.join(" "),
                tool.level.to_string(),
                number(f64::from(tool.speed)),
                item.durability
                    .map_or_else(String::new, |uses| uses.to_string()),
                breaking(terrain.stone),
                breaking(terrain.deep_stone),
            ];
            table.row(row.into_iter().chain(self.cost(key)));
        }
        table
    }

    fn armor(&self) -> Table {
        let mut table = Table::new(&[
            "objet",
            "nom",
            "palier",
            "emplacement",
            "poids",
            "protection",
            "absorbe_pct",
            "utilisations",
            "vitesse_perdue_pct",
            "cout_s",
            "matieres_premieres",
        ]);
        for (key, id, item) in self.sorted(|item| item.gear.armor.is_some()) {
            let Some(armor) = &item.gear.armor else {
                continue;
            };
            let absorbed = combat::absorbed(self.world.game, armor.protection);
            let row = [
                id.to_string(),
                self.name(key),
                tier(item),
                item.equip
                    .map_or_else(String::new, |slot| format!("{slot:?}")),
                armor.weight.name().to_owned(),
                armor.protection.to_string(),
                number(absorbed * 100.0),
                item.durability
                    .map_or_else(String::new, |uses| uses.to_string()),
                number(f64::from(armor.burden.speed) * 100.0),
            ];
            table.row(row.into_iter().chain(self.cost(key)));
        }
        table
    }

    /// One line per tier: what its equipment does and costs as a whole.
    pub fn tiers(&self) -> Table {
        let mut table = Table::new(&[
            "palier",
            "niveau",
            "vitesse_pioche",
            "utilisations_pioche",
            "degats_par_s",
            "protection",
            "absorbe_pct",
            "coups_pour_tuer_son_egal",
            "secondes_pour_tuer_son_egal",
            "cout_equipement_s",
            "matieres_premieres",
        ]);
        let game = self.world.game;
        for stage in self.stages {
            let pickaxe = stage.pickaxe.and_then(|item| game.content.items.get(item));
            let sword = stage.sword.and_then(|item| game.content.items.get(item));
            let speed = pickaxe.and_then(|item| Some(item.tool.as_ref()?.speed));
            let uses = pickaxe.and_then(|item| item.durability);
            let damage = sword.and_then(|item| Some(item.gear.weapon?.per_second()));
            let worn = combat::worn(game, &stage.armor);
            let duel = combat::duel(game, stage.sword, &stage.armor);
            let mut bill = Bill::default();
            let mut seconds = 0.0;
            for item in stage.equipment() {
                if let Some(one) = self.ledger.costs.bill(item) {
                    bill.add(one, 1.0);
                }
                seconds += self.ledger.costs.seconds(item).unwrap_or(0.0);
            }
            table.row([
                stage.tier.to_string(),
                stage.level.to_string(),
                speed.map_or_else(String::new, |s| number(f64::from(s))),
                uses.map_or_else(String::new, |u| u.to_string()),
                damage.map_or_else(String::new, |d| number(f64::from(d))),
                worn.protection.to_string(),
                number(combat::absorbed(game, worn.protection) * 100.0),
                duel.map_or_else(String::new, |duel| duel.blows.to_string()),
                duel.map_or_else(String::new, |duel| number(duel.seconds)),
                number(seconds),
                self.raws(Some(&bill)),
            ]);
        }
        table
    }

    /// Every recipe of every station, one line each, per item made.
    fn recipes(&self) -> Table {
        let mut table = Table::new(&[
            "resultat",
            "nom",
            "nombre",
            "moyen",
            "station",
            "recette",
            "ingredients",
            "voie_la_moins_chere",
            "main_s",
            "four_s",
            "matieres_premieres_par_objet",
        ]);
        let game = self.world.game;
        let costs = &self.ledger.costs;
        let mut rows: Vec<Vec<String>> = Vec::new();
        for (index, process) in costs.processes().iter().enumerate() {
            let ingredients: Vec<String> = (process.inputs.iter())
                .map(|(options, count)| self.ingredient(options, *count))
                .collect();
            let bill = costs.process_cost(index);
            let best = costs.origin(process.result) == Some(Origin::Made(index));
            rows.push(vec![
                game.item_id(process.result),
                self.name(process.result),
                number(process.count),
                process.kind.name().to_owned(),
                (process.bench.as_ref()).map_or_else(String::new, ToString::to_string),
                process.id.clone(),
                ingredients.join(" + "),
                if best { "oui" } else { "non" }.to_owned(),
                bill.map_or_else(String::new, |bill| number(bill.hand)),
                bill.map_or_else(String::new, |bill| number(bill.furnace)),
                self.raws(bill),
            ]);
        }
        rows.sort();
        rows.into_iter().for_each(|row| table.row(row));
        table
    }

    fn ingredient(&self, options: &[ItemId], count: f64) -> String {
        let first = options.first().map(|&item| self.world.game.item_id(item));
        let more = match options.len() {
            0 | 1 => String::new(),
            n => format!(" (ou {} autres)", n - 1),
        };
        format!("{} {}{more}", number(count), first.unwrap_or_default())
    }

    /// Every item of the game and its cheapest way; an empty cost has no source yet.
    fn items(&self) -> Table {
        let mut table = Table::new(&["objet", "nom", "origine", "cout_s", "matieres_premieres"]);
        let costs = &self.ledger.costs;
        for (key, id, _) in self.sorted(|_| true) {
            let origin = match costs.origin(key) {
                Some(Origin::Raw) => "monde",
                Some(Origin::Made(index)) => costs.processes()[index].kind.name(),
                None if self.is_supplied(key) => "camp de départ",
                None => "aucune",
            };
            let row = [id.to_string(), self.name(key), origin.to_owned()];
            table.row(row.into_iter().chain(self.cost(key)));
        }
        table
    }

    /// Items with no source in the world: not even the starting camp.
    pub fn without_source(&self) -> Vec<ItemId> {
        let items = self.world.game.content.items.iter();
        items
            .map(|(item, _, _)| item)
            .filter(|&item| self.ledger.costs.bill(item).is_none() && !self.is_supplied(item))
            .collect()
    }

    fn is_supplied(&self, item: ItemId) -> bool {
        self.world.game.content.camp.as_ref().is_some_and(|camp| {
            let hint = camp.hint.as_ref().map(|hint| hint.item);
            let notes = camp.notes.iter().map(|(_, note)| *note);
            let supplies = camp.supplies.iter().map(|(supply, _)| *supply);
            notes.chain(supplies).chain(hint).any(|given| given == item)
        })
    }
}

fn tier(item: &Item) -> String {
    (item.gear.tier.as_ref()).map_or_else(String::new, |tier| tier.name().to_owned())
}

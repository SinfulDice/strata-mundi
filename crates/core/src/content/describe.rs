//! What the interface tells about an item beyond its name: the tool a block needs, what a
//! tool mines.

use super::{BlockTool, Content, Item, ItemAction, ItemId, ItemKind, ToolDef};
use crate::gear::count_slots;
use crate::id::Identifier;
use crate::lang::LANGUAGES;
use std::collections::HashMap;

/// Tooltips of every item in every language, with and without its statistics, written
/// once when the content loads.
pub type TooltipCache = HashMap<(ItemId, &'static str, bool), String>;

impl Item {
    /// Whether the item has numbers the knowledge hides (weapon, armour, worn effects,
    /// upgrade slots, a hammer's sweep, work on blocks).
    pub fn has_hidden_stats(&self) -> bool {
        let gear = &self.gear;
        gear.weapon.is_some()
            || self.bow.is_some()
            || gear.armor.is_some()
            || !gear.worn.is_empty()
            || gear.disguise > 0.0
            || !gear.upgrade_slots.is_empty()
            || self.tool.as_ref().is_some_and(|tool| tool.sweep > 0)
            || self.action == Some(ItemAction::Work)
    }
}

impl Content {
    /// The item's name, then one line per fact (tool needed, tool given), joined by `\n`;
    /// its statistics only when `stats_known` (else a line saying they are still hidden).
    /// From the cache for the game's languages.
    pub fn item_tooltip(&self, item: ItemId, language: &str, stats_known: bool) -> String {
        let cached = LANGUAGES
            .iter()
            .find(|&&known| known == language)
            .and_then(|&known| self.tooltips.get(&(item, known, stats_known)));
        match cached {
            Some(text) => text.clone(),
            None => self.write_tooltip(item, language, stats_known),
        }
    }

    /// Fills `tooltips` (after loading, once translations are known).
    pub(super) fn cache_tooltips(&mut self) {
        let items: Vec<ItemId> = self.items.iter().map(|(key, _, _)| key).collect();
        let tooltips = items
            .into_iter()
            .flat_map(|item| LANGUAGES.iter().map(move |&language| (item, language)))
            .flat_map(|(item, language)| [(item, language, false), (item, language, true)])
            .map(|key| (key, self.write_tooltip(key.0, key.1, key.2)))
            .collect();
        self.tooltips = tooltips;
    }

    fn write_tooltip(&self, item: ItemId, language: &str, stats_known: bool) -> String {
        let mut lines = vec![self.item_name(item, language)];
        if let Some(entry) = self.items.get(item) {
            let block = match entry.kind {
                ItemKind::Block(block) => self.blocks.get(block),
                ItemKind::Flat(_) => None,
            };
            if let Some(tool) = block.and_then(|block| block.tool.as_ref()) {
                lines.push(self.block_tool_text(tool, language));
            }
            if let Some(tool) = &entry.tool {
                lines.push(self.tool_text(tool, language));
            }
            let upgrade = entry.upgrade.as_ref();
            lines.extend(upgrade.and_then(|u| self.upgrade_item_line(u, language)));
            lines.extend(self.bag_item_lines(item, language));
            lines.extend(self.survival_item_lines(item, language));
            let mut gear = self.gear_lines(entry, language);
            let harness = self.harness_line(item, language);
            match entry.has_hidden_stats() {
                true => gear.extend(harness),
                false => lines.extend(harness),
            }
            match (stats_known, gear.is_empty()) {
                (true, _) => lines.extend(gear),
                (false, false) => {
                    lines.push(self.translations.text(language, "knowledge-hidden-stats"))
                }
                (false, true) => {}
            }
            if stats_known || !entry.has_hidden_stats() {
                lines.extend(self.tending_lines(item, entry, language));
            }
            lines.extend(self.wearers_line(item, language));
            lines.extend(self.page_line(item, language));
            lines.extend(self.use_line(entry, language));
            lines.extend(self.made_at_line(item, language));
        }
        lines.join("\n")
    }

    /// « Made at: Forge » for what benches make (bench recipes are all known, D119).
    fn made_at_line(&self, item: ItemId, language: &str) -> Option<String> {
        let mut stations: Vec<String> = (self.benches.list().iter())
            .filter(|recipe| recipe.result == item)
            .filter_map(|recipe| self.bench_name(&recipe.bench, language))
            .collect();
        stations.sort();
        stations.dedup();
        let args = [("stations", stations.join(", "))];
        (!stations.is_empty()).then(|| self.translations.text_with(language, "gear-made-at", &args))
    }

    /// The name of the block that opens `bench`.
    pub fn bench_name(&self, bench: &Identifier, language: &str) -> Option<String> {
        let opens = |block: &super::Block| matches!(&block.station, Some(super::StationDef::Bench(b)) if b == bench);
        let (_, id, _) = self.blocks.iter().find(|(_, _, block)| opens(block))?;
        Some(
            self.translations
                .text(language, &id.translation_key("block")),
        )
    }

    /// Sweep, use on blocks, weapon, armour and upgrade slots of an item.
    fn gear_lines(&self, item: &Item, language: &str) -> Vec<String> {
        let tr = &self.translations;
        let number = |value: f32| tr.short_decimal(language, f64::from(value));
        let mut lines = Vec::new();
        if let Some(sweep) = item.tool.as_ref().map(|t| t.sweep).filter(|&s| s > 0) {
            let blocks = [("blocks", sweep.to_string())];
            lines.push(tr.text_with(language, "mining-tool-sweep", &blocks));
        }
        if item.action == Some(ItemAction::Work) {
            lines.push(tr.text(language, "gear-works-line"));
        }
        if let Some(weapon) = &item.gear.weapon {
            let args = [
                ("damage", number(weapon.damage)),
                ("speed", number(weapon.attack_speed)),
            ];
            lines.push(tr.text_with(language, "gear-weapon-line", &args));
            if weapon.beheading > 0.0 {
                let args = [("points", number(weapon.beheading))];
                lines.push(tr.text_with(language, "gear-beheading-line", &args));
            }
        }
        if item.gear.disguise > 0.0 {
            let args = [("percent", number(item.gear.disguise as f32 * 100.0))];
            lines.push(tr.text_with(language, "gear-disguise-line", &args));
        }
        if let Some(bow) = item.bow.as_ref().map(|bow| &bow.def) {
            let args = [
                ("damage", number(bow.damage)),
                ("seconds", number(bow.draw)),
            ];
            lines.push(tr.text_with(language, "gear-bow-line", &args));
        }
        if let Some(armor) = &item.gear.armor {
            let weight = tr.text(language, &armor.weight.translation_key("armor-weight"));
            let args = [("points", armor.protection.to_string()), ("weight", weight)];
            lines.push(tr.text_with(language, "gear-armor-line", &args));
        }
        if !item.gear.worn.is_empty() {
            let effects: Vec<String> = (item.gear.worn.iter())
                .map(|effect| self.effect_text(effect, language))
                .collect();
            let args = [("effects", effects.join(", "))];
            lines.push(tr.text_with(language, "gear-worn-line", &args));
        }
        if !item.gear.upgrade_slots.is_empty() {
            let slots = [(
                "slots",
                self.slot_counts(&item.gear.upgrade_slots, language),
            )];
            lines.push(tr.text_with(language, "gear-upgrade-line", &slots));
        }
        lines
    }

    /// How a note is read, what a whistle or a grill (campfire) does.
    fn use_line(&self, entry: &super::Item, language: &str) -> Option<String> {
        let grill = match entry.kind {
            ItemKind::Block(id) => self.cooking.grill(id).is_some(),
            ItemKind::Flat(_) => false,
        };
        let calls = entry.utility.instrument == Some(super::Instrument::Whistle);
        let key = match (entry.utility.note, calls, grill) {
            (true, ..) => "note-line",
            (_, true, _) => "whistle-line",
            (.., true) => "grill-line",
            _ => return None,
        };
        Some(self.translations.text(language, key))
    }

    /// « Teaches: Compass, Clock » on a recipe page.
    fn page_line(&self, item: ItemId, language: &str) -> Option<String> {
        let recipes = self.knowledge.page(item)?;
        let names: Vec<String> = (recipes.iter())
            .filter_map(|&recipe| self.recipes.get(recipe))
            .map(|recipe| self.item_name(recipe.result, language))
            .collect();
        let args = [("recipes", names.join(", "))];
        Some(
            self.translations
                .text_with(language, "knowledge-page-line", &args),
        )
    }

    /// « artisanal ×2 », one family after the other.
    pub fn slot_counts(&self, slots: &[Identifier], language: &str) -> String {
        let tr = &self.translations;
        let counts: Vec<String> = count_slots(slots)
            .into_iter()
            .map(|(family, count)| {
                let name = tr.text(language, &family.translation_key("upgrade-slot"));
                let args = [("family", name), ("count", count.to_string())];
                tr.text_with(language, "upgrade-slot-count", &args)
            })
            .collect();
        counts.join(", ")
    }

    /// Translated name of a tool kind (`strata:pickaxe` → « pioche »).
    pub fn tool_name(&self, kind: &Identifier, language: &str) -> String {
        self.translations
            .text(language, &kind.translation_key("tool"))
    }

    /// « Needs a pickaxe of level 2 or more », or « Faster with: axe ».
    pub fn block_tool_text(&self, tool: &BlockTool, language: &str) -> String {
        let name = ("tool", self.tool_name(&tool.kind, language));
        let level = ("level", tool.level.to_string());
        let (key, args) = match (tool.required, tool.level) {
            (true, 0) => ("mining-needs-tool", vec![name]),
            (true, _) => ("mining-needs-tool-level", vec![name, level]),
            (false, _) => ("mining-best-tool", vec![name]),
        };
        self.translations.text_with(language, key, &args)
    }

    fn tool_text(&self, tool: &ToolDef, language: &str) -> String {
        let kinds: Vec<String> = tool
            .kinds
            .iter()
            .map(|kind| self.tool_name(kind, language))
            .collect();
        let args = [
            ("tools", kinds.join(", ")),
            ("level", tool.level.to_string()),
            (
                "speed",
                self.translations
                    .short_decimal(language, f64::from(tool.speed)),
            ),
        ];
        self.translations
            .text_with(language, "mining-tool-line", &args)
    }
}

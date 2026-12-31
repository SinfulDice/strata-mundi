//! `/gamerule`: each world option of `strata_protocol::gamerules::GAME_RULES` paired with
//! the field of `WorldMeta` holding it. Values are read and written as text, checked
//! against the rule's kind first; the game then takes all the options again.

use crate::game::Game;
use crate::save::WorldMeta;
use strata_core::companion::CompanionDeath;
use strata_core::inventory::DurabilityMode;
use strata_core::spawning::MonsterDoors;
use strata_core::survival::DeathItems;
use strata_protocol::gamerules::{GAME_RULES, RuleSpec};

/// A world option seen as text.
trait RuleValue {
    fn show(&self) -> String;
    /// `text` was already checked against the rule's kind.
    fn set(&mut self, text: &str) -> bool;
}

impl RuleValue for bool {
    fn show(&self) -> String {
        self.to_string()
    }

    fn set(&mut self, text: &str) -> bool {
        text.parse().map(|value| *self = value).is_ok()
    }
}

impl RuleValue for u16 {
    fn show(&self) -> String {
        self.to_string()
    }

    fn set(&mut self, text: &str) -> bool {
        text.parse().map(|value| *self = value).is_ok()
    }
}

/// `None` is « as the packs say », written `default`.
impl RuleValue for Option<u32> {
    fn show(&self) -> String {
        self.map_or_else(|| "default".to_owned(), |v| v.to_string())
    }

    fn set(&mut self, text: &str) -> bool {
        *self = text.parse().ok();
        true
    }
}

impl RuleValue for DeathItems {
    fn show(&self) -> String {
        self.name().to_owned()
    }

    fn set(&mut self, text: &str) -> bool {
        Self::from_name(text).map(|value| *self = value).is_some()
    }
}

impl RuleValue for DurabilityMode {
    fn show(&self) -> String {
        match self {
            Self::Break => "break",
            Self::KeepBroken => "keep",
        }
        .to_owned()
    }

    fn set(&mut self, text: &str) -> bool {
        *self = match text {
            "break" => Self::Break,
            "keep" => Self::KeepBroken,
            _ => return false,
        };
        true
    }
}

impl RuleValue for CompanionDeath {
    fn show(&self) -> String {
        match self {
            Self::Rest => "rest",
            Self::Die => "die",
        }
        .to_owned()
    }

    fn set(&mut self, text: &str) -> bool {
        *self = match text {
            "rest" => Self::Rest,
            "die" => Self::Die,
            _ => return false,
        };
        true
    }
}

impl RuleValue for MonsterDoors {
    fn show(&self) -> String {
        match self {
            Self::Hard => "hard",
            Self::Never => "never",
            Self::Always => "always",
        }
        .to_owned()
    }

    fn set(&mut self, text: &str) -> bool {
        *self = match text {
            "hard" => Self::Hard,
            "never" => Self::Never,
            "always" => Self::Always,
            _ => return false,
        };
        true
    }
}

type Field = fn(&mut WorldMeta) -> &mut dyn RuleValue;

/// The field of each rule, by name (same names as `GAME_RULES`).
const FIELDS: [(&str, Field); 30] = [
    ("hunger", |m| &mut m.survival.hunger),
    ("thirst", |m| &mut m.survival.thirst),
    ("stamina", |m| &mut m.survival.stamina),
    ("temperature", |m| &mut m.survival.temperature),
    ("fall_damage", |m| &mut m.survival.fall_damage),
    ("needs_rate", |m| &mut m.survival.rate),
    ("on_death", |m| &mut m.on_death),
    ("hardcore", |m| &mut m.hardcore),
    ("storage_magnets", |m| &mut m.storage_magnets),
    ("item_lifetime", |m| &mut m.item_lifetime),
    ("discover_recipes", |m| &mut m.discover_recipes),
    ("discover_stats", |m| &mut m.discovery.stats),
    ("discover_lore", |m| &mut m.discovery.lore),
    ("gear_mobility", |m| &mut m.gear_mobility),
    ("durability", |m| &mut m.durability),
    ("day_cycle", |m| &mut m.day_cycle),
    ("fluids", |m| &mut m.fluids.flow),
    ("fire_spread", |m| &mut m.fire.spread),
    ("fire_destroy", |m| &mut m.fire.destroy),
    ("structural_integrity", |m| &mut m.structure.enabled),
    ("structural_radius", |m| &mut m.structure.radius),
    ("creature_spawning", |m| &mut m.creature_spawning),
    ("monsters", |m| &mut m.monsters),
    ("wild_danger", |m| &mut m.wild_danger),
    ("creatures_change_blocks", |m| {
        &mut m.creatures_change_blocks
    }),
    ("monsters_break_doors", |m| &mut m.monsters_break_doors),
    ("explosions_break_blocks", |m| {
        &mut m.explosions_break_blocks
    }),
    ("companion_limit", |m| &mut m.companion_limit),
    ("companion_death", |m| &mut m.companion_death),
    ("advancements", |m| &mut m.advancements),
];

fn field(name: &str) -> Option<Field> {
    FIELDS.iter().find(|(n, _)| *n == name).map(|(_, f)| *f)
}

/// The value of `rule` in `meta`, as `/gamerule` shows it.
pub fn read(meta: &mut WorldMeta, rule: &RuleSpec) -> Option<String> {
    Some(field(rule.name)?(meta).show())
}

/// Every rule and its value, in the order of `GAME_RULES`.
pub fn read_all(meta: &mut WorldMeta) -> Vec<(&'static str, String)> {
    (GAME_RULES.iter())
        .filter_map(|rule| Some((rule.name, read(meta, rule)?)))
        .collect()
}

/// Sets `rule` from `text`; `None` when the value is refused. Returns the value as
/// written.
pub fn write(meta: &mut WorldMeta, rule: &RuleSpec, text: &str) -> Option<String> {
    let value = rule.kind.normalize(text)?;
    let slot = field(rule.name)?(meta);
    slot.set(&value).then(|| slot.show())
}

/// Hands every world option of `meta` to the game (at start and after `/gamerule`).
pub fn apply(game: &mut Game, meta: &WorldMeta) {
    game.set_recipe_discovery(meta.discover_recipes);
    game.set_discovery(meta.discovery);
    game.durability = meta.durability;
    game.set_gear_mobility(meta.gear_mobility);
    game.set_storage_magnets(meta.storage_magnets);
    game.set_survival_options(meta.survival);
    game.set_death_items(meta.on_death);
    game.set_hardcore(meta.hardcore);
    game.set_item_lifetime(meta.item_lifetime);
    game.set_fluid_settings(meta.fluids);
    game.set_fire_settings(meta.fire);
    game.set_structure_settings(meta.structure);
    game.set_commands_allowed(meta.may_cheat());
    game.set_monsters(meta.monsters);
    game.set_wild_danger(meta.wild_danger);
    game.set_companion_limit(meta.companion_limit);
    game.set_companions_rest(meta.companion_death == CompanionDeath::Rest);
    game.set_creature_spawning(meta.creature_spawning);
    game.set_creatures_change_blocks(meta.creatures_change_blocks);
    game.set_monster_doors(meta.monsters_break_doors);
    game.set_explosions_break_blocks(meta.explosions_break_blocks);
    game.set_advancements(meta.advancements);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_rule_has_its_field() {
        for rule in &GAME_RULES {
            assert!(field(rule.name).is_some(), "{}", rule.name);
        }
        assert_eq!(FIELDS.len(), GAME_RULES.len());
    }
}

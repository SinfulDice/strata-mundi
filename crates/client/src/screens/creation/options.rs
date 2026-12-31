//! « More options » of the new world menu: survival gauges, world rules and what is
//! learnt by playing. Every button turns one option or steps through its values.

use super::{CreateForm, Page};
use crate::screens::menu::Shared;
use crate::ui::ScreenModel;
use strata_core::companion::CompanionDeath;
use strata_core::inventory::DurabilityMode;
use strata_core::spawning::MonsterDoors;
use strata_core::survival::SurvivalOptions;

/// Seconds items stay on the ground, offered in turn (`None`: as the packs say, 0:
/// forever).
const ITEM_LIFETIMES: [Option<u32>; 5] = [None, Some(60), Some(900), Some(3600), Some(0)];

/// Fire spreads, fire destroys: the states of the one fire button, in turn.
const FIRE_STATES: [(bool, bool); 4] = [(true, true), (true, false), (false, true), (false, false)];

/// Monsters, and how much more dangerous it is far from lights and buildings: the states of
/// the one monsters button, in turn.
const MONSTER_STATES: [(bool, u16); 4] = [(true, 100), (true, 200), (false, 100), (true, 0)];

const MONSTER_DOORS: [MonsterDoors; 3] = [
    MonsterDoors::Hard,
    MonsterDoors::Never,
    MonsterDoors::Always,
];

/// Companions that go along at once, offered in turn (`None`: as the packs say).
const COMPANION_LIMITS: [Option<u32>; 6] = [None, Some(0), Some(1), Some(2), Some(5), Some(8)];

pub struct WorldOptionsModel<'a> {
    pub form: &'a mut CreateForm,
    pub shared: Shared<'a>,
}

/// The value after `current` in `all`, back to the first after the last.
pub(super) fn next<T: Copy + PartialEq>(all: &[T], current: T) -> T {
    let at = all.iter().position(|&v| v == current).unwrap_or(0);
    all.get((at + 1) % all.len().max(1))
        .copied()
        .unwrap_or(current)
}

impl WorldOptionsModel<'_> {
    fn toggle(&self, key: &str, arg: &str, on: bool) -> String {
        let value = if on { "on" } else { "off" };
        self.shared.tr_with(key, &[(arg, value.to_owned())])
    }

    fn fire(&self) -> &'static str {
        match (self.form.fire_spread, self.form.fire_destroy) {
            (true, true) => "all",
            (true, false) => "spread",
            (false, true) => "destroy",
            (false, false) => "off",
        }
    }

    fn monsters(&self) -> &'static str {
        match (self.form.monsters, self.form.wild_danger) {
            (false, _) => "off",
            (true, 0) => "even",
            (true, 1..=100) => "wild",
            (true, _) => "fierce",
        }
    }

    fn item_lifetime(&self) -> String {
        match self.form.item_lifetime {
            None => self.shared.tr("ui-new-world-items-default"),
            Some(0) => self.shared.tr("ui-new-world-items-forever"),
            Some(seconds) => self.shared.tr_with(
                "ui-new-world-items-minutes",
                &[("minutes", (seconds / 60).to_string())],
            ),
        }
    }

    /// The on/off option behind a button.
    fn flag(&mut self, id: &str) -> Option<&mut bool> {
        let form = &mut *self.form;
        Some(match id {
            "fluids" => &mut form.fluids,
            "day_cycle" => &mut form.day_cycle,
            "structure" => &mut form.structural_integrity,
            "creature_spawning" => &mut form.creature_spawning,
            "creature_blocks" => &mut form.creatures_change_blocks,
            "explosions" => &mut form.explosions_break_blocks,
            "recipes" => &mut form.discover_recipes,
            "stats" => &mut form.discovery.stats,
            "lore" => &mut form.discovery.lore,
            "gear_mobility" => &mut form.gear_mobility,
            "storage_magnets" => &mut form.storage_magnets,
            "start_camp" => &mut form.start_camp,
            "advancements" => &mut form.advancements,
            "hunger" => &mut form.survival.hunger,
            "thirst" => &mut form.survival.thirst,
            "stamina" => &mut form.survival.stamina,
            "temperature" => &mut form.survival.temperature,
            "fall_damage" => &mut form.survival.fall_damage,
            _ => return None,
        })
    }
}

impl ScreenModel for WorldOptionsModel<'_> {
    fn text(&self, id: &str) -> Option<String> {
        let form = &self.form;
        let discovery = form.discovery;
        let survival = form.survival;
        Some(match id {
            "fluids" => self.toggle("ui-new-world-fluids", "flow", form.fluids),
            "day_cycle" => self.toggle("ui-new-world-day-cycle", "cycle", form.day_cycle),
            "fire" => self
                .shared
                .tr_with("ui-new-world-fire", &[("fire", self.fire().to_owned())]),
            "structure" => self.toggle("ui-new-world-structure", "on", form.structural_integrity),
            "creature_spawning" => self.toggle(
                "ui-new-world-creature-spawning",
                "on",
                form.creature_spawning,
            ),
            "monsters" => (self.shared).tr_with(
                "ui-new-world-monsters",
                &[("monsters", self.monsters().to_owned())],
            ),
            "monster_doors" => {
                let doors = match form.monster_doors {
                    MonsterDoors::Hard => "hard",
                    MonsterDoors::Never => "never",
                    MonsterDoors::Always => "always",
                };
                (self.shared).tr_with("ui-new-world-monster-doors", &[("doors", doors.to_owned())])
            }
            "explosions" => self.toggle(
                "ui-new-world-explosions",
                "break",
                form.explosions_break_blocks,
            ),
            "creature_blocks" => self.toggle(
                "ui-new-world-creature-blocks",
                "allowed",
                form.creatures_change_blocks,
            ),
            "recipes" => self.toggle("ui-new-world-recipes", "discover", form.discover_recipes),
            "stats" => self.toggle("ui-new-world-stats", "discover", discovery.stats),
            "lore" => self.toggle("ui-new-world-lore", "discover", discovery.lore),
            "durability" => {
                let keep = form.durability == DurabilityMode::KeepBroken;
                self.toggle("ui-new-world-durability", "keep", keep)
            }
            "gear_mobility" => {
                self.toggle("ui-new-world-gear-mobility", "allowed", form.gear_mobility)
            }
            "companion_limit" => {
                let limit = form.companion_limit;
                let limit = limit.map_or_else(|| "default".to_owned(), |n| n.to_string());
                let normal = self.shared.content.companions.active.to_string();
                let args = [("limit", limit), ("normal", normal)];
                (self.shared).tr_with("ui-new-world-companion-limit", &args)
            }
            "companion_death" => {
                let rests = form.companion_death == CompanionDeath::Rest;
                self.toggle("ui-new-world-companions", "rests", rests)
            }
            "storage_magnets" => {
                self.toggle("ui-new-world-magnets", "allowed", form.storage_magnets)
            }
            "start_camp" => self.toggle("ui-new-world-start-camp", "on", form.start_camp),
            "advancements" => self.toggle("ui-new-world-advancements", "on", form.advancements),
            "hunger" => self.toggle("ui-new-world-hunger", "on", survival.hunger),
            "thirst" => self.toggle("ui-new-world-thirst", "on", survival.thirst),
            "stamina" => self.toggle("ui-new-world-stamina", "on", survival.stamina),
            "temperature" => self.toggle("ui-new-world-temperature", "on", survival.temperature),
            "fall_damage" => self.toggle("ui-new-world-fall-damage", "on", survival.fall_damage),
            "survival_rate" => self.shared.tr_with(
                "ui-new-world-survival-rate",
                &[("rate", survival.rate.to_string())],
            ),
            "item_lifetime" => self.item_lifetime(),
            _ => return None,
        })
    }

    fn activate(&mut self, id: &str, _: usize) {
        if let Some(flag) = self.flag(id) {
            *flag = !*flag;
            return;
        }
        let form = &mut *self.form;
        match id {
            "survival_rate" => {
                form.survival.rate = next(&SurvivalOptions::RATES, form.survival.rate);
            }
            "item_lifetime" => form.item_lifetime = next(&ITEM_LIFETIMES, form.item_lifetime),
            "companion_limit" => {
                form.companion_limit = next(&COMPANION_LIMITS, form.companion_limit);
            }
            "fire" => {
                let (spread, destroy) = next(&FIRE_STATES, (form.fire_spread, form.fire_destroy));
                (form.fire_spread, form.fire_destroy) = (spread, destroy);
            }
            "monsters" => {
                (form.monsters, form.wild_danger) =
                    next(&MONSTER_STATES, (form.monsters, form.wild_danger));
            }
            "monster_doors" => form.monster_doors = next(&MONSTER_DOORS, form.monster_doors),
            "durability" => {
                form.durability = match form.durability {
                    DurabilityMode::Break => DurabilityMode::KeepBroken,
                    DurabilityMode::KeepBroken => DurabilityMode::Break,
                };
            }
            "companion_death" => {
                form.companion_death = match form.companion_death {
                    CompanionDeath::Rest => CompanionDeath::Die,
                    CompanionDeath::Die => CompanionDeath::Rest,
                };
            }
            "done" => form.open_page(Page::Main, self.shared.effects),
            _ => {}
        }
    }

    fn back(&mut self) -> bool {
        self.form.open_page(Page::Main, self.shared.effects);
        true
    }
}

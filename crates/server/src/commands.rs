//! Console commands that touch the world. The server alone runs them; answers are
//! translation keys so the client shows them in the player's language.

mod effect;
mod goto;
mod stages;
mod summon;

use crate::game::Game;
use crate::gamerules;
use crate::save::WorldMeta;
use strata_core::content::Content;
use strata_core::id::Identifier;
use strata_core::inventory::{ItemRules, ItemStack};
use strata_core::sky::{DayCycle, Moment};
use strata_protocol::GameMode;
use strata_protocol::commands::{Feedback, TIME_PRESETS, find, words};
use strata_protocol::gamerules::find_rule;

/// `/give` hands out at most a full inventory of stacks of 64.
const MAX_GIVE: u16 = 64 * 36;
/// `/gamerule` lists the rules a few per console line.
const RULES_PER_LINE: usize = 3;
/// More liquid updates than this per tick would not hold 20 ticks per second.
const MAX_FLUID_BUDGET: u32 = 65_536;

pub struct Console<'a> {
    pub game: &'a mut Game,
    pub meta: &'a mut WorldMeta,
    pub content: &'a Content,
    pub cycle: DayCycle,
}

/// What a command did.
pub struct Ran {
    pub feedback: Feedback,
}

impl From<Feedback> for Ran {
    fn from(feedback: Feedback) -> Self {
        Self { feedback }
    }
}

impl Console<'_> {
    pub fn run(&mut self, line: &str) -> Ran {
        let words = words(line);
        let Some((&name, args)) = words.split_first() else {
            return Feedback::error("command-empty", &[]).into();
        };
        let usage = || match find(name) {
            Some(spec) => Feedback::error("command-usage", &[("usage", spec.usage_key())]),
            None => Feedback::error("command-unknown", &[("name", name.to_owned())]),
        };
        let cheat = find(name).is_some_and(|spec| spec.cheat);
        if cheat && !self.meta.commands_allowed() {
            return Feedback::error("command-not-allowed", &[]).into();
        }
        let ran: Ran = self.dispatch(name, args).unwrap_or_else(usage).into();
        if cheat && !ran.feedback.error && !is_query(name, args) {
            self.meta.commands_used = true;
        }
        ran
    }

    fn dispatch(&mut self, name: &str, args: &[&str]) -> Option<Feedback> {
        match name {
            "tp" => self.teleport(args),
            "give" => self.give(args),
            "gamemode" => self.gamemode(args),
            "gamerule" => self.gamerule(args),
            "time" => self.time(args),
            "seed" => Some(self.seed()),
            "fluids" => self.fluids(args),
            "daycycle" => self.day_cycle(args),
            "fire" => self.fire(args),
            "xp" => self.experience(args),
            "kit" => self.kit(args),
            "know" => self.know(args),
            "summon" => self.summon(args),
            "effect" => self.effect(args),
            "goto" => self.goto(args),
            _ => None,
        }
    }

    fn teleport(&mut self, args: &[&str]) -> Option<Feedback> {
        let [x, y, z] = args else {
            return None;
        };
        let feet = self.game.player_body()?.position;
        let target = [
            coordinate(x, feet.x)?,
            coordinate(y, feet.y)?,
            coordinate(z, feet.z)?,
        ];
        if !self.game.teleport(target) {
            return Some(Feedback::error("command-not-allowed", &[]));
        }
        let at = self.game.player_body()?.position;
        let args = [
            ("x", format!("{:.1}", at.x)),
            ("y", format!("{:.1}", at.y)),
            ("z", format!("{:.1}", at.z)),
        ];
        Some(Feedback::ok("command-tp-done", &args))
    }

    fn give(&mut self, args: &[&str]) -> Option<Feedback> {
        let [name, rest @ ..] = args else {
            return None;
        };
        let id = identifier(name)?;
        let Some(item) = self.content.items.key(&id) else {
            let unknown = Feedback::error("command-give-unknown", &[("item", id.to_string())]);
            return Some(unknown);
        };
        let count = match rest {
            [] => 1,
            [count] => count.parse::<u16>().ok().filter(|&c| c > 0)?.min(MAX_GIVE),
            _ => return None,
        };
        let max = self.game.rules.max_stack(item).max(1);
        let mut left = u32::from(count);
        while left > 0 {
            let part = left.min(u32::from(max)) as u16;
            left -= u32::from(part);
            let stack = ItemStack::new(item, part, &self.game.rules);
            if let Some(rest) = self.game.give(stack) {
                self.game.throw_all([rest]);
            }
        }
        let args = [("item", id.to_string()), ("count", count.to_string())];
        Some(Feedback::ok("command-give-done", &args))
    }

    /// The player's own mode; the world's default stays (new players start in it).
    fn gamemode(&mut self, args: &[&str]) -> Option<Feedback> {
        let [name] = args else {
            return None;
        };
        let mode = GameMode::from_name(name)?;
        if !self.game.set_mode(mode) {
            return Some(Feedback::error("command-world-locked", &[]));
        }
        let mode = ("mode", format!("ui-mode-{}", mode.name()));
        Some(Feedback::ok("command-gamemode-now", &[mode]))
    }

    /// No argument lists the rules and their values, a rule alone reads it, a rule and a
    /// value changes it (saved with the world, applied at once).
    fn gamerule(&mut self, args: &[&str]) -> Option<Feedback> {
        let Some((name, value)) = args.split_first() else {
            let all = gamerules::read_all(self.meta);
            let listed: Vec<String> = all.iter().map(|(n, v)| format!("{n} = {v}")).collect();
            let lines: Vec<String> = listed
                .chunks(RULES_PER_LINE)
                .map(|c| c.join(", "))
                .collect();
            return Some(Feedback::ok(
                "command-gamerule-list",
                &[("rules", lines.join("\n"))],
            ));
        };
        let Some(rule) = find_rule(name) else {
            let rule = ("rule", (*name).to_owned());
            return Some(Feedback::error("command-gamerule-unknown", &[rule]));
        };
        let shown = match value {
            [] => gamerules::read(self.meta, rule)?,
            [_] if rule.read_only => {
                let rule = ("rule", rule.name.to_owned());
                return Some(Feedback::error("command-gamerule-read-only", &[rule]));
            }
            [value] => match gamerules::write(self.meta, rule, value) {
                Some(shown) => {
                    gamerules::apply(self.game, self.meta);
                    let args = [("rule", rule.name.to_owned()), ("value", shown)];
                    return Some(Feedback::ok("command-gamerule-set", &args));
                }
                None => {
                    let args = [
                        ("rule", rule.name.to_owned()),
                        ("values", rule.kind.expected()),
                    ];
                    return Some(Feedback::error("command-gamerule-value", &args));
                }
            },
            _ => return None,
        };
        let args = [("rule", rule.name.to_owned()), ("value", shown)];
        Some(Feedback::ok("command-gamerule-is", &args))
    }

    /// `set` moves forward to the next moment asked for: time never goes back, so the
    /// moon keeps changing once a night.
    fn time(&mut self, args: &[&str]) -> Option<Feedback> {
        let cycle = self.cycle;
        let time = &mut self.meta.day_time;
        match args {
            [] | ["query"] => {}
            ["set", value] => {
                let target = match preset_time(value) {
                    Some(moment) => cycle.moment(moment),
                    None => value.parse::<u64>().ok()? % cycle.length(),
                };
                *time = next_time_of_day(&cycle, *time, target);
            }
            ["add", value] => *time = time.saturating_add(value.parse().ok()?),
            _ => return None,
        }
        let args = [
            ("ticks", cycle.time_of_day(*time).to_string()),
            ("length", cycle.length().to_string()),
            ("day", (cycle.day(*time) + 1).to_string()),
        ];
        Some(Feedback::ok("command-time-now", &args))
    }

    /// `on`, `off` or `query`: whether the time of day goes on; saved with the world.
    fn day_cycle(&mut self, args: &[&str]) -> Option<Feedback> {
        match args {
            [] | ["query"] => {}
            ["on"] => self.meta.day_cycle = true,
            ["off"] => self.meta.day_cycle = false,
            _ => return None,
        }
        let cycle = if self.meta.day_cycle { "on" } else { "off" };
        Some(Feedback::ok(
            "command-daycycle-now",
            &[("cycle", cycle.to_owned())],
        ))
    }

    /// `on`, `off`, a budget of liquid updates per tick, or `query`; saved with the world.
    fn fluids(&mut self, args: &[&str]) -> Option<Feedback> {
        let fluids = &mut self.meta.fluids;
        match args {
            [] | ["query"] => {}
            ["on"] => fluids.flow = true,
            ["off"] => fluids.flow = false,
            [budget] => {
                let budget = budget.parse::<u32>().ok()?;
                if !(1..=MAX_FLUID_BUDGET).contains(&budget) {
                    let max = MAX_FLUID_BUDGET.to_string();
                    return Some(Feedback::error("command-fluids-budget", &[("max", max)]));
                }
                fluids.updates_per_tick = budget;
            }
            _ => return None,
        }
        self.game.set_fluid_settings(*fluids);
        let flow = if fluids.flow { "on" } else { "off" };
        let args = [
            ("flow", flow.to_owned()),
            ("budget", fluids.updates_per_tick.to_string()),
        ];
        Some(Feedback::ok("command-fluids-now", &args))
    }

    /// `spread on|off`, `destroy on|off` or `query`; saved with the world.
    fn fire(&mut self, args: &[&str]) -> Option<Feedback> {
        let fire = &mut self.meta.fire;
        match args {
            [] | ["query"] => {}
            ["spread", value] => fire.spread = on_off(value)?,
            ["destroy", value] => fire.destroy = on_off(value)?,
            _ => return None,
        }
        self.game.set_fire_settings(*fire);
        let word = |on: bool| if on { "on" } else { "off" }.to_owned();
        let args = [
            ("spread", word(fire.spread)),
            ("destroy", word(fire.destroy)),
        ];
        Some(Feedback::ok("command-fire-now", &args))
    }

    /// `add <n> [levels|points]` (n may be negative), `set <n> [levels|points]` or
    /// `query`; points unless `levels` is said.
    fn experience(&mut self, args: &[&str]) -> Option<Feedback> {
        let rules = std::sync::Arc::clone(&self.game.rules.experience);
        let player = self.game.player;
        let mut xp = self.game.experience(player);
        match args {
            [] | ["query"] => {}
            [op @ ("add" | "set"), amount, unit @ ..] => {
                let amount = amount.parse::<i64>().ok()?;
                let levels = match unit {
                    [] | ["points"] => false,
                    ["levels"] => true,
                    _ => return None,
                };
                let points = |n: i64| n.clamp(0, i64::from(u32::MAX)) as u32;
                match (*op == "add", levels) {
                    (true, true) => xp.add_levels(amount, &rules),
                    (true, false) if amount < 0 => xp.remove_points(points(-amount)),
                    (true, false) => xp.add_points(points(amount), &rules),
                    (false, true) => xp.set_level(points(amount), 0.0, &rules),
                    (false, false) => xp.points = points(amount),
                }
                self.game.set_experience(player, xp);
            }
            _ => return None,
        }
        let xp = self.game.experience(player);
        let args = [
            ("level", xp.level(&rules).to_string()),
            ("points", xp.points.to_string()),
        ];
        Some(Feedback::ok("command-xp-now", &args))
    }

    fn seed(&self) -> Feedback {
        let shown = if self.meta.seed_text.is_empty() {
            (self.meta.seed as i64).to_string()
        } else {
            self.meta.seed_text.clone()
        };
        Feedback::ok("command-seed-is", &[("seed", shown)])
    }
}

/// Reading the world's state (a rule, the time, the experience) is no cheat: it does
/// not mark the world.
fn is_query(name: &str, args: &[&str]) -> bool {
    match name {
        "gamerule" => args.len() < 2,
        "time" | "fluids" | "daycycle" | "fire" | "xp" => matches!(args, [] | ["query"]),
        _ => false,
    }
}

fn on_off(text: &str) -> Option<bool> {
    match text {
        "on" => Some(true),
        "off" => Some(false),
        _ => None,
    }
}

/// `12`, `-3.5`, `~` (where the player is) or `~4` (four blocks from there).
fn coordinate(text: &str, current: f64) -> Option<f64> {
    let value = match text.strip_prefix('~') {
        Some("") => current,
        Some(offset) => current + offset.parse::<f64>().ok()?,
        None => text.parse::<f64>().ok()?,
    };
    value.is_finite().then_some(value)
}

/// `stone` is short for `strata:stone`.
fn identifier(text: &str) -> Option<Identifier> {
    if text.contains(':') {
        text.parse().ok()
    } else {
        Identifier::new("strata", text).ok()
    }
}

fn preset_time(name: &str) -> Option<Moment> {
    let index = TIME_PRESETS.iter().position(|preset| *preset == name)?;
    [Moment::Day, Moment::Noon, Moment::Night, Moment::Midnight]
        .get(index)
        .copied()
}

/// The first time from `now` on whose time of day is `target`.
fn next_time_of_day(cycle: &DayCycle, now: u64, target: u64) -> u64 {
    let start = now - cycle.time_of_day(now);
    let today = start.saturating_add(target);
    if today >= now {
        today
    } else {
        today.saturating_add(cycle.length())
    }
}

#[cfg(test)]
#[path = "commands_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "gamerule_tests.rs"]
mod gamerule_tests;

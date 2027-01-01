//! Console commands: what exists and what each argument expects, shared by the server
//! (which runs world commands) and the client (help and autocompletion).

use serde::{Deserialize, Serialize};

/// What an argument expects, for autocompletion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arg {
    /// A block coordinate; `~` is the player's own, `~5` five blocks from it.
    Coordinate,
    Number,
    /// An item identifier (`strata:stone`).
    Item,
    /// A creature (`strata:cow`).
    Species,
    /// A status effect or a curse (`strata:poison`).
    Effect,
    /// The equipment of a stage of the game, from the packs.
    Loadout,
    /// A cinematic identifier from the packs.
    Cinematic,
    /// A command name (for `/help`).
    Command,
    /// A world option of `/gamerule`.
    GameRule,
    /// A value of the world option typed before it.
    RuleValue,
    Choice(&'static [&'static str]),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Runs {
    /// Changes or reads the world: sent to the server.
    Server,
    /// Only concerns this screen (help, cinematics).
    Client,
}

#[derive(Debug, Clone, Copy)]
pub struct CommandSpec {
    pub name: &'static str,
    pub args: &'static [Arg],
    pub runs: Runs,
    /// Changes the world in a way that would be cheating: only where commands are allowed.
    pub cheat: bool,
}

impl CommandSpec {
    /// `command-tp-usage`: the syntax line, translated.
    pub fn usage_key(&self) -> String {
        format!("command-{}-usage", self.name)
    }

    pub fn help_key(&self) -> String {
        format!("command-{}-help", self.name)
    }
}

pub const TIME_PRESETS: [&str; 4] = ["day", "noon", "night", "midnight"];

pub const COMMANDS: [CommandSpec; 17] = [
    CommandSpec {
        name: "help",
        args: &[Arg::Command],
        runs: Runs::Client,
        cheat: false,
    },
    CommandSpec {
        name: "tp",
        args: &[Arg::Coordinate, Arg::Coordinate, Arg::Coordinate],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "give",
        args: &[Arg::Item, Arg::Number],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "gamemode",
        args: &[Arg::Choice(&[
            "survival",
            "creative",
            "adventure",
            "spectator",
        ])],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "gamerule",
        args: &[Arg::GameRule, Arg::RuleValue],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "time",
        args: &[Arg::Choice(&["set", "add", "query"]), Arg::Number],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "seed",
        args: &[],
        runs: Runs::Server,
        cheat: false,
    },
    CommandSpec {
        name: "fluids",
        args: &[Arg::Choice(&["on", "off", "query"])],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "fire",
        args: &[
            Arg::Choice(&["spread", "destroy", "query"]),
            Arg::Choice(&["on", "off"]),
        ],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "daycycle",
        args: &[Arg::Choice(&["on", "off", "query"])],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "xp",
        args: &[
            Arg::Choice(&["add", "set", "query"]),
            Arg::Number,
            Arg::Choice(&["levels", "points"]),
        ],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "kit",
        args: &[Arg::Loadout],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "know",
        args: &[Arg::Choice(&["all"])],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "summon",
        args: &[
            Arg::Species,
            Arg::Coordinate,
            Arg::Coordinate,
            Arg::Coordinate,
        ],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "effect",
        args: &[
            Arg::Choice(&["give", "clear"]),
            Arg::Choice(&["me", "near"]),
            Arg::Effect,
            Arg::Number,
            Arg::Number,
        ],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "goto",
        args: &[
            Arg::Choice(&["me", "away", "stop", "~"]),
            Arg::Coordinate,
            Arg::Coordinate,
        ],
        runs: Runs::Server,
        cheat: true,
    },
    CommandSpec {
        name: "cinematic",
        args: &[Arg::Cinematic],
        runs: Runs::Client,
        cheat: false,
    },
];

pub fn find(name: &str) -> Option<&'static CommandSpec> {
    COMMANDS.iter().find(|spec| spec.name == name)
}

/// A console line split into words, without the leading `/`.
pub fn words(line: &str) -> Vec<&str> {
    line.trim()
        .trim_start_matches('/')
        .split_whitespace()
        .collect()
}

/// A message for the console: a translation key and its arguments, so each player reads
/// it in their own language.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Feedback {
    pub key: String,
    pub args: Vec<(String, String)>,
    pub error: bool,
}

impl Feedback {
    pub fn ok(key: &str, args: &[(&str, String)]) -> Self {
        Self::new(key, args, false)
    }

    pub fn error(key: &str, args: &[(&str, String)]) -> Self {
        Self::new(key, args, true)
    }

    fn new(key: &str, args: &[(&str, String)], error: bool) -> Self {
        Self {
            key: key.to_owned(),
            args: args
                .iter()
                .map(|(name, value)| ((*name).to_owned(), value.clone()))
                .collect(),
            error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_split_into_words() {
        assert_eq!(words(" /tp ~ 80  ~5 "), ["tp", "~", "80", "~5"]);
        assert_eq!(find("time").map(|c| c.runs), Some(Runs::Server));
        assert!(find("nope").is_none());
    }
}

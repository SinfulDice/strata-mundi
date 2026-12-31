//! The world options `/gamerule` reads and changes: their names and the values they
//! take, shared by the server (which checks and applies them) and the client
//! (completion). Adding a rule is one line here and one in the server's table.

/// What values a rule takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleKind {
    /// `true` or `false` (`on` and `off` too).
    Flag,
    Choice(&'static [&'static str]),
    /// A whole number between `min` and `max`, or `word` when there is one (« as the
    /// packs say »).
    Number {
        min: u32,
        max: u32,
        word: Option<&'static str>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RuleSpec {
    pub name: &'static str,
    pub kind: RuleKind,
    /// Shown by `/gamerule` but never changed by it (hardcore: one life is a promise
    /// made at creation).
    pub read_only: bool,
}

const fn flag(name: &'static str) -> RuleSpec {
    RuleSpec {
        name,
        kind: RuleKind::Flag,
        read_only: false,
    }
}

const fn read_only_flag(name: &'static str) -> RuleSpec {
    RuleSpec {
        read_only: true,
        ..flag(name)
    }
}

const fn choice(name: &'static str, values: &'static [&'static str]) -> RuleSpec {
    RuleSpec {
        name,
        kind: RuleKind::Choice(values),
        read_only: false,
    }
}

pub const FLAG_VALUES: [&str; 2] = ["true", "false"];

/// Options saved with the world but without effect yet (`away_death`, the
/// discovery of spells and creatures) are left out until their content exists.
pub const GAME_RULES: [RuleSpec; 30] = [
    flag("hunger"),
    flag("thirst"),
    flag("stamina"),
    flag("temperature"),
    flag("fall_damage"),
    RuleSpec {
        name: "needs_rate",
        kind: RuleKind::Number {
            min: 10,
            max: 1000,
            word: None,
        },
        read_only: false,
    },
    choice("on_death", &["drop", "tomb", "keep"]),
    read_only_flag("hardcore"),
    flag("storage_magnets"),
    RuleSpec {
        name: "item_lifetime",
        kind: RuleKind::Number {
            min: 0,
            max: 86_400,
            word: Some("default"),
        },
        read_only: false,
    },
    flag("discover_recipes"),
    flag("discover_stats"),
    flag("discover_lore"),
    flag("gear_mobility"),
    choice("durability", &["break", "keep"]),
    flag("day_cycle"),
    flag("fluids"),
    flag("fire_spread"),
    flag("fire_destroy"),
    flag("structural_integrity"),
    RuleSpec {
        name: "structural_radius",
        kind: RuleKind::Number {
            min: 4,
            max: 64,
            word: None,
        },
        read_only: false,
    },
    flag("creature_spawning"),
    flag("monsters"),
    RuleSpec {
        name: "wild_danger",
        kind: RuleKind::Number {
            min: 0,
            max: crate::MAX_WILD_DANGER as u32,
            word: None,
        },
        read_only: false,
    },
    flag("creatures_change_blocks"),
    choice("monsters_break_doors", &["hard", "never", "always"]),
    flag("explosions_break_blocks"),
    RuleSpec {
        name: "companion_limit",
        kind: RuleKind::Number {
            min: 0,
            max: strata_core::companion::MAX_ACTIVE,
            word: Some("default"),
        },
        read_only: false,
    },
    choice("companion_death", &["rest", "die"]),
    flag("advancements"),
];

pub fn find_rule(name: &str) -> Option<&'static RuleSpec> {
    GAME_RULES.iter().find(|rule| rule.name == name)
}

impl RuleKind {
    /// The values offered for completion (numbers are typed).
    pub fn suggestions(self) -> Vec<&'static str> {
        match self {
            Self::Flag => FLAG_VALUES.to_vec(),
            Self::Choice(values) => values.to_vec(),
            Self::Number { word, .. } => word.into_iter().collect(),
        }
    }

    /// `text` as this kind writes it (`on` becomes `true`), or `None` when refused.
    pub fn normalize(self, text: &str) -> Option<String> {
        match self {
            Self::Flag => match text {
                "true" | "on" => Some("true".to_owned()),
                "false" | "off" => Some("false".to_owned()),
                _ => None,
            },
            Self::Choice(values) => values.contains(&text).then(|| text.to_owned()),
            Self::Number { min, max, word } => {
                if word == Some(text) {
                    return Some(text.to_owned());
                }
                let value = text.parse::<u32>().ok()?;
                (min..=max).contains(&value).then(|| value.to_string())
            }
        }
    }

    /// What `/gamerule` says is accepted when a value is refused.
    pub fn expected(self) -> String {
        match self {
            Self::Number { min, max, word } => {
                let range = format!("{min}..{max}");
                word.map_or_else(|| range.clone(), |word| format!("{range}, {word}"))
            }
            other => other.suggestions().join(", "),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_checked_and_normalized() {
        let flag = RuleKind::Flag;
        assert_eq!(flag.normalize("on").as_deref(), Some("true"));
        assert_eq!(flag.normalize("maybe"), None);
        let lifetime = find_rule("item_lifetime").map(|r| r.kind);
        assert_eq!(
            lifetime.and_then(|k| k.normalize("default")).as_deref(),
            Some("default")
        );
        assert_eq!(lifetime.and_then(|k| k.normalize("90000")), None);
        let names: std::collections::BTreeSet<_> = GAME_RULES.iter().map(|r| r.name).collect();
        assert_eq!(names.len(), GAME_RULES.len());
    }
}

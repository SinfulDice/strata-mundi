//! Tab completion and the hint line of the console: command names, then what each
//! argument expects (items, cinematics, choices, world rules and their values).

use strata_core::content::Content;
use strata_protocol::commands::{Arg, COMMANDS, TIME_PRESETS, find, words};
use strata_protocol::gamerules::{GAME_RULES, find_rule};

/// The completions of the word being typed, or the usage of the command.
pub(super) fn hint(line: &str, content: &Content, language: &str) -> String {
    let options = completions(line, content);
    if options.len() > 1 {
        return options.join("  ");
    }
    words(line)
        .first()
        .and_then(|name| find(name))
        .map_or_else(String::new, |spec| {
            content.translations.text(language, &spec.usage_key())
        })
}

/// Every value the word being typed could become.
fn completions(line: &str, content: &Content) -> Vec<String> {
    let ends_with_space = line.ends_with(' ');
    let words = words(line);
    let index = if ends_with_space || words.is_empty() {
        words.len()
    } else {
        words.len() - 1
    };
    let typed = if index < words.len() {
        words[index]
    } else {
        ""
    };
    let candidates: Vec<String> = if index == 0 {
        COMMANDS.iter().map(|c| c.name.to_owned()).collect()
    } else {
        let arg = find(words[0]).and_then(|spec| spec.args.get(index - 1));
        match arg {
            Some(arg) => candidates_for(*arg, words.get(1).copied(), content),
            None => Vec::new(),
        }
    };
    candidates
        .into_iter()
        .filter(|c| c.starts_with(typed) || short_name(c).starts_with(typed))
        .collect()
}

fn candidates_for(arg: Arg, first: Option<&str>, content: &Content) -> Vec<String> {
    match arg {
        Arg::Item => content
            .items
            .iter()
            .map(|(_, id, _)| id.to_string())
            .collect(),
        Arg::Species => (content.entities.iter())
            .filter(|(_, _, kind)| kind.mob.is_some())
            .map(|(_, id, _)| id.to_string())
            .collect(),
        Arg::Effect => (content.survival.effects.keys())
            .map(ToString::to_string)
            .collect(),
        Arg::Loadout => content.loadouts.keys().map(ToString::to_string).collect(),
        Arg::Cinematic => content.cinematics.keys().map(ToString::to_string).collect(),
        Arg::Command => COMMANDS.iter().map(|c| c.name.to_owned()).collect(),
        Arg::GameRule => GAME_RULES.iter().map(|r| r.name.to_owned()).collect(),
        Arg::RuleValue => first
            .and_then(find_rule)
            .map(|rule| rule.kind.suggestions())
            .unwrap_or_default()
            .into_iter()
            .map(str::to_owned)
            .collect(),
        Arg::Choice(choices) => choices.iter().map(|c| (*c).to_owned()).collect(),
        Arg::Number if first == Some("set") => {
            TIME_PRESETS.iter().map(|t| (*t).to_owned()).collect()
        }
        Arg::Coordinate => vec!["~".to_owned()],
        Arg::Number => Vec::new(),
    }
}

/// `strata:stone` may be typed as `stone`.
fn short_name(id: &str) -> &str {
    id.split_once(':').map_or(id, |(_, name)| name)
}

/// The line with its last word completed as far as all candidates agree.
pub(super) fn complete(line: &str, content: &Content) -> String {
    let options = completions(line, content);
    let Some(first) = options.first() else {
        return line.to_owned();
    };
    let common = options.iter().fold(first.clone(), |prefix, option| {
        prefix
            .chars()
            .zip(option.chars())
            .take_while(|(a, b)| a == b)
            .map(|(a, _)| a)
            .collect()
    });
    let start = line.rfind([' ', '/']).map_or(0, |i| i + 1);
    let typed = &line[start..];
    if common.len() < typed.len() && options.len() > 1 {
        return line.to_owned();
    }
    let suffix = if options.len() == 1 { " " } else { "" };
    format!("{}{common}{suffix}", &line[..start])
}

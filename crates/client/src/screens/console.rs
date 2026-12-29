//! Command console (T or `/`): a line to type in, the answers above it, the history on
//! up/down and completion on Tab. World commands go to the server; `/help` and
//! `/cinematic` are answered here.

use super::Screens;
mod completion;

use super::keyboard::Keyboard;
use super::menu::{Effect, Menu, Shared, UiAction};
use crate::gameplay::Gameplay;
use crate::input::{Action, InputDevice, InputState};
use crate::ui::rich;
use crate::ui::{LogLine, ScreenModel, Tone};
use completion::{complete, hint};
use std::collections::VecDeque;
use strata_core::content::Content;
use strata_protocol::commands::{COMMANDS, Feedback, Runs, find, words};

const MAX_LINES: usize = 100;
const MAX_HISTORY: usize = 50;

/// What the console keeps between openings.
#[derive(Default)]
pub struct ConsoleLog {
    lines: VecDeque<LogLine>,
    history: Vec<String>,
}

/// A server answer in `language`, its arguments translated.
pub(super) fn feedback_text(feedback: &Feedback, content: &Content, language: &str) -> String {
    let args: Vec<(&str, String)> = feedback
        .args
        .iter()
        .map(|(name, value)| {
            (
                name.as_str(),
                translated_arg(name, value, content, language),
            )
        })
        .collect();
    content
        .translations
        .text_with(language, &feedback.key, &args)
}

impl ConsoleLog {
    fn push(&mut self, text: String, tone: Tone) {
        if self.lines.len() == MAX_LINES {
            self.lines.pop_front();
        }
        self.lines.push_back(LogLine { text, tone });
    }

    /// A server answer, in the player's language (one log line per line of text).
    pub fn feedback(
        &mut self,
        feedback: &Feedback,
        content: &Content,
        (language, key): (&str, &dyn Fn(&str) -> String),
    ) {
        let text = rich::plain(&feedback_text(feedback, content, language), key);
        let tone = if feedback.error {
            Tone::Error
        } else {
            Tone::Normal
        };
        for line in text.lines() {
            self.push(line.to_owned(), tone);
        }
    }

    fn remember(&mut self, line: &str) {
        if self.history.last().is_none_or(|last| last != line) {
            self.history.push(line.to_owned());
        }
        if self.history.len() > MAX_HISTORY {
            self.history.remove(0);
        }
    }
}

/// The `usage` and `mode` arguments are translation keys (`command-tp-usage`,
/// `ui-mode-creative`), shown translated.
fn translated_arg(name: &str, value: &str, content: &Content, language: &str) -> String {
    match name {
        "usage" | "mode" | "place" | "species" => content.translations.text(language, value),
        "names" => named(value, content, language),
        _ => value.to_owned(),
    }
}

/// Translation keys, one per line (items learnt), as the first name « and 3 more »: a
/// notice is one line of the smallest screen, and the journal lists them all.
fn named(keys: &str, content: &Content, language: &str) -> String {
    let texts = &content.translations;
    let mut keys = keys.lines();
    let Some(first) = keys.next().map(|key| texts.text(language, key)) else {
        return String::new();
    };
    let more = keys.count();
    if more == 0 {
        return first;
    }
    let args = [("names", first), ("count", more.to_string())];
    texts.text_with(language, "names-more", &args)
}

/// The line being typed.
#[derive(Debug)]
pub struct ConsoleState {
    pub line: String,
    /// Position in the history while browsing it with up/down.
    browsing: Option<usize>,
    /// With a gamepad, the on-screen keyboard opens (again) at the next frame.
    wants_keyboard: bool,
}

impl ConsoleState {
    pub fn new() -> Self {
        Self {
            line: "/".to_owned(),
            browsing: None,
            wants_keyboard: true,
        }
    }
}

pub struct ConsoleModel<'a> {
    pub state: &'a mut ConsoleState,
    pub log: &'a ConsoleLog,
    pub shared: Shared<'a>,
}

impl ScreenModel for ConsoleModel<'_> {
    fn text(&self, id: &str) -> Option<String> {
        match id {
            "line" => Some(self.state.line.clone()),
            "hint" => {
                let language = &self.shared.settings.interface.language;
                Some(hint(&self.state.line, self.shared.content, language))
            }
            _ => None,
        }
    }

    fn log_lines(&self, _: &str) -> Vec<LogLine> {
        self.log.lines.iter().cloned().collect()
    }

    /// From the on-screen keyboard (`\u{8}` erases).
    fn type_text(&mut self, _: &str, text: &str) {
        for ch in text.chars() {
            if ch == '\u{8}' {
                self.state.line.pop();
            } else {
                self.state.line.push(ch);
            }
        }
    }
}

impl Screens {
    /// Typing, history, completion, sending; Escape closes.
    pub(super) fn handle_console(
        &mut self,
        input: &InputState,
        game: Option<&mut Gameplay>,
        content: &Content,
    ) {
        let Some(Menu::Console(state)) = self.stack.last_mut() else {
            return;
        };
        let pad = self.device == InputDevice::Gamepad;
        if pad
            && (std::mem::take(&mut state.wants_keyboard)
                || input.just_pressed(Action::MenuSecondary))
        {
            self.keyboard = Some(Keyboard::new("line".to_owned()));
            self.focus = None;
            return;
        }
        if input.just_pressed(Action::MenuBack) {
            self.effects.push(Effect::Pop);
            return;
        }
        if input.just_pressed(Action::Erase) {
            state.line.pop();
        }
        state.line.push_str(input.typed());
        if input.just_pressed(Action::Complete) {
            state.line = complete(&state.line, content);
        }
        let step = i32::from(input.just_pressed(Action::MenuDown))
            - i32::from(input.just_pressed(Action::MenuUp));
        if step != 0 {
            browse(state, &self.console.history, step);
        }
        if input.just_pressed(Action::MenuConfirm) {
            let line = std::mem::replace(&mut state.line, "/".to_owned());
            state.browsing = None;
            state.wants_keyboard = true;
            self.submit(&line, game.is_some(), content);
        }
    }

    fn submit(&mut self, line: &str, in_world: bool, content: &Content) {
        let words = words(line);
        let Some(&name) = words.first() else {
            return;
        };
        self.console.remember(line.trim());
        self.console.push(line.trim().to_owned(), Tone::Dim);
        let language = self.settings.interface.language.clone();
        let tr = |key: &str| content.translations.text(&language, key);
        match find(name) {
            None => {
                let args = [("name", name.to_owned())];
                let text = content
                    .translations
                    .text_with(&language, "command-unknown", &args);
                self.console.push(text, Tone::Error);
            }
            Some(_) if !in_world => self.console.push(tr("command-needs-world"), Tone::Error),
            Some(spec) if spec.runs == Runs::Server => {
                let command = line.trim().trim_start_matches('/').to_owned();
                self.effects
                    .push(Effect::Action(UiAction::Command(command)));
            }
            Some(_) if name == "help" => self.help(words.get(1).copied(), content, &language),
            Some(_) => match words.get(1).and_then(|id| id.parse().ok()) {
                Some(id) if content.cinematics.contains_key(&id) => {
                    self.effects
                        .push(Effect::Action(UiAction::PlayCinematic(id)));
                    self.effects.push(Effect::CloseAll);
                }
                _ => self
                    .console
                    .push(tr("command-cinematic-unknown"), Tone::Error),
            },
        }
    }

    fn help(&mut self, about: Option<&str>, content: &Content, language: &str) {
        let shown: Vec<_> = COMMANDS
            .iter()
            .filter(|spec| about.is_none_or(|name| spec.name == name))
            .collect();
        for spec in shown {
            let usage = content.translations.text(language, &spec.usage_key());
            let help = content.translations.text(language, &spec.help_key());
            self.console.push(usage, Tone::Normal);
            self.console.push(format!("  {help}"), Tone::Dim);
        }
    }
}

fn browse(state: &mut ConsoleState, history: &[String], step: i32) {
    if history.is_empty() {
        return;
    }
    let last = history.len() - 1;
    let next = match (state.browsing, step < 0) {
        (None, true) => Some(last),
        (None, false) => None,
        (Some(i), true) => Some(i.saturating_sub(1)),
        (Some(i), false) if i < last => Some(i + 1),
        (Some(_), false) => None,
    };
    state.browsing = next;
    state.line = next.map_or_else(|| "/".to_owned(), |i| history[i].clone());
}

/// Keys the console may show, for the missing-translation test.
#[cfg(test)]
pub fn translation_keys() -> Vec<String> {
    let fixed = [
        "command-empty",
        "command-usage",
        "command-unknown",
        "command-needs-world",
        "command-not-allowed",
        "command-cinematic-unknown",
        "command-tp-done",
        "command-give-done",
        "command-give-unknown",
        "command-kit-done",
        "command-kit-unknown",
        "command-know-all",
        "command-gamemode-now",
        "command-world-locked",
        "command-gamerule-list",
        "command-gamerule-unknown",
        "command-gamerule-is",
        "command-gamerule-set",
        "command-gamerule-value",
        "command-gamerule-read-only",
        "command-time-now",
        "command-seed-is",
    ];
    COMMANDS
        .iter()
        .flat_map(|spec| [spec.usage_key(), spec.help_key()])
        .chain(fixed.map(str::to_owned))
        .collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use strata_core::pack::PackSet;

    fn content() -> Content {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = PackSet::discover(&dir, &mut Vec::new());
        Content::load(&packs, &PackSet::default()).0
    }

    #[test]
    fn tab_completes_commands_and_arguments() {
        let content = content();
        assert_eq!(complete("/ti", &content), "/time ");
        assert_eq!(complete("/time s", &content), "/time set ");
        assert_eq!(complete("/time set no", &content), "/time set noon ");
        assert_eq!(complete("/give lanter", &content), "/give strata:lantern ");
        assert_eq!(complete("/zzz", &content), "/zzz");
        let hint = hint("/g", &content, "fr");
        assert!(hint.contains("give") && hint.contains("gamemode"));
    }

    #[test]
    fn a_whole_armour_understood_at_once_is_told_on_one_line() {
        let content = content();
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let packs = PackSet::discover(&assets.join("packs"), &mut Vec::new());
        let ui = crate::ui::UiAssets::load(&assets.join("ui"), &packs, &mut Vec::new()).unwrap();
        let font = ui.font.font(1);
        for language in ["fr", "en", "lol"] {
            let pieces = ["helmet", "chestplate", "leggings", "boots"];
            let keys = pieces.map(|p| format!("item-strata-diamond_plate_{p}"));
            let studied = Feedback::ok("knowledge-studied", &[("names", keys.join("\n"))]);
            let line = feedback_text(&studied, &content, language);
            assert!(line.contains('3'), "three more: {line}");
            assert!(font.width(&line) <= 390, "{} {line}", font.width(&line));
            let one = named(&keys[0], &content, language);
            assert!(!one.contains('('), "{one}");
        }
    }

    #[test]
    fn history_is_browsed_with_up_and_down() {
        let history = vec!["/seed".to_owned(), "/tp 0 80 0".to_owned()];
        let mut state = ConsoleState::new();
        browse(&mut state, &history, -1);
        assert_eq!(state.line, "/tp 0 80 0");
        browse(&mut state, &history, -1);
        assert_eq!(state.line, "/seed");
        browse(&mut state, &history, 1);
        browse(&mut state, &history, 1);
        assert_eq!(state.line, "/");
    }
}

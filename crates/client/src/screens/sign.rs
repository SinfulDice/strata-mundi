//! A sign being written: its four lines, sent to the server by the button and by going
//! back. Dying drops them: the server takes nothing from the dead. The server cuts and cleans them; here they only fit already.

use super::menu::{Effect, Menu, Shared};
use super::{Screens, UiAction};
use crate::gameplay::Gameplay;
use crate::input::{Action, InputDevice, InputState};
use crate::ui::{Hit, HitKind, Rect, ScreenModel};
use strata_core::coords::BlockPos;
use strata_core::sign_text::{SIGN_LINE_LENGTH, SignText, is_writable};

const LINE: &str = "line_";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignState {
    pub pos: BlockPos,
    pub text: SignText,
    /// What the sign said when it was opened.
    before: SignText,
}

impl SignState {
    pub fn new(pos: BlockPos, text: SignText) -> Self {
        Self {
            pos,
            before: text.clone(),
            text,
        }
    }

    /// Characters typed on a line (`\u{8}` erases one).
    fn type_line(&mut self, id: &str, typed: &str) {
        let Some(line) = line_of(id).and_then(|line| self.text.0.get_mut(line)) else {
            return;
        };
        for ch in typed.chars() {
            if ch == '\u{8}' {
                line.pop();
            } else if is_writable(ch) && line.chars().count() < SIGN_LINE_LENGTH {
                line.push(ch);
            }
        }
    }

    fn written(&self) -> Option<UiAction> {
        (self.text != self.before).then(|| UiAction::WriteSign {
            pos: self.pos,
            text: self.text.clone(),
        })
    }
}

fn line_of(id: &str) -> Option<usize> {
    id.strip_prefix(LINE)?.parse().ok()
}

pub struct SignModel<'a> {
    pub state: &'a mut SignState,
    pub shared: Shared<'a>,
}

impl SignModel<'_> {
    fn send(&mut self) {
        let written = self.state.written();
        self.state.before = self.state.text.clone();
        self.shared.effects.extend(written.map(Effect::Action));
    }
}

impl ScreenModel for SignModel<'_> {
    fn text(&self, id: &str) -> Option<String> {
        self.state.text.0.get(line_of(id)?).cloned()
    }

    fn type_text(&mut self, id: &str, text: &str) {
        self.state.type_line(id, text);
    }

    fn activate(&mut self, id: &str, _: usize) {
        if id == "done" {
            self.send();
            self.shared.effects.push(Effect::Pop);
        }
    }

    fn back(&mut self) -> bool {
        self.send();
        false
    }
}

impl Screens {
    /// The server opened a sign: its screen shows, ready to type on its first line.
    pub(super) fn follow_sign(&mut self, game: &mut Gameplay) {
        let Some((pos, text)) = game.open_sign.take() else {
            return;
        };
        self.stack.push(Menu::Sign(SignState::new(pos, text)));
        self.reset_focus();
        if self.device != InputDevice::Gamepad {
            self.edit_sign_line(0);
        }
    }

    fn edit_sign_line(&mut self, line: usize) {
        let id = format!("{LINE}{line}");
        let seen = self.hits.iter().find(|hit| hit.id == id).cloned();
        self.focus = Some(seen.unwrap_or_else(|| Hit {
            id: id.clone(),
            index: 0,
            rect: Rect::default(),
            kind: HitKind::TextField,
        }));
        self.editing = Some(id);
    }

    /// On a sign, Enter and the arrows go from line to line without leaving the keyboard.
    pub(super) fn change_sign_line(&mut self, input: &InputState, field: &str) -> bool {
        let (Some(Menu::Sign(state)), Some(line)) = (self.stack.last(), line_of(field)) else {
            return false;
        };
        let next = if input.just_pressed(Action::MenuUp) {
            line.checked_sub(1)
        } else if input.just_pressed(Action::MenuConfirm) || input.just_pressed(Action::MenuDown) {
            Some(line + 1)
        } else {
            None
        };
        let Some(next) = next.filter(|&next| next < state.text.0.len()) else {
            return false;
        };
        self.edit_sign_line(next);
        true
    }
}

#[cfg(test)]
#[path = "sign_tests.rs"]
#[allow(clippy::unwrap_used)]
mod tests;

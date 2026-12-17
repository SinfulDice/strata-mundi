//! Advancements just made, shown one after the other in a corner of the HUD.

use std::collections::VecDeque;
use strata_core::id::Identifier;

/// Seconds a toast stays.
const TOAST_SECONDS: f32 = 4.0;
/// More waiting than this: the oldest are dropped (a whole branch made at once).
const MAX_WAITING: usize = 8;

#[derive(Debug, Default)]
pub struct Toasts {
    shown: Option<(Identifier, f32)>,
    waiting: VecDeque<Identifier>,
}

impl Toasts {
    pub fn push(&mut self, advancement: Identifier) {
        if self.waiting.len() >= MAX_WAITING {
            self.waiting.pop_front();
        }
        self.waiting.push_back(advancement);
        if self.shown.is_none() {
            self.next();
        }
    }

    pub fn current(&self) -> Option<&Identifier> {
        self.shown.as_ref().map(|(id, _)| id)
    }

    pub fn advance(&mut self, dt: f32) {
        if let Some((_, left)) = &mut self.shown {
            *left -= dt;
        }
        if self.shown.as_ref().is_some_and(|(_, left)| *left <= 0.0) {
            self.next();
        }
    }

    fn next(&mut self) {
        self.shown = self.waiting.pop_front().map(|id| (id, TOAST_SECONDS));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(name: &str) -> Identifier {
        Identifier::new("strata", name).unwrap_or_else(|_| unreachable!())
    }

    #[test]
    fn toasts_follow_one_another() {
        let mut toasts = Toasts::default();
        assert_eq!(toasts.current(), None);
        toasts.push(id("a"));
        toasts.push(id("b"));
        assert_eq!(toasts.current(), Some(&id("a")));
        toasts.advance(TOAST_SECONDS - 0.5);
        assert_eq!(toasts.current(), Some(&id("a")));
        toasts.advance(1.0);
        assert_eq!(toasts.current(), Some(&id("b")));
        toasts.advance(TOAST_SECONDS);
        assert_eq!(toasts.current(), None);
    }
}

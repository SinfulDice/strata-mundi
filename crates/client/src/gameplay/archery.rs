//! Drawing a bow: the use button held pulls the string, let go it shoots; the attack
//! button, another slot or a screen lower it. The server decides; the tension shown and
//! the slower step are counted here meanwhile.

use super::Gameplay;
use crate::input::{Action, InputState};
use strata_core::bag::find_ammo;
use strata_core::content::{Bow, Content, ItemId, SoundId};
use strata_core::id::Identifier;
use strata_protocol::{GameMode, WorldAction};

#[derive(Debug, Default)]
pub(super) struct Archery {
    drawn: Option<Drawn>,
    /// Just lowered with the attack button: the hand does nothing until it is let go.
    lowered: bool,
}

#[derive(Debug, Clone, Copy)]
struct Drawn {
    item: ItemId,
    slot: usize,
    seconds: f32,
}

/// What the bow does with this image's input.
pub(super) enum Gesture {
    /// Not a bow's matter.
    None,
    /// The hand is taken.
    Busy,
    Do(WorldAction),
}

pub(super) fn bow_of(content: &Content, item: ItemId) -> Option<&Bow> {
    content.items.get(item)?.bow.as_ref()
}

fn sound(content: &Content, name: Option<&Identifier>) -> Option<SoundId> {
    content.sounds.registry.key(name?)
}

impl Gameplay {
    /// Share of the time to draw the bow in hand, 0 to 1.
    pub fn tension(&self, content: &Content) -> Option<f32> {
        let drawn = self.archery.drawn?;
        let bow = bow_of(content, drawn.item)?;
        Some((drawn.seconds / bow.def.draw.max(0.01)).min(1.0))
    }

    /// Share of the walking speed kept.
    pub(super) fn draw_pace(&self) -> f32 {
        let bow = (self.archery.drawn).and_then(|drawn| bow_of(&self.info.content, drawn.item));
        bow.map_or(1.0, |bow| bow.def.pace)
    }

    /// Goes on drawing; `acts`: no screen is open, the player is up. Says what ends it.
    pub(super) fn follow_bow(&mut self, dt: f32, acts: bool, input: &InputState) -> Gesture {
        self.archery.lowered &= acts && input.is_held(Action::Attack);
        let Some(drawn) = &mut self.archery.drawn else {
            return match self.archery.lowered {
                true => Gesture::Busy,
                false => Gesture::None,
            };
        };
        drawn.seconds += dt;
        let drawn = *drawn;
        let in_hand = self.inventory.selected() == Some(drawn.item)
            && self.inventory.selected_index() == drawn.slot;
        let given_up = input.just_pressed(Action::Attack);
        if !acts || !in_hand || given_up {
            self.archery.drawn = None;
            self.archery.lowered = acts && given_up;
            return Gesture::Do(WorldAction::CancelUse);
        }
        if input.is_held(Action::Use) {
            return Gesture::Busy;
        }
        self.archery.drawn = None;
        let content = &self.info.content;
        if let Some(bow) = bow_of(content, drawn.item)
            && bow
                .def
                .shot(drawn.seconds / bow.def.draw.max(0.01))
                .is_some()
        {
            let shot = sound(content, bow.def.shot_sound.as_ref());
            self.vitals.hear(shot);
        }
        Gesture::Do(WorldAction::StopUse)
    }

    /// Brings the bow down without shooting.
    pub(super) fn lower_bow(&mut self) -> Option<WorldAction> {
        self.archery.drawn.take()?;
        Some(WorldAction::CancelUse)
    }

    /// The use button pressed with a bow in hand and something to shoot.
    pub(super) fn draw_bow(&mut self, input: &InputState) -> Option<WorldAction> {
        if !input.just_pressed(Action::Use) || self.archery.drawn.is_some() {
            return None;
        }
        let item = self.inventory.selected()?;
        let content = &self.info.content;
        let bow = bow_of(content, item)?;
        let slot = self.inventory.selected_index();
        let whole = self
            .inventory
            .stack(slot)
            .is_some_and(|bow| !bow.is_broken());
        if !whole || !(self.mode == GameMode::Creative || self.has_ammo(item)) {
            return None;
        }
        let pull = sound(content, bow.def.draw_sound.as_ref());
        self.vitals.hear(pull);
        self.archery.drawn = Some(Drawn {
            item,
            slot,
            seconds: 0.0,
        });
        Some(WorldAction::StartUse {
            item,
            slot: u8::try_from(slot).unwrap_or(u8::MAX),
        })
    }

    fn has_ammo(&self, bow: ItemId) -> bool {
        let content = &self.info.content;
        let quivers = content.quivers();
        let slots = &self.inventory.inventory().slots;
        quivers
            .get(&bow)
            .is_some_and(|wanted| find_ammo(slots, wanted, &content.bags).is_some())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "archery_tests.rs"]
mod tests;

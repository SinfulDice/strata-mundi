//! The survival gauges as the server tells them, and what the player feels: the red
//! flash and the shake of a hit, the notices over the hotbar, eating with the use button
//! held (progress and sounds), the chime of experience gained.

use super::Gameplay;
use crate::audio::{Audio, Cue};
use crate::input::{Action, InputState};
use crate::interaction::aim_source;
use std::cell::RefCell;
use strata_core::content::{Content, ItemId, SoundId};
use strata_core::survival::temperature::TemperatureZone;
use strata_protocol::commands::Feedback;
use strata_protocol::{ExperienceView, HurtView, VitalsView, WorldAction};

/// Seconds the red flash and the shake last.
const HURT_SECONDS: f32 = 0.4;
/// Seconds for the screen to go dark in bed (the server's 100 ticks of sleep).
const SLEEP_FADE_SECONDS: f32 = 4.5;
/// Seconds a notice over the hotbar stays (a bed, a gravestone).
const NOTICE_SECONDS: f32 = 5.0;
/// Seconds between two bites or sips heard while using an item.
const USE_SOUND_EVERY: f32 = 0.25;
/// Strongest shake, in radians (at 100 % and a heavy hit).
const MAX_SHAKE: f32 = 0.06;
/// Seconds for the frost or heat at the edges to come or go.
const EDGE_SECONDS: f32 = 1.5;

#[derive(Debug, Default)]
pub struct ClientVitals {
    pub view: Option<VitalsView>,
    /// Seconds left of the last hit's flash and shake, and how strong it was (0 to 1).
    pub hurt: f32,
    hurt_strength: f32,
    hurt_shakes: bool,
    /// How dark the screen is from sleeping, 0 to 1.
    pub sleep_fade: f32,
    /// The line over the hotbar and the seconds it has left.
    pub notice: Option<(Feedback, f32)>,
    /// The item and hotbar slot the use button was pressed on (to say when it stops).
    pressing: Option<(ItemId, usize)>,
    /// Seconds since the last bite or sip heard.
    since_sound: f32,
    sounds: Vec<SoundId>,
    /// The effects line of the HUD in a language, made again when the gauges change.
    effects_line: RefCell<Option<(String, Option<String>)>>,
    /// The zone the temperature got worse into, and the seconds since (the theme says how
    /// long its hint shows).
    pub hint: Option<(TemperatureZone, f32)>,
    /// Frost (below 0) or heat (above 0) at the edges of the screen: ±0.5 in a straining
    /// zone, ±1 in a harmful one, eased in and out.
    pub edges: f32,
}

impl ClientVitals {
    /// An effect keeps the player from doing this: the server would refuse it.
    pub fn forbids(&self, action: WorldAction) -> bool {
        let (strike, act) = self
            .view
            .as_ref()
            .map_or((false, false), |view| view.barred);
        match action {
            WorldAction::StopBreak | WorldAction::StopUse | WorldAction::CancelUse => false,
            WorldAction::Attack(_) => strike,
            _ => act,
        }
    }

    pub fn hit(&mut self, hurt: &HurtView, content: &Content) {
        self.hurt = HURT_SECONDS;
        let max = self.view.as_ref().map_or(20.0, |v| v.max_health.max(1.0));
        self.hurt_strength = (hurt.amount / max * 4.0).clamp(0.25, 1.0);
        self.hurt_shakes = hurt.shakes;
        if let Some(id) = content.sounds.registry.key(&hurt_sound()) {
            self.sounds.push(id);
        }
    }

    /// Sounds the player makes, heard at once.
    pub fn hear(&mut self, sound: Option<SoundId>) {
        self.sounds.extend(sound);
    }

    pub fn notice(&mut self, notice: Feedback) {
        self.notice = Some((notice, NOTICE_SECONDS));
    }

    /// How far the bite or sip the server counts is, 0 to 1.
    pub fn use_progress(&self, content: &Content) -> Option<f32> {
        let (item, left) = self.view.as_ref()?.using?;
        let needed = content.survival.consumables.get(&item)?.ticks.max(1);
        Some(1.0 - f32::from(left.min(needed)) / f32::from(needed))
    }

    /// The effects line in `language`, made by `make` only when the gauges changed.
    pub fn effects_line(
        &self,
        language: &str,
        make: impl FnOnce() -> Option<String>,
    ) -> Option<String> {
        let mut cached = self.effects_line.borrow_mut();
        match cached.as_ref() {
            Some((known, line)) if known == language => line.clone(),
            _ => {
                let line = make();
                *cached = Some((language.to_owned(), line.clone()));
                line
            }
        }
    }

    /// Red flash opacity, 0 to 1.
    pub fn flash(&self) -> f32 {
        if self.hurt <= 0.0 {
            return 0.0;
        }
        self.hurt / HURT_SECONDS * self.hurt_strength
    }

    /// Camera tilt of the shake this frame, in radians, for a setting of `percent`.
    pub fn shake(&self, percent: u32) -> f32 {
        if self.hurt <= 0.0 || !self.hurt_shakes {
            return 0.0;
        }
        let fade = self.hurt / HURT_SECONDS;
        let wave = (self.hurt * 60.0).sin();
        wave * fade * self.hurt_strength * MAX_SHAKE * percent.min(100) as f32 / 100.0
    }

    /// A new temperature zone: a hint when it gets further from comfort.
    fn temperature_changed(&mut self, before: TemperatureZone, now: TemperatureZone) {
        let worse = now.severity() > before.severity()
            || (now.severity() > 0
                && (now > TemperatureZone::Comfortable) != (before > TemperatureZone::Comfortable));
        if worse {
            self.hint = Some((now, 0.0));
        } else if now == TemperatureZone::Comfortable {
            self.hint = None;
        }
    }

    fn advance_temperature(&mut self, dt: f32) {
        if let Some((_, age)) = &mut self.hint {
            *age += dt;
        }
        let zone = self
            .view
            .as_ref()
            .and_then(|v| v.temperature)
            .map(|t| t.zone);
        let target = match zone {
            Some(TemperatureZone::Freezing) => -1.0,
            Some(TemperatureZone::Cold) => -0.5,
            Some(TemperatureZone::Hot) => 0.5,
            Some(TemperatureZone::Scorching) => 1.0,
            _ => 0.0,
        };
        let step = dt / EDGE_SECONDS;
        self.edges += (target - self.edges).clamp(-step, step);
    }

    /// Darkens toward black while in bed, clears once up.
    pub(super) fn fade_sleep(&mut self, dt: f32, sleeping: bool) {
        let step = dt / SLEEP_FADE_SECONDS;
        self.sleep_fade = if sleeping {
            (self.sleep_fade + step).min(1.0)
        } else {
            (self.sleep_fade - step * 4.0).max(0.0)
        };
    }

    pub(super) fn advance(&mut self, dt: f32, content: &Content) {
        self.advance_temperature(dt);
        self.hurt = (self.hurt - dt).max(0.0);
        if let Some((_, left)) = &mut self.notice {
            *left -= dt;
        }
        self.notice.take_if(|(_, left)| *left <= 0.0);
        let using = self.view.as_ref().and_then(|view| view.using);
        let Some((item, _)) = using else {
            self.since_sound = USE_SOUND_EVERY;
            return;
        };
        self.since_sound += dt;
        if self.since_sound >= USE_SOUND_EVERY {
            self.since_sound = 0.0;
            let sound = (content.survival.consumables.get(&item))
                .and_then(|c| c.sound.as_ref())
                .and_then(|id| content.sounds.registry.key(id));
            self.sounds.extend(sound);
        }
    }
}

/// A chime when points come in, a fanfare on a new level.
fn experience_sounds(
    old: ExperienceView,
    new: ExperienceView,
) -> impl Iterator<Item = &'static str> {
    let gained = (new.points > old.points).then_some("xp_pickup");
    let levelled = (new.level > old.level).then_some("level_up");
    gained.into_iter().chain(levelled)
}

fn hurt_sound() -> strata_core::id::Identifier {
    strata_core::survival::engine("hurt")
}

impl Gameplay {
    pub(super) fn receive_vitals(&mut self, view: VitalsView) {
        if let Some(player) = &mut self.player {
            player.movement.can_sprint = view.can_sprint;
        }
        let zone = |view: Option<&VitalsView>| {
            (view.and_then(|v| v.temperature)).map_or(TemperatureZone::Comfortable, |t| t.zone)
        };
        let before = zone(self.vitals.view.as_ref());
        self.vitals.temperature_changed(before, zone(Some(&view)));
        if let Some(old) = self.vitals.view.as_ref().map(|v| v.experience) {
            let sounds = experience_sounds(old, view.experience);
            let registry = &self.info.content.sounds.registry;
            let found =
                sounds.filter_map(|name| registry.key(&strata_core::survival::engine(name)));
            self.vitals.sounds.extend(found);
        }
        self.vitals.view = Some(view);
        self.vitals.effects_line.replace(None);
    }

    /// An empty bottle used on water fills; sneaking with an empty hand, one drinks.
    pub(super) fn fill_or_drink(&self, input: &InputState) -> Option<WorldAction> {
        if !input.just_pressed(Action::Use) || self.interaction.entity.is_some() {
            return None;
        }
        let survival = &self.info.content.survival;
        let target = aim_source(&self.camera, &self.view.world, &self.info)?;
        let block = self.view.world.block_at(target.block);
        match self.inventory.selected() {
            Some(item) => {
                let fill = survival.fills.get(&item)?;
                (fill.liquid == block).then_some(WorldAction::Fill {
                    item,
                    pos: target.block,
                })
            }
            None => {
                let drinkable = survival.drink_source == Some(block);
                (drinkable && input.is_held(Action::Sneak))
                    .then_some(WorldAction::Drink { pos: target.block })
            }
        }
    }

    /// Holding the use button with something to eat, drink or apply in hand consumes it
    /// (the server counts the time and says how far it is); letting go, or another item,
    /// stops.
    pub(super) fn use_consumable(&mut self, input: &InputState) -> Option<WorldAction> {
        let content = &self.info.content;
        let slot = self.inventory.selected_index();
        let held = self.inventory.selected();
        let consumable = held.filter(|item| content.survival.consumables.contains_key(item));
        let holding = input.is_held(Action::Use);
        match (self.vitals.pressing, consumable) {
            (Some(pressed), _) if !holding || Some(pressed) != held.map(|item| (item, slot)) => {
                self.vitals.pressing = None;
                Some(WorldAction::StopUse)
            }
            (None, Some(item)) if input.just_pressed(Action::Use) => {
                self.vitals.pressing = Some((item, slot));
                Some(WorldAction::StartUse {
                    item,
                    slot: u8::try_from(slot).unwrap_or(u8::MAX),
                })
            }
            _ => None,
        }
    }

    /// The bites, sips and hits of this frame.
    pub fn play_vitals(&mut self, audio: &mut Audio) {
        let at = self.camera.position;
        for sound in self.vitals.sounds.drain(..) {
            audio.play(Cue {
                sound,
                at,
                subtitled: false,
            });
        }
    }
}

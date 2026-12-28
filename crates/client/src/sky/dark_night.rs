//! Nights are darker far from any light: the sky lights the world less and the fog comes
//! closer. Beside a lamp, or with one in hand, the eyes see as far as they always did.
//! Only two numbers of the frame change, so it costs nothing, on any machine.

use super::SkyFrame;
use super::biome_fog::ease;
use crate::settings::{GraphicsSettings, Lighting};
use glam::Vec3;
use strata_protocol::GameMode;

/// Share of the night's sky light lost far from everything, under a new moon.
const DIMMED: f32 = 0.5;
/// How far one sees then, in blocks.
const SIGHT: f32 = 64.0;
/// Part of the darkness a full moon takes away.
const MOON_RELIEF: f32 = 0.4;
/// Block light at the eyes from which a lamp begins to help, and at which it does fully.
const LAMP: (f32, f32) = (4.0, 10.0);
/// Brightness setting, in percent, up to which nights are as dark as can be.
const FULL_UNTIL: f32 = 50.0;

/// How dark the sky of a night is, 0 by day to 1 under a new moon (`phase` 4 of 8).
pub(super) fn darkness(daylight: f32, phase: u8) -> f32 {
    let turn = f32::from(phase) / 8.0 * std::f32::consts::TAU;
    let full = (1.0 + turn.cos()) / 2.0;
    (1.0 - daylight) * (1.0 - MOON_RELIEF * full)
}

/// How much of the darkness the player's settings let through, 0 to 1: none with the option
/// off, without lighting (no lamp could help), at full
/// brightness, or for who only watches.
pub fn wanted(graphics: &GraphicsSettings, mode: GameMode) -> f32 {
    if mode == GameMode::Spectator || !graphics.dark_nights || graphics.lighting == Lighting::Flat {
        return 0.0;
    }
    let spare = 100.0 - graphics.brightness as f32;
    (spare / (100.0 - FULL_UNTIL)).clamp(0.0, 1.0)
}

/// How little the lamps around help the eyes, from the block light there (a lamp in hand
/// counted), 0 to 15: 1 far from any.
pub fn far_from_lamps(block_light: f32) -> f32 {
    1.0 - ((block_light - LAMP.0) / (LAMP.1 - LAMP.0)).clamp(0.0, 1.0)
}

/// `far_from_lamps`, eased as the player walks.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Loneliness {
    current: Option<f32>,
}

impl Loneliness {
    pub fn follow(&mut self, block_light: f32, seconds: f32) -> f32 {
        let target = far_from_lamps(block_light);
        let next = match self.current {
            Some(current) => current + (target - current) * ease(seconds),
            None => target,
        };
        self.current = Some(next);
        next
    }
}

impl SkyFrame {
    /// The night as dark as `amount` (0 to 1) wants. The fog of a cave stays its own: it
    /// only comes closer in the open (`openness`), and caves are alike by day and night.
    pub fn darkened(self, amount: f32, openness: f32) -> Self {
        let dark = self.darkness * amount.clamp(0.0, 1.0);
        Self {
            light: self.light * (1.0 - DIMMED * dark),
            blindness: dark * openness.clamp(0.0, 1.0),
            ..self
        }
    }

    /// What the fog fades into. In a darkened night it is as dark as the sky overhead: the
    /// hills it covers must not shine before the sky above the horizon.
    pub fn haze(&self) -> Vec3 {
        self.fog.lerp(self.fog.min(self.zenith), self.blindness)
    }

    /// Where the fog is complete, for one complete at `end` by day.
    pub fn sight(&self, end: f32) -> f32 {
        let near = SIGHT.min(end);
        end + (near - end) * self.blindness
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use strata_core::sky::{DayCycle, Moment, Sky};

    /// Midnight of a night with the moon in `phase`.
    fn midnight(phase: u64) -> SkyFrame {
        let cycle = DayCycle::default();
        let time = phase * cycle.length() + cycle.moment(Moment::Midnight);
        let frame = SkyFrame::at(&Sky::fallback(), &cycle, time as f64, false);
        assert_eq!(u64::from(frame.moon_phase), phase);
        frame
    }

    #[test]
    fn nights_are_darker_far_from_lamps_and_days_never() {
        let night = midnight(4);
        let lost = night.darkened(1.0, 1.0);
        assert!(
            lost.light <= night.light * 0.51 && lost.light >= 0.15,
            "still seen"
        );
        assert_eq!(lost.sight(200.0), SIGHT);
        assert_eq!(lost.sight(30.0), 30.0, "a small world is not made larger");
        assert_eq!(night.darkened(0.0, 1.0), night);
        let noon = SkyFrame::default();
        assert_eq!(noon.darkened(1.0, 1.0), noon);
    }

    #[test]
    fn the_moon_helps_and_caves_keep_their_fog() {
        let (new, full) = (midnight(4), midnight(0));
        let seen = |night: SkyFrame| night.darkened(1.0, 1.0);
        assert!(seen(full).light > seen(new).light);
        assert!(seen(full).sight(200.0) > seen(new).sight(200.0));
        assert_eq!(new.darkened(1.0, 0.0).sight(200.0), 200.0);
    }

    #[test]
    fn hills_in_the_fog_never_shine_before_the_night_sky() {
        let mut night = midnight(4);
        night.fog = night.zenith * 3.0;
        assert_eq!(night.darkened(1.0, 1.0).haze(), night.zenith);
        assert_eq!(night.haze(), night.fog, "beside a lamp, as before");
    }

    #[test]
    fn a_lamp_gives_the_sight_back() {
        assert_eq!(far_from_lamps(0.0), 1.0);
        assert_eq!(far_from_lamps(14.0), 0.0);
        let half = far_from_lamps(7.0);
        assert!(half > 0.0 && half < 1.0);
        let mut eyes = Loneliness::default();
        assert_eq!(eyes.follow(14.0, 0.1), 0.0, "the first frame snaps");
        let step = eyes.follow(0.0, 0.1);
        assert!(step > 0.0 && step < 0.2, "{step}");
    }

    #[test]
    fn brightness_and_the_option_rule_the_darkness() {
        let mut graphics = GraphicsSettings::default();
        let wanted = |graphics: &GraphicsSettings| super::wanted(graphics, GameMode::Survival);
        assert_eq!(super::wanted(&graphics, GameMode::Spectator), 0.0);
        assert_eq!(wanted(&graphics), 1.0, "by default");
        graphics.brightness = 75;
        assert_eq!(wanted(&graphics), 0.5);
        graphics.brightness = 100;
        assert_eq!(wanted(&graphics), 0.0);
        graphics.brightness = 0;
        assert_eq!(wanted(&graphics), 1.0);
        graphics.dark_nights = false;
        assert_eq!(wanted(&graphics), 0.0);
        graphics.dark_nights = true;
        graphics.lighting = Lighting::Flat;
        assert_eq!(wanted(&graphics), 0.0, "no lamp would help");
    }
}

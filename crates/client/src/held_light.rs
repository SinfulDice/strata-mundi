//! A lantern or a torch held in either hand lights the world around the player. Nothing
//! is meshed again: the renderer passes the light's place and level to the shaders, which
//! light each pixel by its distance (1 level per block, like block light), so walking
//! with a lantern costs one uniform per frame. The light goes through walls (no flood
//! fill); the graphics option shortens it or turns it off.

use crate::inventory::ClientInventory;
use serde::{Deserialize, Serialize};
use strata_core::content::Content;
use strata_core::inventory::OFFHAND;

/// Graphics option: how far a held light reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HeldLightMode {
    Off,
    /// `REDUCED_BY` levels less: a smaller circle (DS).
    Reduced,
    #[default]
    Full,
}

impl HeldLightMode {
    pub const ALL: [HeldLightMode; 3] = [Self::Off, Self::Reduced, Self::Full];
    pub const REDUCED_BY: u8 = 5;

    pub const fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Reduced => "reduced",
            Self::Full => "full",
        }
    }

    /// The level lit for an item giving `level`.
    pub fn level(self, level: u8) -> u8 {
        match self {
            Self::Off => 0,
            Self::Reduced => level.saturating_sub(Self::REDUCED_BY),
            Self::Full => level.min(15),
        }
    }
}

/// The light of what the player holds.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeldLight {
    pub place: glam::DVec3,
    /// As far as it is drawn: the option shortens it.
    pub drawn: f32,
    /// As the player feels it at night, whatever the option: who holds a lamp has one.
    pub felt: f32,
}

impl HeldLight {
    pub fn new(place: glam::DVec3, level: u8, mode: HeldLightMode) -> Self {
        Self {
            place,
            drawn: f32::from(mode.level(level)),
            felt: f32::from(level.min(15)),
        }
    }
}

impl Default for HeldLight {
    fn default() -> Self {
        Self::new(glam::DVec3::ZERO, 0, HeldLightMode::Off)
    }
}

/// The strongest light held in the hand or the off hand (0: none).
pub fn held_level(inventory: &ClientInventory, content: &Content) -> u8 {
    [inventory.selected_index(), OFFHAND]
        .into_iter()
        .filter_map(|index| inventory.stack(index))
        .filter(|stack| !stack.is_broken())
        .filter_map(|stack| content.items.get(stack.item)?.utility.held_light)
        .max()
        .unwrap_or(0)
}

/// How far under the eyes a held light shines from.
const HAND_BELOW_EYES: f64 = 0.5;

/// The lantern or torch in hand, lighting from the hand (a little under the eyes).
pub fn held_light_at(
    game: &crate::gameplay::Gameplay,
    content: &Content,
    mode: HeldLightMode,
) -> HeldLight {
    let hand = game.camera.position - glam::DVec3::Y * HAND_BELOW_EYES;
    HeldLight::new(hand, held_level(&game.inventory, content), mode)
}

/// Light from a held light of `level` at `distance` blocks, 0 to 1 (as in the shaders).
pub fn light_at(level: f32, distance: f32) -> f32 {
    ((level - distance) / 15.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_light_fades_one_level_per_block() {
        assert_eq!(light_at(14.0, 0.0), 14.0 / 15.0);
        assert_eq!(light_at(14.0, 4.0), 10.0 / 15.0);
        assert_eq!(light_at(14.0, 14.0), 0.0);
        assert_eq!(light_at(14.0, 30.0), 0.0);
        assert_eq!(light_at(0.0, 0.0), 0.0, "no light held");
    }

    #[test]
    fn a_torch_in_hand_gives_the_sight_back_with_every_option() {
        for mode in HeldLightMode::ALL {
            let torch = HeldLight::new(glam::DVec3::ZERO, 14, mode);
            assert_eq!(torch.drawn, f32::from(mode.level(14)));
            assert_eq!(crate::sky::far_from_lamps(torch.felt), 0.0, "{mode:?}");
        }
        let nothing = HeldLight::default().felt;
        assert_eq!(crate::sky::far_from_lamps(nothing), 1.0);
    }

    #[test]
    fn the_option_shortens_or_turns_off_the_light() {
        assert_eq!(HeldLightMode::Full.level(14), 14);
        assert_eq!(HeldLightMode::Reduced.level(14), 9);
        assert_eq!(HeldLightMode::Reduced.level(3), 0);
        assert_eq!(HeldLightMode::Off.level(14), 0);
    }
}

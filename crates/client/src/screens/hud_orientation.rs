//! The HUD's way-finding: the heading strip (option), the coordinates (option), and the
//! line of a compass or a clock held in either hand.

use crate::gameplay::Gameplay;
use crate::heading::{
    MarkKind, bearing, clock_time, coordinates, direction_key, distance, strip_marks,
};
use crate::ui::{HeadingMark, MarkLook};
use strata_core::book::compass_target;
use strata_core::content::{Content, Instrument};
use strata_core::id::Identifier;
use strata_core::inventory::{ItemStack, OFFHAND};
use strata_core::physics::EYE_HEIGHT;

/// What the compass points to when it was never turned.
const DEFAULT_TARGET: &str = "strata:spawn";

pub fn heading_marks(game: &Gameplay, content: &Content, language: &str) -> Vec<HeadingMark> {
    let marks = strip_marks(game.camera.position, game.camera.yaw, &game.landmarks);
    marks
        .into_iter()
        .map(|mark| HeadingMark {
            at: mark.at,
            look: match mark.kind {
                MarkKind::Tick => MarkLook::Tick,
                MarkKind::Point { key, major } => MarkLook::Label {
                    text: content.translations.text(language, key),
                    major,
                },
                MarkKind::Landmark(kind) => MarkLook::Diamond(landmark_color(&kind)),
            },
        })
        .collect()
}

/// The theme colour of a landmark kind: `landmark_<name>`.
fn landmark_color(kind: &Identifier) -> String {
    format!("landmark_{}", kind.name())
}

/// « X 12 · Y 64 · Z -40 » (the block of the feet).
pub fn coordinates_line(game: &Gameplay, content: &Content, language: &str) -> String {
    let feet = game.camera.position - glam::DVec3::Y * EYE_HEIGHT;
    let [x, y, z] = coordinates(feet).map(|v| v.to_string());
    let args = [("x", x), ("y", y), ("z", z)];
    content
        .translations
        .text_with(language, "hud-coordinates", &args)
}

/// The compass or the clock in hand (the hand first, then the off hand).
pub fn instrument_line(game: &Gameplay, content: &Content, language: &str) -> Option<String> {
    let hands = [game.inventory.selected_index(), OFFHAND];
    let (stack, instrument) = hands.into_iter().find_map(|index| {
        let stack = game.inventory.stack(index)?;
        let instrument = content.items.get(stack.item)?.utility.instrument?;
        Some((stack, instrument))
    })?;
    Some(match instrument {
        Instrument::Compass => compass_text(game, stack, content, language)?,
        Instrument::Clock => clock_text(game, content, language)?,
        Instrument::Whistle => return None,
    })
}

fn compass_text(
    game: &Gameplay,
    stack: &ItemStack,
    content: &Content,
    language: &str,
) -> Option<String> {
    let translations = &content.translations;
    let target = compass_target(&stack.data).or_else(|| DEFAULT_TARGET.parse().ok())?;
    let place = translations.text(language, &target.translation_key("landmark"));
    let landmark = game.landmarks.iter().find(|l| l.kind == target);
    let Some(landmark) = landmark else {
        return Some(translations.text_with(language, "compass-lost", &[("place", place)]));
    };
    let eyes = game.camera.position;
    let to = landmark.position.into();
    let direction = translations.text(language, direction_key(bearing(eyes, to), game.camera.yaw));
    let args = [
        ("place", place),
        ("distance", distance(eyes, to).to_string()),
        ("direction", direction),
    ];
    Some(translations.text_with(language, "compass-line", &args))
}

fn clock_text(game: &Gameplay, content: &Content, language: &str) -> Option<String> {
    let (day, cycle) = (game.day.as_ref()?, game.day_cycle.as_ref()?);
    let (hours, minutes) = clock_time(cycle.fraction(day.time()));
    let args = [
        ("hours", hours.to_string()),
        ("minutes", format!("{minutes:02}")),
        ("day", (cycle.day(day.time() as u64) + 1).to_string()),
    ];
    Some(
        content
            .translations
            .text_with(language, "clock-line", &args),
    )
}

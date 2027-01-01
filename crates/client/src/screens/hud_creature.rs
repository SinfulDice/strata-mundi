//! The name of the creature under the crosshair, and what there is to know of how it is
//! doing.

use crate::gameplay::Gameplay;
use strata_core::content::Content;
use strata_protocol::{Answer, NetEntity};

/// Seconds what the last blow told stays written.
const TOLD_SECONDS: f32 = 2.5;

pub fn creature_line(
    game: &Gameplay,
    entity: NetEntity,
    content: &Content,
    language: &str,
) -> Option<String> {
    let entities = &game.view.world.entities;
    let kind = entities.kind(entity)?;
    content.entities.get(kind)?.mob?;
    let tr = &content.translations;
    let species = content.entities.identifier(kind)?;
    let looks = entities.looks(entity).unwrap_or_default();
    let told = (game.last_strike)
        .filter(|(strike, age)| strike.target == entity && *age < TOLD_SECONDS)
        .map_or(Answer::Ordinary, |(strike, _)| strike.answer);
    let told = match told {
        Answer::Ordinary => None,
        Answer::Weak => Some("hud-creature-weak"),
        Answer::Resists => Some("hud-creature-resists"),
    };
    let home = looks.at_home.then_some("hud-creature-at-home");
    let name = tr.text(language, &species.translation_key("entity"));
    let parts: Vec<String> = std::iter::once(name)
        .chain(
            [told, home]
                .into_iter()
                .flatten()
                .map(|key| tr.text(language, key)),
        )
        .collect();
    Some(parts.join(&tr.text(language, "hud-effect-separator")))
}

//! What a training dummy tells over the crosshair: its name, the last blow (critical or
//! not) and the damage since it was last whole.

use crate::gameplay::Gameplay;
use strata_core::content::Content;
use strata_protocol::NetEntity;

/// Seconds the last blow stays written.
const STRIKE_SECONDS: f32 = 5.0;

pub fn dummy_line(
    game: &Gameplay,
    entity: NetEntity,
    content: &Content,
    language: &str,
) -> Option<String> {
    let kind = game.view.world.entities.kind(entity)?;
    content.entities.get(kind)?.dummy?;
    let tr = &content.translations;
    let name = tr.text(
        language,
        &content.entities.identifier(kind)?.translation_key("entity"),
    );
    let strike = game
        .last_strike
        .filter(|(strike, age)| strike.target == entity && *age < STRIKE_SECONDS);
    let Some((strike, _)) = strike else {
        return Some(name);
    };
    let key = if strike.critical {
        "hud-dummy-critical"
    } else {
        "hud-dummy-blow"
    };
    let args = [
        ("name", name),
        ("damage", format!("{:.1}", strike.amount)),
        ("total", format!("{:.1}", strike.total)),
    ];
    Some(tr.text_with(language, key, &args))
}

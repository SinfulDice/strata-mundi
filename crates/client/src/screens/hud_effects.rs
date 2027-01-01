//! The effects and curses on the player: one line on the HUD, a sheet beside the inventory.

use crate::gameplay::Gameplay;
use strata_core::content::Content;
use strata_protocol::EffectView;

/// Told by name on the HUD; the others are counted.
const NAMED: usize = 3;
/// Explained on the sheet; the others are named.
const EXPLAINED: usize = 3;

/// « Saignement 12 s, Soin 4 s ». Made again only when the gauges change.
pub fn effect_line(game: &Gameplay, content: &Content, language: &str) -> Option<String> {
    let view = (game.vitals.view.as_ref()).filter(|_| !game.mode().invulnerable())?;
    let line = || line_of(&view.effects, content, language);
    game.vitals.effects_line(language, line)
}

fn line_of(effects: &[EffectView], content: &Content, language: &str) -> Option<String> {
    let mut names: Vec<String> = (worst_first(effects).into_iter().take(NAMED))
        .map(|effect| name_of(effect, content, language))
        .collect();
    if effects.len() > NAMED {
        names.push(format!("+{}", effects.len() - NAMED));
    }
    let separator = content.translations.text(language, "hud-effect-separator");
    (!names.is_empty()).then(|| names.join(&separator))
}

/// Each with what it does, and how a curse is lifted.
pub fn effects_sheet(effects: &[EffectView], content: &Content, language: &str) -> String {
    let sorted = worst_first(effects);
    let (first, others) = sorted.split_at(sorted.len().min(EXPLAINED));
    let told = first.iter().map(|effect| {
        let about = format!("{}-about", effect.effect.translation_key("effect"));
        let about = content.translations.text(language, &about);
        format!("> {}\n{about}", name_of(effect, content, language))
    });
    let separator = content.translations.text(language, "hud-effect-separator");
    let others: Vec<_> = (others.iter())
        .map(|effect| name_of(effect, content, language))
        .collect();
    let others = (!others.is_empty()).then(|| format!("> {}", others.join(&separator)));
    told.chain(others).collect::<Vec<_>>().join("\n")
}

/// The curses, what harms, then what helps.
fn worst_first(effects: &[EffectView]) -> Vec<&EffectView> {
    let mut sorted: Vec<&EffectView> = effects.iter().collect();
    sorted.sort_by_key(|effect| (effect.seconds_left.is_some(), !effect.harmful));
    sorted
}

fn name_of(effect: &EffectView, content: &Content, language: &str) -> String {
    let translations = &content.translations;
    let name = translations.text(language, &effect.effect.translation_key("effect"));
    match effect.seconds_left {
        Some(seconds) => {
            let args = [("effect", name), ("seconds", seconds.to_string())];
            translations.text_with(language, "hud-effect", &args)
        }
        None => translations.text_with(language, "hud-curse", &[("effect", name)]),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "hud_effects_tests.rs"]
mod tests;

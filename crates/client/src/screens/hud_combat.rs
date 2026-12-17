//! What a training dummy tells over the crosshair: its name, the last blow (critical or
//! not) and the damage since it was last whole.

use crate::gameplay::Gameplay;
use strata_core::content::{Content, ItemId};
use strata_core::knowledge::ItemKnowledge;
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
        (
            "damage",
            damage_text(game, content, language, strike.amount),
        ),
        ("total", damage_text(game, content, language, strike.total)),
    ];
    Some(tr.text_with(language, key, &args))
}

/// The damage a blow did, or « ? » while the weapon in hand is not understood: the dummy
/// does not reveal an unknown weapon's numbers (D119).
fn damage_text(game: &Gameplay, content: &Content, language: &str, amount: f32) -> String {
    match weapon_hidden(game.inventory.selected(), &game.knowledge, content) {
        true => content
            .translations
            .text(language, "knowledge-unknown-number"),
        false => format!("{amount:.1}"),
    }
}

fn weapon_hidden(held: Option<ItemId>, knowledge: &ItemKnowledge, content: &Content) -> bool {
    held.is_some_and(|item| {
        let hides = content
            .items
            .get(item)
            .is_some_and(|i| i.has_hidden_stats());
        hides && !knowledge.stats_known(item)
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn the_dummy_keeps_an_unknown_weapon_s_numbers_hidden() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = strata_core::pack::PackSet::discover(&dir, &mut Vec::new());
        let content = &Content::load(&packs, &Default::default()).0;
        let sword = content
            .items
            .key(&"strata:iron_sword".parse().unwrap())
            .unwrap();
        let stick = content.items.key(&"strata:stick".parse().unwrap()).unwrap();
        let mut knowledge = ItemKnowledge::default();
        assert!(weapon_hidden(Some(sword), &knowledge, content));
        assert!(!weapon_hidden(Some(stick), &knowledge, content));
        assert!(!weapon_hidden(None, &knowledge, content), "bare hands");
        knowledge.studied.insert(sword);
        assert!(!weapon_hidden(Some(sword), &knowledge, content));
    }
}

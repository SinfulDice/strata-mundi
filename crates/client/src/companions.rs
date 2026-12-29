//! The companions as the interface tells them: their names, and a line each for the HUD.

use strata_core::content::Content;
use strata_protocol::CompanionsView;

/// Their names, numbered among those of the same species.
pub fn names<'a>(
    view: &'a CompanionsView,
    content: &'a Content,
    language: &'a str,
) -> impl Iterator<Item = String> + 'a {
    view.list.iter().enumerate().map(move |(index, one)| {
        let name = (content.entities.identifier(one.kind)).map_or_else(String::new, |id| {
            (content.translations).text(language, &id.translation_key("entity"))
        });
        let alike = |others: &[strata_protocol::CompanionView]| {
            (others.iter())
                .filter(|other| other.kind == one.kind)
                .count()
        };
        if alike(&view.list) == 1 {
            return name;
        }
        let number = alike(&view.list[..=index]).to_string();
        let args = [("name", name), ("number", number)];
        (content.translations).text_with(language, "companion-numbered", &args)
    })
}

pub mod lines {
    use super::*;
    use crate::ui::PartyRow;
    use strata_protocol::{CompanionView, Whereabouts};

    /// The translation key of what one is doing.
    pub fn doing(one: &CompanionView) -> String {
        match one.whereabouts {
            Whereabouts::Here => format!("companion-does-{}", one.order.name()),
            Whereabouts::Coming => "companion-coming".to_owned(),
            Whereabouts::PutAway => "companion-at-home".to_owned(),
            Whereabouts::Resting => "companion-resting".to_owned(),
        }
    }

    /// Those that go along, for the HUD.
    pub fn party(view: &CompanionsView, content: &Content, language: &str) -> Vec<PartyRow> {
        (names(view, content, language).zip(&view.list))
            .filter(|(_, one)| one.is_active())
            .map(|(name, one)| {
                let doing = content.translations.text(language, &doing(one));
                let args = [("name", name), ("doing", doing)];
                PartyRow {
                    text: (content.translations).text_with(language, "companion-line", &args),
                    health: f32::from(one.health) / 100.0,
                    dim: one.whereabouts != Whereabouts::Here,
                }
            })
            .collect()
    }

    /// What the HUD editor shows.
    pub fn sample(content: &Content, language: &str) -> Vec<PartyRow> {
        vec![PartyRow {
            text: content.translations.text(language, "companion-sample"),
            health: 0.7,
            dim: false,
        }]
    }
}

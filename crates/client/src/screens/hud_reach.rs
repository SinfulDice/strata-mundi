//! Under the crosshair, while a block is about to be placed: how far it may still reach
//! out from its support, that it would stay without holding anything, or that it would
//! fall (structural integrity).

use crate::gameplay::Gameplay;
use strata_core::content::Content;
use strata_core::structure::Reach;

pub fn reach_line(game: &Gameplay, content: &Content, language: &str) -> Option<String> {
    Some(reach_text(game.reach.reach()?, content, language))
}

/// What the HUD editor shows.
pub fn sample_line(content: &Content, language: &str) -> String {
    let sample = Reach {
        span: 4,
        distance: Some(2),
        resting: false,
    };
    reach_text(sample, content, language)
}

fn reach_text(reach: Reach, content: &Content, language: &str) -> String {
    let translations = &content.translations;
    match (reach.left(), reach.resting) {
        (Some(left), _) => {
            let args = [("left", left.to_string()), ("span", reach.span.to_string())];
            translations.text_with(language, "hud-reach", &args)
        }
        (None, true) => translations.text(language, "hud-reach-rests"),
        (None, false) => translations.text(language, "hud-reach-falls"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_tells_the_reach_left_the_rest_or_the_fall() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = strata_core::pack::PackSet::discover(&dir, &mut Vec::new());
        let content = Content::load(&packs, &Default::default()).0;
        let left = Reach {
            span: 4,
            distance: Some(1),
            resting: false,
        };
        assert!(reach_text(left, &content, "en").contains('3'));
        let falls = Reach {
            distance: None,
            ..left
        };
        let rests = Reach {
            distance: Some(6),
            resting: true,
            ..left
        };
        let lines = [left, falls, rests].map(|r| reach_text(r, &content, "en"));
        assert!(lines[0] != lines[1] && lines[1] != lines[2] && lines[0] != lines[2]);
    }
}

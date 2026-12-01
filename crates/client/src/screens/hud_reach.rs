//! Under the crosshair, while a block is about to be placed: how far it may still reach
//! out from its support, or that it would fall (structural integrity).

use crate::gameplay::Gameplay;
use crate::prediction::predicted_placement;
use crate::world::ClientWorld;
use strata_core::content::{BlockId, Content};
use strata_core::coords::BlockPos;
use strata_core::structure::{Reach, reach};
use strata_core::updates::BlockAccess;

/// The blocks the client has, for the preview (never written).
struct Seen<'a>(&'a ClientWorld);

impl BlockAccess for Seen<'_> {
    fn block(&self, pos: BlockPos) -> Option<BlockId> {
        self.0.is_loaded(pos).then(|| self.0.block_at(pos))
    }

    fn set_block(&mut self, _pos: BlockPos, _block: BlockId) -> bool {
        false
    }
}

pub fn reach_line(game: &Gameplay, content: &Content, language: &str) -> Option<String> {
    if !game.controls.reach_preview || !game.structural_integrity || !game.mode().interacts() {
        return None;
    }
    let target = game.interaction.target?;
    let block = game
        .inventory
        .selected()
        .and_then(|item| game.info.block_of(item))?;
    let world = &game.view.world;
    let (pos, placed) =
        predicted_placement(&game.info, world, target.block, target.face, block, None)?;
    let rules = game.info.updates.structure();
    Some(reach_text(
        reach(&Seen(world), rules, pos, placed)?,
        content,
        language,
    ))
}

/// What the HUD editor shows.
pub fn sample_line(content: &Content, language: &str) -> String {
    let sample = Reach {
        span: 4,
        distance: Some(2),
    };
    reach_text(sample, content, language)
}

fn reach_text(reach: Reach, content: &Content, language: &str) -> String {
    let translations = &content.translations;
    match reach.left() {
        Some(left) => {
            let args = [("left", left.to_string()), ("span", reach.span.to_string())];
            translations.text_with(language, "hud-reach", &args)
        }
        None => translations.text(language, "hud-reach-falls"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_tells_the_reach_left_or_the_fall() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = strata_core::pack::PackSet::discover(&dir, &mut Vec::new());
        let content = Content::load(&packs, &Default::default()).0;
        let left = Reach {
            span: 4,
            distance: Some(1),
        };
        assert!(reach_text(left, &content, "en").contains('3'));
        let falls = Reach {
            span: 4,
            distance: None,
        };
        assert_ne!(
            reach_text(falls, &content, "en"),
            reach_text(left, &content, "en")
        );
    }
}

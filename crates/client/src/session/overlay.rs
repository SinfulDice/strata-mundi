use super::Session;
use crate::creature_watch::{Tag, Words};
use crate::debug_overlay::DebugView;
use crate::input::Action;
use crate::stage::Stage;

impl Session {
    pub(super) fn debug_lines(&self) -> Vec<String> {
        if !self.debug.visible {
            return Vec::new();
        }
        let game = match &self.stage {
            Stage::Playing(world) => Some(&world.game),
            _ => None,
        };
        // Where the player is and looks, whatever the view.
        let camera = game.map_or_else(|| self.camera(), |game| game.eyes());
        let adapter = self.gpu.adapter.get_info();
        self.debug.lines(&DebugView {
            content: &self.content,
            language: &self.applied.interface.language,
            camera: &camera,
            game,
            adapter: &adapter,
            render_distance: self.applied.graphics.render_distance,
            creature_keys: [Action::ToggleDebug, Action::WatchCreatures]
                .map(|action| self.screens.key_of(action)),
        })
    }

    /// What the creatures nearby do, over their heads.
    pub(super) fn creature_tags(&self) -> Vec<Tag> {
        let Stage::Playing(world) = &self.stage else {
            return Vec::new();
        };
        let words = Words {
            content: &self.content,
            language: &self.applied.interface.language,
        };
        let (width, height) = self.surface.size();
        let aspect = width as f32 / height.max(1) as f32;
        (world.game.creature_watch.as_ref()).map_or_else(Vec::new, |watch| {
            let game = &world.game;
            watch.tags(&game.view.world.entities, &game.seen.camera, aspect, &words)
        })
    }
}

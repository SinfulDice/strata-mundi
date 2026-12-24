//! Resources read again while the game runs (textures, translations, interface files,
//! shaders): edit a pack, press the key, see the result. Blocks, items and entity types cannot change
//! this way, since the server and the open world use them.

use super::Session;
use crate::app::ClientError;
use crate::mesher::BlockTable;
use crate::models::ModelLibrary;
use crate::render::{PostProcess, RenderOptions, Renderer, TextureFiltering, UiPipeline};
use crate::sign_ink::SignInk;
use crate::ui::UiAtlas;
use std::sync::Arc;
use strata_core::content::Content;
use strata_core::id::Identifier;

impl Session {
    /// Returns whether the new resources are in use (otherwise the old ones stay).
    pub(super) fn reload_resources(&mut self) -> Result<bool, ClientError> {
        let enabled = &self.applied.game.resource_packs;
        let Some((content, ui)) = self.launcher.reload_resources(enabled) else {
            return Ok(self.reload_failed(&"unusable packs"));
        };
        if !same_registries(&self.content, &content) {
            self.screens.show_notice("ui-reload-blocks-changed");
            return Ok(false);
        }
        let graphics = &self.applied.graphics;
        let filtering = TextureFiltering::for_settings(graphics);
        let format = self.surface.format();
        let atlas = UiAtlas::build(&content, ui.font.font(1));
        let gpu = &self.gpu;
        let made = gpu.guarded(|| {
            let mut renderer = Renderer::new(gpu, format, &content.textures, filtering);
            let creatures = &mut renderer.creatures;
            creatures.load(gpu, &content, graphics.max_texture_size)?;
            let post = PostProcess::new(gpu, format);
            let ui_pipeline = UiPipeline::new(gpu, format, &atlas.image);
            Ok((renderer, post, ui_pipeline))
        });
        let (mut renderer, post, ui_pipeline) = match made.and_then(|made| made) {
            Ok(made) => made,
            Err(error) => return Ok(self.reload_failed(&error)),
        };
        renderer.ambient_occlusion = f32::from(u8::from(graphics.ambient_occlusion));
        renderer.vertical_distance = graphics.vertical_distance;
        renderer.options = RenderOptions::from_settings(&self.applied);
        renderer.models.library = ModelLibrary::from_content(&content);
        renderer.models.ink = SignInk::new(&content, Some(ui.font.font(1)));
        self.renderer = renderer;
        self.post = post;
        self.table = Arc::new(BlockTable::from_content(&content));
        self.content = content;
        self.screens.replace_assets(ui, atlas, ui_pipeline);
        self.screens.wardrobe.forget_file();
        self.show_skin();
        self.screens.available_packs = self.launcher.resource_packs();
        self.remesh()?;
        let table = crate::particles::ParticleTable::from_content(&self.content);
        self.creatures_take_content();
        if let Some(particles) = self.particles_mut() {
            particles.set_table(table);
        }
        self.audio.set_content(&self.content);
        tracing::info!("resources reloaded");
        Ok(true)
    }
}

impl Session {
    /// Always `false`: the resources were not replaced.
    fn reload_failed(&mut self, error: &dyn std::fmt::Display) -> bool {
        tracing::warn!(%error, "resources not reloaded");
        self.screens.show_notice("ui-reload-failed");
        false
    }
}

fn same_registries(old: &Content, new: &Content) -> bool {
    fn names<'a>(ids: impl Iterator<Item = &'a Identifier>) -> Vec<&'a Identifier> {
        ids.collect()
    }
    names(old.blocks.iter().map(|(_, id, _)| id)) == names(new.blocks.iter().map(|(_, id, _)| id))
        && names(old.items.iter().map(|(_, id, _)| id))
            == names(new.items.iter().map(|(_, id, _)| id))
        && names(old.entities.iter().map(|(_, id, _)| id))
            == names(new.entities.iter().map(|(_, id, _)| id))
}

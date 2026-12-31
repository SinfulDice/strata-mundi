//! What shows of the block aimed at and of those being broken.

use super::Gameplay;
use crate::audio::Audio;
use crate::hammer::{held_gear, outline_box};
use crate::render::{Outline, Renderer};
use strata_core::content::HitShape;
use strata_protocol::ClientConnection;

impl Gameplay {
    /// The aimed block's outline, the cracks of the blocks being broken, and the hits of
    /// this frame (a fragment and a sound each).
    pub fn show_breaking(&mut self, renderer: &mut Renderer, audio: &mut Audio) {
        let overlays = &mut renderer.overlays;
        let world = &self.view.world;
        let content = &self.info.content;
        let gear = held_gear(&self.inventory, content);
        let yaw = self.camera.yaw;
        overlays.outline = (self.interaction.target).map(|hit| {
            let (low, high) = outline_box(hit, &gear, yaw, world, content);
            match self.info.hit_box(world.block_at(hit.block)) {
                Some(HitShape::Shape(shape)) if low == high => Outline::Shape(low, shape),
                _ => Outline::Area(low, high),
            }
        });
        let entities = &world.entities;
        overlays.debug = (self.creature_watch.as_ref())
            .map_or_else(Vec::new, |watch| watch.lines(entities, &self.seen.camera));
        let mining = &mut self.interaction.mining;
        overlays.cracks = mining.draws(world, &self.info, self.seen.camera.position);
        for (pos, face) in mining.hits.drain(..) {
            self.view.particles.block_hit(pos, face, world);
            audio.block_hit(pos, world.block_at(pos));
        }
    }

    /// A screen, a menu or another window took over: a break in progress stops.
    pub fn cancel_tasks(&mut self, connection: &ClientConnection) {
        if let Some(stop) = self.interaction.mining.cancel() {
            self.send_action(stop, connection);
        }
        if let Some(lower) = self.lower_bow() {
            self.send_action(lower, connection);
        }
    }
}

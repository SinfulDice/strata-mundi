//! One tick of the game, in order.

use super::{BlockChange, Game, terrain};
use crate::loader::{Bounded, ColumnLoader};
use crate::systems::{boat_movement, player_movement, wake_boats};

impl Game {
    /// Runs one tick of player and boat physics, liquids and fire; returns the blocks changed.
    pub fn tick(&mut self, loader: &mut ColumnLoader) -> Vec<BlockChange> {
        self.tick += 1;
        self.apply_equipment();
        self.knowledge_tick();
        let border = self.border;
        let terrain = terrain::WorldTerrain::new(loader, &self.rules, border);
        let before = self.player_body().map(|body| body.position);
        let dismounts = player_movement(&mut self.ecs, &terrain);
        for rider in dismounts {
            self.dismount(loader, rider);
        }
        self.mounts_tick(loader);
        self.seats_tick(loader);
        let terrain = terrain::WorldTerrain::new(loader, &self.rules, border);
        let moved = boat_movement(&mut self.ecs, &self.rules, &terrain);
        self.report_moves(&moved);
        self.count_moves(before);
        self.player_noises(before);
        self.drops_tick(loader);
        self.orbs_tick(loader);
        self.dummies_tick(loader);
        self.spawning_tick(loader);
        self.companions_tick(loader);
        let mut changes = self.mobs_tick(loader);
        self.projectiles_tick(loader);
        self.magnets_tick(loader);
        changes.extend(self.run_queued_actions(loader));
        self.vitals_tick(loader);
        self.send_landmarks();
        changes.extend(self.death_check(loader));
        changes.extend(self.sleep_tick(loader));
        self.check_bed_arrival(loader);
        self.check_camp_arrival(loader);
        changes.extend(self.mining_tick(loader));
        changes.extend(self.furnaces_tick(loader));
        self.grills_tick(loader);
        self.progress_tick(loader);
        let arrived = loader.take_arrived();
        for &pos in &arrived {
            self.wake_column_furnaces(pos);
            self.wake_column_mobs(loader, pos);
            self.note_new_land(loader, pos);
            if let Some(column) = loader.column(pos) {
                self.updates.wake_fires(column);
            }
        }
        let mut world = Bounded { loader, border };
        let ticked = changes.len();
        self.updates.tick(&mut world, &mut changes);
        self.settle_blocks(loader, ticked, &mut changes);
        self.settle_arrived_paintings(loader, &arrived, &mut changes);
        self.forget_heat(&changes, !arrived.is_empty());
        wake_boats(&mut self.ecs, &self.rules, &changes);
        self.settle_block_entities(loader, &changes[ticked..]);
        changes
    }
}

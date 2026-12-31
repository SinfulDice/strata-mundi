//! A new game: the player's entity with its components, and the state around it.

use super::{BlockEntities, CraftWindow, Game};
use crate::ecs::{Ecs, PlayerControl};
use crate::rules::BlockRules;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use strata_core::inventory::{DurabilityMode, PlayerInventory};
use strata_core::physics::{Body, MovementSettings};
use strata_core::updates::{BlockUpdates, FluidSettings};
use strata_protocol::{GameMode, MAX_CREATURE_DISTANCE, MIN_VIEW_DISTANCE};

impl Game {
    pub fn new(rules: BlockRules, border: i32, spawn: Body, mode: GameMode) -> Self {
        let mut ecs = Ecs::default();
        let player = ecs.entities.spawn();
        ecs.bodies.insert(player, spawn);
        ecs.inventories.insert(player, PlayerInventory::default());
        ecs.crafts.insert(player, CraftWindow::default());
        ecs.experiences.insert(player, Default::default());
        ecs.recipes
            .insert(player, rules.recipes.starting().collect());
        ecs.studies.insert(player, Default::default());
        let movement = MovementSettings {
            can_fly: mode.can_fly(),
            no_clip: mode == GameMode::Spectator,
            ..MovementSettings::default()
        };
        ecs.controls
            .insert(player, PlayerControl::new(movement, mode));
        let updates = BlockUpdates::new(Arc::clone(rules.updates()), FluidSettings::default());
        let spawn_point = spawn.position;
        let mut game = Self {
            ecs,
            player,
            rules,
            border,
            view_distance: MIN_VIEW_DISTANCE,
            updates,
            tick: 0,
            messages: Vec::new(),
            block_entities: BlockEntities::default(),
            inventory_dirty: false,
            loot_seed: 0,
            torn: Vec::new(),
            craft_dirty: false,
            discover_recipes: true,
            durability: DurabilityMode::default(),
            unknown_recipes: Vec::new(),
            unknown_studies: Default::default(),
            furnaces: BTreeMap::new(),
            waiting_furnaces: HashMap::new(),
            grills: Default::default(),
            stats_cache: Default::default(),
            worn_cache: Default::default(),
            furnace_view: None,
            magnets: Default::default(),
            bag_magnet: None,
            survival_options: Default::default(),
            spawn: spawn_point,
            biomes: Vec::new(),
            vitals_sent: None,
            landmarks_sent: None,
            landmarks_stale: true,
            spawn_dimension: None,
            player_name: String::new(),
            daylight: 1.0,
            dimension: None,
            death_items: Default::default(),
            hardcore: false,
            dead: None,
            last_harm: None,
            bed: None,
            bed_check: false,
            morning_due: false,
            stats: Default::default(),
            locked: false,
            discovery: Default::default(),
            item_lifetime: None,
            save_due: false,
            journal: Vec::new(),
            marks: Vec::new(),
            camp: None,
            camp_check: false,
            progress: Default::default(),
            recipe_progress: Default::default(),
            advancements_on: true,
            progress_sent: None,
            creature_distance: f64::from(MAX_CREATURE_DISTANCE),
            paths: Default::default(),
            stirred: 0,
            watch: None,
            commands_allowed: false,
            thinking: true,
            monsters: true,
            population: Default::default(),
            arriving: true,
            settled_from: 0,
            creatures_change_blocks: true,
            explosions_break_blocks: true,
            battered: Default::default(),
            pasture: Default::default(),
            searches: Default::default(),
            noises: Default::default(),
            glimpses: Default::default(),
            blessings: Vec::new(),
            companions: Default::default(),
        };
        game.fresh_vitals();
        game
    }
}

//! Opening a world: the save read, the player where they left, the camp of a new world.

use super::{IntegratedServer, ServerConfig};
use crate::game::Game;
use crate::generation::GenerationWorkers;
use crate::loader::ColumnLoader;
use crate::persistence::Persistence;
use crate::rules::BlockRules;
use crate::save::{BlockNames, RegionStore};
use crate::start_camp;
use glam::DVec3;
use std::sync::Arc;
use strata_core::camp::StartCamp;
use strata_core::dimension::DimensionId;
use strata_protocol::{BiomeInfo, DayState, ServerConnection, ServerMessage};
use strata_worldgen::Generator;

impl IntegratedServer {
    pub(super) fn start(
        connection: ServerConnection,
        config: ServerConfig,
    ) -> std::io::Result<Self> {
        let mut persistence = Persistence::new(config.world, Arc::clone(&config.content));
        let generator = &config.generator;
        let spawn = *persistence.meta.spawn.get_or_insert_with(|| {
            let spawn = generator.spawn_point();
            tracing::info!(?spawn, "spawn point chosen");
            [
                f64::from(spawn.x) + 0.5,
                f64::from(spawn.y),
                f64::from(spawn.z) + 0.5,
            ]
        });
        let spawn = DVec3::from_array(spawn);
        let spawn_dimension = (persistence.meta.spawn_dimension)
            .get_or_insert_with(|| config.dimension.0.clone())
            .clone();
        let rules = BlockRules::new(&config.content);
        let camp = Self::lay_out_camp(&mut persistence, generator, &config.dimension, &rules);
        let wake = (camp.as_ref())
            .filter(|(_, plan, _)| !plan.blocks.is_empty())
            .map(|(_, plan, _)| plan.wake);
        let start = persistence.player_start(&config.dimension, || {
            wake.map_or(spawn, |w| {
                DVec3::new(f64::from(w.x) + 0.5, f64::from(w.y), f64::from(w.z) + 0.5)
            })
        });
        let meta = &persistence.meta;
        let mut game = Game::new(
            rules,
            meta.border,
            start.body,
            start.mode.unwrap_or(meta.mode),
        );
        crate::gamerules::apply(&mut game, meta);
        if meta.locked {
            game.lock();
        }
        game.set_spawn(spawn);
        game.set_spawn_dimension(spawn_dimension);
        game.set_biomes(
            biome_infos(&config.generator)
                .into_iter()
                .map(|b| b.id)
                .collect(),
        );
        game.set_known_recipes(start.recipes);
        game.restore_studies(start.studies);
        game.set_inventory(start.inventory);
        if let Some(vitals) = start.vitals {
            game.restore_vitals(vitals);
        }
        game.set_experience(
            game.player,
            strata_core::experience::Experience {
                points: start.experience,
            },
        );
        game.unknown_recipes = game.adopt_moved_recipes(start.unknown_recipes);
        game.give_back(start.grid);
        game.set_look(start.look);
        game.set_world_seed(meta.seed, &config.dimension);
        game.restore_boats(persistence.boats(&config.dimension), start.boat);
        game.restore_drops(persistence.drops(&config.dimension));
        game.restore_flights(persistence.arrows(&config.dimension));
        game.restore_orbs(persistence.orbs(&config.dimension));
        game.restore_dummies(persistence.dummies(&config.dimension));
        game.set_block_entities(persistence.block_entities(&config.dimension));
        game.set_bed(start.bed);
        game.set_camp(meta.camp.as_ref().map(start_camp::site));
        game.restore_journal(start.journal, start.marks);
        game.set_statistics(start.statistics);
        game.restore_progress(start.progress);
        game.restore_companions(start.companions);
        if let Some(death) = start.death {
            game.restore_death(death);
        }
        let names = Arc::new(BlockNames::new(&config.content.blocks));
        let mut store = match persistence.regions(&config.dimension) {
            Some(dir) => RegionStore::on_disk(dir, names),
            None => RegionStore::in_memory(names),
        };
        if let Some((camp, plan, columns)) = camp {
            start_camp::build(&plan, columns, &mut store);
            start_camp::welcome(&mut game, &camp, &plan);
        }
        if let (Some(body), Some(movement)) = (game.player_body(), game.movement()) {
            connection.send(ServerMessage::Welcome {
                dimension: config.dimension.clone(),
                body: Box::new(*body),
                movement: Box::new(movement),
                border: game.border,
                inventory: Box::new(game.inventory()),
                mode: game.mode(),
                look: game.look(),
                day: DayState {
                    time: meta.day_time,
                    flows: meta.day_cycle,
                    cycle: config.content.day_cycle(&config.dimension).def(),
                },
                biomes: biome_infos(&config.generator),
            });
            game.send_structure();
            for message in game.take_messages() {
                connection.send(message);
            }
        }
        let workers = GenerationWorkers::spawn(config.generation_threads, config.generator)?;
        game.set_view_distance(config.view_distance);
        let mut loader = ColumnLoader::new(workers, store);
        loader.mobs = persistence.mobs(&config.dimension);
        let server = Self {
            connection,
            loader,
            game,
            persistence,
            dimension: config.dimension,
            view_distance: config.view_distance,
            paused: false,
            tick: 0,
            leaving_icon: None,
            content: config.content,
        };
        server.send_day_time();
        Ok(server)
    }

    /// The starting camp of a new world, planned and recorded once (world option).
    fn lay_out_camp(
        persistence: &mut Persistence,
        generator: &Generator,
        dimension: &DimensionId,
        rules: &BlockRules,
    ) -> Option<(Arc<StartCamp>, start_camp::CampPlan, start_camp::Generated)> {
        let new_player = !persistence.has_player();
        if !start_camp::wanted(&persistence.meta, new_player) {
            return None;
        }
        let camp = rules.camp.clone()?;
        let meta = &mut persistence.meta;
        let (plan, columns) = start_camp::found(meta, generator, &camp, rules, &dimension.0)?;
        Some((camp, plan, columns))
    }
}

fn biome_infos(generator: &Generator) -> Vec<BiomeInfo> {
    let biomes = generator.content().biomes().iter();
    biomes
        .map(|biome| BiomeInfo {
            id: biome.id.clone(),
            tints: biome.tints,
        })
        .collect()
}

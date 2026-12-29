//! Saving a running world: modified columns, the player and the world description.
//! Errors are logged, never fatal: the game goes on and the next save tries again.

use crate::game::{BlockEntities, BlockEntity, Game};
use crate::loader::ColumnLoader;
use crate::save::{
    BlockEntitiesData, MobStore, PlayerData, SavedBlockEntity, SavedInventory, SavedVitals,
    WorldFolder, WorldMeta, back_up,
};
use glam::DVec3;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::Arc;
use strata_core::content::Content;
use strata_core::content::RecipeId;
use strata_core::coords::BlockPos;
use strata_core::dimension::DimensionId;
use strata_core::id::Identifier;
use strata_core::inventory::{HOTBAR, ItemStack, PlayerInventory};
use strata_core::physics::Body;

const MAX_ICON_BYTES: usize = 256 * 1024;

/// The world being played: where it is saved (`None` for a temporary world, e.g. a
/// benchmark) and how often.
pub struct WorldSettings {
    pub meta: WorldMeta,
    pub folder: Option<WorldFolder>,
    pub autosave_ticks: u64,
    /// Where copies of the world go before it is played, and how many are kept.
    pub backups: Option<(PathBuf, usize)>,
}

/// Where and how the player comes back.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayerStart {
    pub body: Body,
    pub look: [f32; 2],
    pub inventory: PlayerInventory,
    /// Index of the boat they sat in, among the saved boats.
    pub boat: Option<usize>,
    /// Recipes learnt that the packs still have.
    pub recipes: BTreeSet<RecipeId>,
    /// Recipes learnt that no pack has now (kept, to come back with their pack).
    pub unknown_recipes: Vec<Identifier>,
    /// What the crafting grid held, to give back.
    pub grid: Vec<ItemStack>,
    /// Health, needs and effects (`None`: full gauges).
    pub vitals: Option<SavedVitals>,
    /// Experience points.
    pub experience: u32,
    /// Saved on the death screen.
    pub death: Option<strata_protocol::DeathView>,
    /// The player's bed: its dimension and foot.
    pub bed: Option<(Identifier, BlockPos)>,
    pub statistics: strata_core::stats::Statistics,
    /// The player's own mode (`None`: the world's).
    pub mode: Option<strata_protocol::GameMode>,
    /// Items understood and uses counted, by identifier.
    pub studies: crate::save::SavedStudies,
    pub journal: Vec<Identifier>,
    pub marks: Vec<crate::save::SavedPlace>,
    pub progress: strata_core::advancement::SavedProgress,
    pub companions: Vec<(crate::save::SavedMob, crate::game::Absence)>,
}

pub struct Persistence {
    pub meta: WorldMeta,
    folder: Option<WorldFolder>,
    content: Arc<Content>,
    autosave_ticks: u64,
    since_save: u64,
}

impl Persistence {
    /// Makes the backup copy first (on the server thread, before anything is written).
    pub fn new(settings: WorldSettings, content: Arc<Content>) -> Self {
        if let (Some(folder), Some((dir, keep))) = (&settings.folder, &settings.backups) {
            let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
            if let Err(error) = back_up(folder, dir, &stamp, *keep) {
                tracing::warn!(%error, "backup failed; the world opens anyway");
            }
        }
        Self {
            meta: settings.meta,
            folder: settings.folder,
            content,
            autosave_ticks: settings.autosave_ticks,
            since_save: 0,
        }
    }

    /// Whether the world has a player saved (a new one starts at the spawn point).
    pub fn has_player(&self) -> bool {
        (self.folder.as_ref()).is_some_and(|folder| matches!(folder.read_player(), Ok(Some(_))))
    }

    /// Where the player starts: as saved, or standing on `spawn` the first time.
    pub fn player_start(
        &self,
        dimension: &DimensionId,
        spawn: impl FnOnce() -> DVec3,
    ) -> PlayerStart {
        let saved = self.folder.as_ref().and_then(|folder| {
            folder
                .read_player()
                .map_err(|error| tracing::error!(%error, "player data unreadable: new start"))
                .ok()
                .flatten()
        });
        let usable = |player: &PlayerData| {
            player.dimension == dimension.0
                && player.body.position.is_finite()
                && player.body.velocity.is_finite()
                && player.look.iter().all(|a| a.is_finite())
        };
        match saved.filter(usable) {
            Some(player) => PlayerStart {
                body: player.body,
                look: player.look,
                inventory: self.inventory_from(&player),
                boat: player.boat,
                recipes: player
                    .recipes
                    .iter()
                    .filter_map(|id| self.content.recipes.key(id))
                    .collect(),
                unknown_recipes: player
                    .recipes
                    .iter()
                    .filter(|id| self.content.recipes.key(id).is_none())
                    .cloned()
                    .collect(),
                grid: player
                    .inventory
                    .as_ref()
                    .map(|saved| saved.grid(&self.content.items))
                    .unwrap_or_default(),
                vitals: player.vitals,
                experience: player.experience,
                death: player.death,
                bed: player.respawn_bed.map(|bed| {
                    let [x, y, z] = bed.foot;
                    (bed.dimension, BlockPos::new(x, y, z))
                }),
                statistics: player.statistics,
                mode: player.mode,
                studies: player.studies,
                journal: player.journal,
                marks: player.marks,
                progress: player.progress,
                companions: player.companions,
            },
            None => PlayerStart {
                body: Body::at(spawn()),
                look: [0.0; 2],
                inventory: PlayerInventory::default(),
                boat: None,
                recipes: BTreeSet::new(),
                unknown_recipes: Vec::new(),
                grid: Vec::new(),
                vitals: None,
                experience: 0,
                death: None,
                bed: None,
                statistics: Default::default(),
                mode: None,
                studies: Default::default(),
                journal: Vec::new(),
                marks: Vec::new(),
                progress: Default::default(),
                companions: Vec::new(),
            },
        }
    }

    /// Container contents saved in `dimension`.
    pub fn block_entities(&self, dimension: &DimensionId) -> BlockEntities {
        let Some(folder) = &self.folder else {
            return BlockEntities::default();
        };
        let data = folder
            .read_block_entities(dimension)
            .unwrap_or_else(|error| {
                tracing::error!(%error, "container contents unreadable: none loaded");
                BlockEntitiesData::default()
            });
        let items = &self.content.items;
        data.entities
            .into_iter()
            .map(|saved| {
                let [x, y, z] = saved.pos;
                let mut entity = BlockEntity {
                    container: crate::save::load_slots(&saved.slots, items),
                    upgrades: crate::save::load_slots(&saved.upgrades, items),
                    data: saved.data.to_data(items),
                    furnace: saved.furnace,
                };
                migrate_furnace_modules(&mut entity);
                (BlockPos::new(x, y, z), entity)
            })
            .collect()
    }

    /// Folder of the modified columns of `dimension`, if the world is saved.
    pub fn regions(&self, dimension: &DimensionId) -> Option<std::path::PathBuf> {
        self.folder.as_ref().map(|folder| folder.regions(dimension))
    }

    /// The creatures of `dimension`, by column.
    pub fn mobs(&self, dimension: &DimensionId) -> MobStore {
        let folder = self.folder.as_ref();
        folder.map_or_else(MobStore::default, |folder| {
            MobStore::on_disk(folder.mobs(dimension))
        })
    }

    /// Counts a played tick; `true` when an autosave is due.
    pub fn count_tick(&mut self) -> bool {
        self.meta.play_ticks += 1;
        if self.meta.day_cycle {
            self.meta.day_time = self.meta.day_time.saturating_add(1);
        }
        self.since_save += 1;
        self.autosave_ticks > 0 && self.since_save >= self.autosave_ticks
    }

    pub fn save(
        &mut self,
        game: &Game,
        loader: &mut ColumnLoader,
        dimension: &DimensionId,
        icon: Option<&[u8]>,
    ) {
        self.since_save = 0;
        let Some(folder) = &self.folder else {
            return;
        };
        let started = std::time::Instant::now();
        self.meta.last_played = chrono::Utc::now().timestamp();
        self.meta.locked |= game.is_locked();
        self.meta.camp = game.camp().map(|camp| crate::save::SavedCamp {
            dimension: camp.dimension.clone(),
            tent: camp.tent.map(|t| [t.x, t.y, t.z]),
            wake: [camp.wake.x, camp.wake.y, camp.wake.z],
        });
        let mut results = vec![
            loader.save(),
            loader.mobs.flush(game.saved_mobs()),
            folder.write_meta(&self.meta),
        ];
        let (entities, seat) = self.entities_to_save(game);
        results.push(folder.write_entities(dimension, &entities));
        results.push(folder.write_block_entities(dimension, &self.block_entities_data(game)));
        if let Some(mut player) = self.player_data(game, dimension) {
            player.boat = seat;
            results.push(folder.write_player(&player));
        }
        if let Some(icon) = icon.filter(|png| is_small_png(png)) {
            results.push(folder.write_icon(icon));
        }
        for error in results.into_iter().filter_map(Result::err) {
            tracing::error!(%error, "save failed");
        }
        tracing::info!(world = %folder.id, ms = started.elapsed().as_millis(), "world saved");
    }

    fn player_data(&self, game: &Game, dimension: &DimensionId) -> Option<PlayerData> {
        let body = game.saved_body()?;
        let items = &self.content.items;
        Some(PlayerData {
            dimension: dimension.0.clone(),
            body,
            look: game.look(),
            inventory: Some(
                SavedInventory::from_inventory(&game.inventory(), items)
                    .with_grid(&game.grid_stacks(), items),
            ),
            hotbar: Vec::new(),
            selected: 0,
            boat: None,
            recipes: game
                .known_recipes()
                .into_iter()
                .filter_map(|recipe| self.content.recipes.identifier(recipe).cloned())
                .chain(game.unknown_recipes.iter().cloned())
                .collect(),
            vitals: game.saved_vitals(),
            experience: game.experience(game.player).points,
            death: game.death().cloned(),
            respawn_bed: game
                .respawn_bed()
                .map(|(dimension, pos)| crate::save::SavedBed {
                    dimension,
                    foot: [pos.x, pos.y, pos.z],
                }),
            statistics: game.statistics().clone(),
            mode: Some(game.mode()),
            studies: game.saved_studies(),
            journal: game.journal().to_vec(),
            marks: game.saved_marks(),
            progress: game.saved_progress(),
            companions: game.saved_companions(),
        })
    }

    fn block_entities_data(&self, game: &Game) -> BlockEntitiesData {
        let items = &self.content.items;
        let mut entities: Vec<SavedBlockEntity> = game
            .block_entities
            .iter()
            .filter(|(_, entity)| {
                !entity.container.is_empty()
                    || !entity.upgrades.is_empty()
                    || !entity.data.is_empty()
                    || entity.furnace.is_some()
            })
            .map(|(pos, entity)| SavedBlockEntity {
                pos: [pos.x, pos.y, pos.z],
                slots: crate::save::save_slots(&entity.container.slots, items),
                upgrades: crate::save::save_slots(&entity.upgrades.slots, items),
                data: crate::save::SavedData::from_data(&entity.data, items),
                furnace: entity.furnace.clone(),
            })
            .collect();
        entities.sort_by_key(|entity| entity.pos);
        BlockEntitiesData { entities }
    }

    /// The saved inventory; a world from before v0.3 gets its hotbar back, one of each
    /// item. Items that no longer exist (pack removed) leave an empty slot.
    fn inventory_from(&self, player: &PlayerData) -> PlayerInventory {
        let items = &self.content.items;
        if let Some(saved) = &player.inventory {
            return saved.to_inventory(items);
        }
        let mut inventory = PlayerInventory::default();
        let old = player.hotbar.iter().take(HOTBAR.end);
        for (slot, id) in inventory.slots.slots.iter_mut().zip(old) {
            let item = id.as_ref().and_then(|id| items.key(id));
            *slot = item.map(|item| ItemStack::new(item, 1, items));
        }
        inventory.selected = u8::try_from(player.selected.min(HOTBAR.end - 1)).unwrap_or(0);
        inventory
    }
}

/// World captures are tiny PNG files; anything else sent as one is ignored.
fn is_small_png(bytes: &[u8]) -> bool {
    bytes.len() <= MAX_ICON_BYTES && bytes.starts_with(b"\x89PNG\r\n\x1a\n")
}

mod entities;

#[cfg(test)]
#[path = "persistence_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "persistence_storage_tests.rs"]
mod storage_tests;

#[cfg(test)]
#[path = "persistence_furniture_tests.rs"]
mod furniture_tests;

#[cfg(test)]
#[path = "persistence_death_tests.rs"]
mod death_tests;

#[cfg(test)]
#[path = "persistence_gear_tests.rs"]
mod gear_tests;

#[cfg(test)]
#[path = "persistence_bag_tests.rs"]
mod bag_tests;

#[cfg(test)]
#[path = "persistence_vitals_tests.rs"]
mod vitals_tests;

#[cfg(test)]
#[path = "persistence_modes_tests.rs"]
mod modes_tests;

#[cfg(test)]
#[path = "persistence_utility_tests.rs"]
mod utility_tests;

/// A furnace saved before upgrade slots had their own place kept its modules after its
/// input, fuel and output: they move to its upgrade slots.
fn migrate_furnace_modules(entity: &mut BlockEntity) {
    let modules = strata_core::cooking::FURNACE_MODULES;
    if entity.furnace.is_some()
        && entity.upgrades.slots.is_empty()
        && entity.container.len() > modules
    {
        entity.upgrades.slots = entity.container.slots.split_off(modules);
    }
}

#[cfg(test)]
#[path = "persistence_camp_tests.rs"]
mod camp_tests;

#[cfg(test)]
#[path = "persistence_progress_tests.rs"]
mod progress_tests;

#[cfg(test)]
#[path = "persistence_mobs_tests.rs"]
mod mobs_tests;

//! Game content loaded from packs: blocks, items, textures, translations and cinematics.

mod adventure;
mod attached;
mod bed;
mod block;
mod block_load;
mod block_queries;
mod block_textures;
mod container;
mod cracks;
mod describe;
mod dye;
mod entity;
mod facing;
mod fire;
mod fluid;
mod form;
mod grip;
mod hardening;
mod hit_box;
mod item;
mod keys;
mod liquid;
mod loot;
mod particle;
mod placement;
mod png_file;
mod registry;
mod skins;
mod tags;
mod textures;
mod tint;
mod tool;
mod turned;
mod utility_block;
mod worked;
mod worn_look;

pub use crate::cooking::FurnaceDef;
pub use adventure::{ADVENTURE_BREAKABLE, ADVENTURE_PLACEABLE, AdventureRights};
pub use attached::{AttachedSides, Attachment};
pub use bed::{BedHalf, BedPart, Beds};
pub use block::{
    Axis, Block, BlockDef, BlockTextures, Face, LitDef, MAX_OVERHANG, Orientation, Placement,
    RenderKind,
};
pub use container::{ContainerDef, StationDef};
pub use cracks::{CracksDef, MAX_CRACK_STAGES};
pub(crate) use dye::MAX_LISTED;
pub use dye::{Dye, Dyes, Paint, PaintDef};
pub use entity::{DroppedItemDef, DummyDef, EntityDef, EntityType, ModelBox, XpOrbDef};
pub use facing::{FRONTS, Facing};
pub use fire::{FireDef, Flammability, MAX_FIRE_AGE};
pub use fluid::{
    Fluid, FluidDef, FluidLevel, FluidState, Hardening, HardeningDef, MAX_SLOPE_SEARCH, MAX_SPREAD,
};
pub use form::{
    CHAIR_SEAT, Corner, DoorState, Form, FormKind, GateState, Half, MAX_SIDE, PaintingPart,
    SITTING_EYES, SignState, StairsState, TrapdoorState, WallState,
};
pub(crate) use form::{painting_size, painting_textures};
pub use grip::{Grip, GripDef, GripFamily, Grips, HoldDef};
pub use hit_box::{HitBox, HitShape, Support};
pub use item::{
    BookDef, BookKind, EquipSlot, Instrument, Item, ItemAction, ItemActionDef, ItemDef, ItemKind,
    ItemUtility, UtilityDef,
};
pub use liquid::{LiquidMotion, LiquidView, SurfaceAnimation, surface_sixteenths};
pub use loot::{
    EntryDef, LootCondition, LootContext, LootDrop, LootEntry, LootPool, LootTable, LootTableDef,
    LootXp, PoolDef,
};
pub use particle::{
    BlockParticles, BreakingDef, ImpactDef, MAX_BURST, Particle, ParticleDef, ParticleRole,
    ParticleTriggersDef, Particles,
};
pub use png_file::{ACCEPTED_SIZES, missing_texture};
pub use registry::{
    BlockId, EntityTypeId, ItemId, ParticleId, RecipeId, Registry, RegistryId, RigId, SkinId,
    SoundId, TextureId,
};
pub use tags::{ItemTags, TagDef};
pub use textures::{MAX_LAYERS, TextureLayout, TextureLibrary, missing_id, position_hash};
pub use tint::{BiomeTints, BlockTint, Tint, TintFaces, TintKind, UNTINTED_ALPHA};
pub use tool::{BlockTool, TICKS_PER_SECOND, ToolDef, crack_progress, crack_stage};
pub use utility_block::{SleepingSpot, Unroll, UnrollPart, Unrolled};
pub use worked::{Worked, WorkedDef};
pub use worn_look::{WornLayer, WornLookDef, WornLooks};

use crate::audio::{self, Sounds};
use crate::cinematic::{self, Cinematic};
use crate::cooking::{self, Cooking};
use crate::crafting::{self, Benches, Recipes};
use crate::dimension::DimensionId;
use crate::gear::Gear;
use crate::id::Identifier;
use crate::lang::Translations;
use crate::pack::{PackError, PackSet};
use crate::rig::Rig;
use crate::sky::{self, DayCycle, Sky};
use crate::storage::{Storage, load_storage};
use crate::texture::RgbaImage;
use crate::upgrade::{Upgrades, load_upgrades};
use crate::worn::{Worn, bound_worn_effects, load_worn};
use block_load::{BlockRefs, Presented, load_blocks};
use std::collections::BTreeMap;

/// Everything the game knows about, built once from the active packs.
#[derive(Debug)]
pub struct Content {
    pub blocks: Registry<BlockId, Block>,
    pub items: Registry<ItemId, Item>,
    pub entities: Registry<EntityTypeId, EntityType>,
    /// Liquids by source block.
    pub fluids: BTreeMap<BlockId, Fluid>,
    pub textures: TextureLibrary,
    /// Textures of the articulated models, each of its own size (`skins/`).
    pub skins: Registry<SkinId, RgbaImage>,
    /// Articulated models and how they move (`rigs/`, `animations/`).
    pub rigs: Registry<RigId, Rig>,
    /// How things are held (`grips/`).
    pub grips: Grips,
    /// What worn items look like (`worn_looks/`).
    pub worn_looks: WornLooks,
    pub translations: Translations,
    pub cinematics: BTreeMap<Identifier, Cinematic>,
    /// Day cycles and skies by dimension.
    pub days: BTreeMap<Identifier, DayCycle>,
    pub skies: BTreeMap<Identifier, Sky>,
    pub particles: Registry<ParticleId, Particle>,
    pub sounds: Sounds,
    /// What broken blocks give, by table identifier.
    pub loot_tables: BTreeMap<Identifier, LootTable>,
    /// Texture of each crack stage over a block being broken (`cracks.ron`).
    pub crack_stages: Vec<TextureId>,
    /// Named groups of items (« any planks »).
    pub tags: ItemTags,
    pub recipes: Recipes,
    /// Furnaces (fuels, cooking recipes, tiers) and the stonecutter.
    pub cooking: Cooking,
    /// Tool tiers and armour weights.
    pub gear: Gear,
    /// Upgrades put in items at the anvil, and the repair rules.
    pub upgrades: Upgrades,
    /// Sets and the movement abilities equipment gives.
    pub worn: Worn,
    /// Chest and barrel tiers, compression recipes.
    pub storage: Storage,
    /// Backpacks and pouches.
    pub bags: crate::bag::Bags,
    /// Recipes of the benches (jeweller…).
    pub benches: Benches,
    /// Health, needs, damage, status effects, food and drinks.
    pub survival: crate::survival::Survival,
    /// The level curve and the orbs of experience (`experience.ron`).
    pub experience: crate::experience::ExperienceRules,
    /// Item tooltips by language, see `item_tooltip`.
    pub tooltips: describe::TooltipCache,
    /// The two halves of each bed (`beds/`).
    pub beds: Beds,
    /// The statistics shown (`statistics/`).
    pub statistics: crate::stats::StatisticDefs,
    /// Uses before an item is understood, recipe pages, what study destroys.
    pub knowledge: crate::knowledge::KnowledgeRules,
    /// Signers and the messages found in notes and the journal.
    pub messages: crate::messages::Messages,
    /// The camp new survival worlds start in (`start_camp.ron`).
    pub camp: Option<crate::camp::StartCamp>,
    /// What a player of each stage carries (`loadouts/`).
    pub loadouts: BTreeMap<Identifier, crate::loadout::Loadout>,
    /// The progress tree (`advancements/`, `advancement_tabs/`).
    pub advancements: crate::advancement::Advancements,
    /// Every dye, and the one each item is.
    pub dyes: Dyes,
    pub dye_items: BTreeMap<ItemId, Identifier>,
    pub banners: crate::banner::Banners,
    /// What building blocks are made of (`block_families/`).
    pub families: crate::families::Families,
}

/// The benches blocks open.
fn bench_stations(blocks: &Registry<BlockId, Block>) -> std::collections::BTreeSet<Identifier> {
    (blocks.iter())
        .filter_map(|(_, _, block)| match &block.station {
            Some(StationDef::Bench(bench)) => Some(bench.clone()),
            _ => None,
        })
        .collect()
}

/// Identifier of the empty block, always `BlockId::AIR`.
pub fn air_id() -> Identifier {
    Identifier::builtin("strata", "air")
}

impl Content {
    /// `packs` define content; `resource_packs` may only restyle it (textures, palette,
    /// translations). Errors are collected, never fatal: broken entries are skipped or
    /// shown with the "missing" texture.
    pub fn load(packs: &PackSet, resource_packs: &PackSet) -> (Self, Vec<PackError>) {
        let mut errors = Vec::new();
        let presentation = PackSet::joined(packs, resource_packs);
        let dyes = Dyes::load(packs, &mut errors);
        let (block_defs, mut generated) = crate::families::load_families(packs, &dyes, &mut errors);
        let painted = std::mem::take(&mut generated.textures);
        let palette = textures::load_palette(&presentation, &mut errors);
        let textures = TextureLibrary::load(&presentation, &palette, painted, &mut errors);
        let particles = particle::load_particles(&presentation, &textures, &mut errors);
        let sounds = audio::load_sounds(&presentation, &mut errors);
        let presented = Presented {
            textures: &textures,
            particles: &particles,
            sounds: &sounds,
            dyes: &dyes,
        };
        let mut refs = BlockRefs::default();
        let (mut blocks, fluids) = load_blocks(block_defs, &presented, &mut refs, &mut errors);
        let skins = skins::load_skins(&presentation, &palette, &mut errors);
        let rigs = crate::rig::load_rigs(&presentation, &skins, &mut errors);
        let entities = entity::load_entities(packs, &textures, &rigs, &mut errors);
        let gear = Gear::load(packs, &mut errors);
        let known = item::Known {
            blocks: &blocks,
            entities: &entities,
            gear: &gear,
            dyes: &dyes,
        };
        let mut items = item::load_items(packs, &known, &textures, &mut errors);
        let grips = Grips::load(&presentation, &items, &mut errors);
        let models = worn_look::Models {
            items: &items,
            rigs: &rigs,
            skins: &skins,
        };
        let worn_looks = WornLooks::load(&presentation, &models, &mut errors);
        let dye_items = dyes.by_item(&items, &mut errors);
        let loot_tables = loot::load_loot_tables(packs, &items, &mut errors);
        let tags = tags::load_tags(packs, &items, &generated, &mut errors);
        let names = crafting::Names {
            items: &items,
            tags: &tags,
        };
        let made = std::mem::take(&mut generated.recipes);
        let recipes = Recipes::new(crafting::load_recipes(packs, &names, made, &mut errors));
        let benches = crafting::load_benches(packs, &names, &bench_stations(&blocks), &mut errors);
        let cooking = {
            let made = (generated.cookings, generated.cuttings);
            cooking::load_cooking(packs, &names, &blocks, made, &mut errors)
        };
        let upgrades = load_upgrades(packs, &names, &gear.slot_families, &mut errors);
        let storage_context = (&cooking, &gear.slot_families);
        let storage = load_storage(packs, &items, &mut blocks, storage_context, &mut errors);
        let bags = crate::bag::load_bags(&items, &blocks, &tags, &storage, &mut errors);
        bound_worn_effects(&mut items, &upgrades.stats, &mut errors);
        let worn = load_worn(packs, &items, &upgrades.stats, &mut errors);
        let survival_known = crate::survival::Known {
            items: &items,
            blocks: &blocks,
            stats: &upgrades.stats,
            tags: &tags,
        };
        let survival = crate::survival::load_survival(packs, &survival_known, &mut errors);
        let experience = crate::experience::load_experience(packs, &mut errors);
        let beds = bed::load_beds(packs, &blocks, &mut errors);
        let statistics = crate::stats::StatisticDefs::load(packs, &mut errors);
        let knowledge_sources = crate::knowledge::KnowledgeSources {
            items: &items,
            tags: &tags,
            recipes: &recipes,
        };
        let knowledge = crate::knowledge::load_knowledge(packs, &knowledge_sources, &mut errors);
        let messages = crate::messages::load_messages(packs, &items, &mut errors);
        let camp_sources = crate::camp::CampSources {
            blocks: &blocks,
            items: &items,
            messages: &messages,
        };
        let camp = crate::camp::load_camp(packs, &camp_sources, &mut errors);
        let loadouts = crate::loadout::load_loadouts(packs, &items, &mut errors);
        let advancement_sources = crate::advancement::AdvancementSources {
            items: &items,
            tags: &tags,
            recipes: &recipes,
            entities: &entities,
            statistics: &statistics,
            blocks: &blocks,
            messages: &messages,
            biomes: crate::advancement::pack_names(packs, "biomes"),
            dimensions: crate::advancement::pack_names(packs, "dimensions"),
        };
        let advancements =
            crate::advancement::load_advancements(packs, &advancement_sources, &mut errors);
        loot::check_loot_names(&refs.loot, &loot_tables, &mut errors);
        hardening::resolve(&mut blocks, refs.hardens, &mut errors);
        worked::resolve_worked(&mut blocks, refs.worked, &items, &mut errors);
        utility_block::resolve_unrolls(&mut blocks, refs.unrolls, &mut errors);
        let mut translations = Translations::load(&presentation, &mut errors);
        generated.families.name_blocks(&mut translations);
        let crack_stages = cracks::load_cracks(&presentation, &textures, &mut errors);
        let cinematics = cinematic::load(packs, &mut errors);
        let days = sky::load_days(packs, &mut errors);
        let skies = sky::load_skies(&presentation, &textures, &mut errors);
        let banners = crate::banner::Banners::load(packs, &textures, &mut errors);
        let mut content = Self {
            blocks,
            items,
            entities,
            fluids,
            textures,
            skins,
            rigs,
            grips,
            worn_looks,
            translations,
            cinematics,
            days,
            skies,
            particles: particles.registry,
            sounds,
            loot_tables,
            crack_stages,
            tags,
            recipes,
            cooking,
            gear,
            upgrades,
            worn,
            storage,
            bags,
            benches,
            survival,
            experience,
            tooltips: Default::default(),
            beds,
            statistics,
            knowledge,
            messages,
            camp,
            loadouts,
            advancements,
            dyes,
            dye_items,
            banners: Default::default(),
            families: generated.families,
        };
        content.banners = banners.with_items(&content);
        content.cache_tooltips();
        (content, errors)
    }

    /// Translated name of an item (a block's item has the block's name).
    pub fn item_name(&self, item: ItemId, language: &str) -> String {
        let Some(id) = self.items.identifier(item) else {
            return String::new();
        };
        let kind = match self.items.get(item).map(|i| i.kind) {
            Some(ItemKind::Block(_)) => "block",
            _ => "item",
        };
        self.translations.text(language, &id.translation_key(kind))
    }

    /// What breaking `block` rolls: its table, or the block itself.
    pub fn block_loot(&self, block: BlockId) -> Option<&LootTable> {
        let name = self.blocks.get(block)?.loot.as_ref()?;
        self.loot_tables.get(name)
    }

    /// Tool kinds named by blocks, items and loot tables (each has a translated name).
    pub fn tool_kinds(&self) -> Vec<&Identifier> {
        let blocks = self.blocks.iter().filter_map(|(_, _, b)| b.tool.as_ref());
        let items = self.items.iter().filter_map(|(_, _, i)| i.tool.as_ref());
        let mut kinds: Vec<&Identifier> = blocks
            .map(|tool| &tool.kind)
            .chain(items.flat_map(|tool| &tool.kinds))
            .chain(self.loot_tables.values().flat_map(LootTable::tool_kinds))
            .collect();
        kinds.sort();
        kinds.dedup();
        kinds
    }

    /// The day cycle of `dimension` (the default one if its pack defines none).
    pub fn day_cycle(&self, dimension: &DimensionId) -> DayCycle {
        self.days.get(&dimension.0).copied().unwrap_or_default()
    }

    pub fn sky(&self, dimension: &DimensionId) -> Sky {
        self.skies
            .get(&dimension.0)
            .cloned()
            .unwrap_or_else(Sky::fallback)
    }

    /// What a flower pot takes (tag `strata:potted_plants`).
    pub fn potted_plants(&self) -> &[ItemId] {
        let tag = Identifier::builtin("strata", "potted_plants");
        self.tags.get(&tag).unwrap_or_default()
    }

    /// Identifier naming `block` in the interface: lying logs are called like upright ones.
    pub fn block_name(&self, block: BlockId) -> Option<&Identifier> {
        let family = self.blocks.get(block)?.family(block);
        self.blocks.identifier(family)
    }
}

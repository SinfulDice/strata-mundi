//! Game content loaded from packs: blocks, items, textures, translations and cinematics.

mod adventure;
mod attached;
mod bed;
mod block;
mod block_load;
mod block_queries;
mod block_textures;
mod bow;
mod catalogue;
mod container;
mod cracks;
mod describe;
mod dye;
mod dyeing;
mod entity;
mod entity_head;
mod entity_loose;
mod entity_model;
mod equip_slot;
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
mod loot_load;
mod mob;
mod mob_path;
mod particle;
mod placement;
mod png_file;
mod projectile;
mod queries;
mod registry;
mod sign;
mod skin_maker;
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
pub use bow::{Ammo, AmmoDef, Bow, BowDef};
pub use catalogue::Content;
pub use container::{ContainerDef, StationDef};
pub use cracks::{CracksDef, MAX_CRACK_STAGES};
pub(crate) use dye::MAX_LISTED;
pub use dye::{Dye, Dyes, Paint, PaintDef, dye_factors};
pub use dyeing::{DyedIcons, DyedItems, DyeingDef};
pub use entity::{DroppedItemDef, DummyDef, EntityDef, EntityType, ModelBox, XpOrbDef};
pub use equip_slot::EquipSlot;
pub use facing::{FRONTS, Facing};
pub use fire::{FireDef, Flammability, MAX_FIRE_AGE};
pub use fluid::{
    Fluid, FluidDef, FluidLevel, FluidState, Hardening, HardeningDef, MAX_SLOPE_SEARCH, MAX_SPREAD,
};
pub use form::{
    CHAIR_SEAT, Corner, DoorState, Form, FormKind, GateState, Half, HeadState, MAX_SIDE,
    PaintingPart, SignState, StairsState, TrapdoorState, WallState,
};
pub(crate) use form::{painting_size, painting_textures};
pub use grip::{Grip, GripDef, GripFamily, Grips, HoldDef};
pub use hit_box::{HitBox, HitShape, Support};
pub use item::{
    BookDef, BookKind, Instrument, Item, ItemAction, ItemActionDef, ItemDef, ItemKind, ItemUtility,
    UtilityDef,
};
pub use liquid::{LiquidMotion, LiquidView, SurfaceAnimation, surface_sixteenths};
pub use loot::{
    EntryDef, LootCondition, LootContext, LootDrop, LootEntry, LootPool, LootTable, LootTableDef,
    LootXp, PoolDef,
};
pub use mob::{Breathes, Bursts, MobDef, Movement};
pub use mob_path::{Climbs, PathDef};
pub use particle::{
    BlockParticles, BreakingDef, ImpactDef, MAX_BURST, Particle, ParticleDef, ParticleRole,
    ParticleTriggersDef, Particles,
};
pub use png_file::{ACCEPTED_SIZES, decode_png, missing_texture, png_size};
pub use projectile::ProjectileDef;
pub use queries::air_id;
pub use registry::{
    BlockId, EntityTypeId, ItemId, ParticleId, RecipeId, Registry, RegistryId, RigId, SkinId,
    SoundId, TextureId,
};
pub use sign::{EntityAction, Sign, SignDef, Signs};
pub use skin_maker::{
    PLAYER_SKIN_SIZE, SkinArea, SkinColorDef, SkinDesign, SkinMaker, SkinPart, SkinPartDef,
    SkinPartKind,
};
pub use tags::{ItemTags, TagDef};
pub use textures::{MAX_LAYERS, TextureLayout, TextureLibrary, missing_id, position_hash};
pub use tint::{BiomeTints, BlockTint, Tint, TintFaces, TintKind, UNTINTED_ALPHA};
pub use tool::{BlockTool, TICKS_PER_SECOND, ToolDef, crack_progress, crack_stage};
pub use utility_block::{SleepingSpot, Unroll, UnrollPart, Unrolled};
pub use worked::{Worked, WorkedDef};
pub use worn_look::{SeenItem, WornLayer, WornLookDef, WornLooks};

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

impl Content {
    /// `packs` define content; `resource_packs` may only restyle it (textures, palette,
    /// translations). Errors are collected, never fatal: broken entries are skipped or
    /// shown with the "missing" texture.
    pub fn load(packs: &PackSet, resource_packs: &PackSet) -> (Self, Vec<PackError>) {
        let mut errors = Vec::new();
        let presentation = PackSet::joined(packs, resource_packs);
        let dyes = Dyes::load(packs, &mut errors);
        let palette = textures::load_palette(&presentation, &mut errors);
        let (mut skins, skin_sources) = skins::load_skins(&presentation, &palette, &mut errors);
        let mut rigs = crate::rig::load_rigs(&presentation, &skins, &mut errors);
        let entity_defs = packs.layered::<EntityDef>("entities", &mut errors);
        let head_models = (&mut rigs, &skins);
        let made = crate::heads::make_heads(packs, &entity_defs, head_models, &mut errors);
        let (block_defs, mut generated) =
            crate::families::load_families(packs, &dyes, made.blocks, &mut errors);
        let mut painted = std::mem::take(&mut generated.textures);
        painted.extend(made.textures);
        let (textures, icon_sources) =
            TextureLibrary::load(&presentation, &palette, painted, &mut errors);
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
        let skin_maker = SkinMaker::load(&presentation, &palette, &mut errors);
        let entities = entity::load_entities(
            (packs, entity_defs),
            &presented,
            (&rigs, &blocks),
            &mut refs.loot,
            &mut errors,
        );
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
        let mut worn_looks = WornLooks::load(&presentation, &models, &mut errors);
        let pictures = dyeing::Pictures {
            items: &items,
            rigs: &rigs,
            textures: &textures,
            icons: &icon_sources,
            skins: &skin_sources,
            palette: &palette,
        };
        let dyed_icons =
            dyeing::load_dyeing(packs, &pictures, (&mut skins, &mut worn_looks), &mut errors);
        let dye_items = dyes.by_item(&items, &mut errors);
        let loot_tables = loot_load::load_loot_tables(packs, &items, &mut errors);
        let heads = made.heads.resolve(&mut items, &entities, &rigs);
        heads.tag(&items, &mut generated.tags);
        let tags = tags::load_tags(packs, &items, &generated, &mut errors);
        bow::check_bows(&items, (&tags, &sounds), &mut errors);
        let names = crafting::Names {
            items: &items,
            tags: &tags,
        };
        let made = std::mem::take(&mut generated.recipes);
        let recipes = Recipes::new(crafting::load_recipes(packs, &names, made, &mut errors));
        let livestock_sources = crate::livestock::LivestockSources {
            entities: &entities,
            rigs: &rigs,
            skins: &skins,
            names: &names,
            dyes: &dyes,
            recipes: &recipes,
        };
        let livestock = crate::livestock::load_livestock(packs, &livestock_sources, &mut errors);
        let leashes = crate::leash::load_leashes(packs, (&names, &blocks), &textures, &mut errors);
        let models = (|rig: &_| rigs.key(rig), |skin: &_| skins.key(skin));
        let upgrades = load_upgrades(packs, &names, &gear.slot_families, &mut errors);
        let known = (&names, &upgrades.stats);
        let harnesses = crate::harness::load_harnesses(packs, known, models, &mut errors);
        let regrowths = crate::regrowth::load_regrowths(packs, &blocks, &mut errors);
        let benches = crafting::load_benches(
            packs,
            &names,
            &queries::bench_stations(&blocks),
            &mut errors,
        );
        let cooking = {
            let made = (generated.cookings, generated.cuttings);
            cooking::load_cooking(packs, &names, &blocks, made, &mut errors)
        };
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
        let perception = crate::mind::load_perception(packs, &mut errors);
        let companions = crate::companion::load_companions(packs, &mut errors);
        let spawn_sources = crate::spawning::SpawnSources {
            blocks: &blocks,
            entities: &entities,
            items: &items,
            biomes: crate::advancement::pack_names(packs, "biomes"),
            dimensions: crate::advancement::pack_names(packs, "dimensions"),
        };
        let spawning = crate::spawning::load_spawning(packs, &spawn_sources, &mut errors);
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
        loot_load::check_loot_names(&refs.loot, &loot_tables, &mut errors);
        hardening::resolve(&mut blocks, refs.hardens, &mut errors);
        worked::resolve_worked(&mut blocks, refs.worked, &items, &mut errors);
        utility_block::resolve_unrolls(&mut blocks, refs.unrolls, &mut errors);
        let mut translations = Translations::load(&presentation, &mut errors);
        generated.families.name_blocks(&mut translations);
        heads.name_blocks(&entities, &items, &mut translations);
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
            skin_maker,
            rigs,
            grips,
            worn_looks,
            dyed_icons,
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
            perception,
            spawning,
            livestock,
            companions,
            leashes,
            harnesses,
            heads,
            regrowths,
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
}

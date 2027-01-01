//! What the packs define, all together.

use super::*;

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
    /// What the skin editor offers (`skin_parts/`, `skin_colors/`).
    pub skin_maker: SkinMaker,
    /// Articulated models and how they move (`rigs/`, `animations/`).
    pub rigs: Registry<RigId, Rig>,
    /// How things are held (`grips/`).
    pub grips: Grips,
    /// What worn items look like (`worn_looks/`).
    pub worn_looks: WornLooks,
    /// The equipment that takes a dye, and what of its icon does (`dyeing/`).
    pub dyed_icons: DyedIcons,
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
    /// What every creature sees and hears (`perception.ron`).
    pub perception: crate::mind::Perception,
    /// Which creatures appear, where and how many (`creature_spawns/`).
    pub spawning: crate::spawning::Spawning,
    /// The creatures one raises (`livestock/`), and the blocks that come back (`regrowth/`).
    pub livestock: crate::livestock::Herds,
    /// The head of every species.
    pub heads: crate::heads::Heads,
    /// What every tamed creature that goes along follows (`companions.ron`).
    pub companions: crate::companion::CompanionRules,
    /// By item.
    pub leashes: crate::leash::Leashes,
    /// What mounts wear (`harnesses/`).
    pub harnesses: crate::harness::Harnesses,
    pub regrowths: crate::regrowth::Regrowths,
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

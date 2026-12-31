pub mod husbandry;
mod items;
mod kits;
mod tables;

use crate::mining_rules::MiningRules;
use std::sync::Arc;
use strata_core::bag::Bags;
use strata_core::content::{
    BlockId, ContainerDef, Content, EntityType, EntityTypeId, Facing, Form, FurnaceDef, Item,
    ItemAction, ItemId, MobDef, Registry, StationDef, XpOrbDef,
};
use strata_core::cooking::Cooking;
use strata_core::crafting::{Benches, Recipes};
use strata_core::id::Identifier;
use strata_core::light::LightTable;
use strata_core::path::PathBlocks;
use strata_core::physics::{Climb, LiquidCell};
use strata_core::shape::Shape;
use strata_core::storage::{SlotLayout, Storage};
use strata_core::survival::Survival;
use strata_core::updates::UpdateRules;
use strata_core::upgrade::Upgrades;
use strata_core::worn::Worn;
use tables::{block_items, xp_orb_entity};

/// What the server needs to know about blocks, items and entity types to judge
/// collisions and player actions.
#[derive(Debug, Clone)]
pub struct BlockRules {
    /// What each block stops bodies with.
    shapes: Vec<Shape>,
    /// What each block hides from the eyes of creatures.
    screens: Vec<Shape>,
    forms: Vec<Option<Form>>,
    /// How blocks give and stop light.
    pub lights: Arc<LightTable>,
    pub perception: strata_core::mind::Perception,
    pub husbandry: Arc<husbandry::Husbandry>,
    /// Which creatures appear, where and how many.
    pub spawning: Arc<strata_core::spawning::Spawning>,
    pub companions: strata_core::companion::CompanionRules,
    placeable: Vec<bool>,
    breakable: Vec<bool>,
    replaceable: Vec<bool>,
    containers: Vec<Option<ContainerDef>>,
    layouts: Vec<Option<SlotLayout>>,
    stations: Vec<Option<StationDef>>,
    facings: Vec<Option<Facing>>,
    furnaces: Vec<Option<FurnaceDef>>,
    items: Arc<Registry<ItemId, Item>>,
    /// The item of each block (what breaking it gives back).
    block_items: Vec<Option<ItemId>>,
    liquids: Vec<Option<LiquidCell>>,
    climbs: Vec<Option<Climb>>,
    unrolls: Vec<Option<strata_core::content::Unrolled>>,
    sleeping_spots: Vec<Option<strata_core::content::SleepingSpot>>,
    slipperiness: Vec<f32>,
    pub entities: Arc<Registry<EntityTypeId, EntityType>>,
    /// The species some mind listens to.
    heard: Arc<std::collections::BTreeSet<EntityTypeId>>,
    updates: Arc<UpdateRules>,
    paths: Arc<PathBlocks>,
    /// Break times and loot.
    pub mining: Arc<MiningRules>,
    pub recipes: Arc<Recipes>,
    /// Fuels, cooking and cutting recipes, furnace tiers.
    pub cooking: Arc<Cooking>,
    /// Anvil upgrades and repairs.
    pub upgrades: Arc<Upgrades>,
    /// Sets and the abilities equipment gives.
    pub worn: Arc<Worn>,
    /// Recipes of the benches (jeweller…).
    pub benches: Arc<Benches>,
    /// Chest and barrel tiers, compression recipes.
    pub storage: Arc<Storage>,
    /// Backpacks and pouches.
    pub bags: Arc<Bags>,
    /// What each bow shoots.
    pub quivers: Arc<std::collections::BTreeMap<ItemId, Vec<ItemId>>>,
    /// Health, needs, damage, effects, food and drinks.
    pub survival: Arc<Survival>,
    /// The level curve and the orbs.
    pub experience: Arc<strata_core::experience::ExperienceRules>,
    /// Uses before an item is understood, recipe pages, what study destroys.
    pub knowledge: Arc<strata_core::knowledge::KnowledgeRules>,
    xp_orb: Option<(EntityTypeId, XpOrbDef)>,
    /// The two halves of each bed.
    pub beds: Arc<strata_core::content::Beds>,
    gravestone: Option<BlockId>,
    /// What a flower pot takes.
    pub potted: Arc<[ItemId]>,
    /// Every picture a painting may take, the smallest first.
    pub paintings: Arc<[Form]>,
    /// Banner patterns and dyes.
    pub banners: Arc<strata_core::banner::Banners>,
    /// What adventure mode lets a player break and place.
    pub adventure: Arc<strata_core::content::AdventureRights>,
    /// The name of each block's family (statistics).
    block_names: Arc<Vec<Option<strata_core::id::Identifier>>>,
    /// Signers and messages of the notes and the journal.
    pub messages: Arc<strata_core::messages::Messages>,
    /// The starting camp (`start_camp.ron`).
    pub camp: Option<Arc<strata_core::camp::StartCamp>>,
    /// The progress tree.
    pub advancements: Arc<strata_core::advancement::Advancements>,
}

impl BlockRules {
    pub fn new(content: &Content) -> Self {
        Self {
            quivers: Arc::new(content.quivers()),
            shapes: content.barriers(),
            screens: content.screens(),
            lights: Arc::new(LightTable::new(content.blocks.iter().map(|(_, _, b)| b))),
            perception: content.perception,
            husbandry: Arc::new(husbandry::Husbandry::new(content)),
            spawning: Arc::new(content.spawning.clone()),
            companions: content.companions,
            forms: content.blocks.iter().map(|(_, _, b)| b.form).collect(),
            placeable: content
                .blocks
                .iter()
                .map(|(id, _, block)| block.has_item && id != BlockId::AIR)
                .collect(),
            breakable: content
                .blocks
                .iter()
                .map(|(_, _, block)| block.hardness >= 0.0)
                .collect(),
            items: Arc::new(content.items.clone()),
            paintings: tables::paintings(content),
            banners: Arc::new(content.banners.clone()),
            block_items: block_items(content),
            liquids: content.liquids(),
            climbs: content.climbs(),
            unrolls: content.blocks.iter().map(|(_, _, b)| b.unrolls).collect(),
            sleeping_spots: (content.blocks.iter())
                .map(|(_, _, b)| b.sleeping_spot)
                .collect(),
            slipperiness: content
                .blocks
                .iter()
                .map(|(_, _, block)| block.slipperiness)
                .collect(),
            entities: Arc::new(content.entities.clone()),
            heard: Arc::new(tables::heard(content)),
            replaceable: content
                .blocks
                .iter()
                .map(|(_, _, block)| block.replaceable)
                .collect(),
            containers: content
                .blocks
                .iter()
                .map(|(_, _, block)| block.container.clone())
                .collect(),
            layouts: content
                .blocks
                .iter()
                .map(|(id, _, _)| content.slot_layout(id))
                .collect(),
            stations: content
                .blocks
                .iter()
                .map(|(_, _, block)| block.station.clone())
                .collect(),
            facings: content.blocks.iter().map(|(_, _, b)| b.facing).collect(),
            furnaces: content
                .blocks
                .iter()
                .map(|(_, _, b)| b.furnace.clone())
                .collect(),
            recipes: Arc::new(content.recipes.clone()),
            cooking: Arc::new(content.cooking.clone()),
            upgrades: Arc::new(content.upgrades.clone()),
            worn: Arc::new(content.worn.clone()),
            benches: Arc::new(content.benches.clone()),
            storage: Arc::new(content.storage.clone()),
            bags: Arc::new(content.bags.clone()),
            survival: Arc::new(content.survival.clone()),
            experience: Arc::new(content.experience.clone()),
            knowledge: Arc::new(content.knowledge.clone()),
            xp_orb: xp_orb_entity(content),
            adventure: Arc::new(strata_core::content::AdventureRights::new(content)),
            beds: Arc::new(content.beds.clone()),
            messages: Arc::new(content.messages.clone()),
            camp: content.camp.clone().map(Arc::new),
            advancements: Arc::new(content.advancements.clone()),
            block_names: Arc::new(
                (content.blocks.iter())
                    .map(|(id, _, _)| content.block_name(id).cloned())
                    .collect(),
            ),
            potted: content.potted_plants().into(),
            gravestone: (content.survival.rules.gravestone.as_ref())
                .and_then(|id| content.blocks.key(id)),
            updates: Arc::new(UpdateRules::new(content)),
            paths: Arc::new(PathBlocks::new(content)),
            mining: Arc::new(MiningRules::new(content)),
        }
    }

    pub fn is_solid(&self, block: BlockId) -> bool {
        !self.shape(block).is_empty()
    }

    /// What the block stops bodies with (nothing for plants and liquids).
    pub fn shape(&self, block: BlockId) -> Shape {
        (self.shapes.get(usize::from(block.0)))
            .copied()
            .unwrap_or(Shape::Empty)
    }

    /// What of the block stops the sight of creatures.
    pub fn screen(&self, block: BlockId) -> Shape {
        (self.screens.get(usize::from(block.0)))
            .copied()
            .unwrap_or(Shape::Empty)
    }

    /// Its family of forms (door, sign, shelf…) and its state in it.
    pub fn form(&self, block: BlockId) -> Option<Form> {
        self.forms.get(usize::from(block.0)).copied().flatten()
    }

    /// Placing while aiming at it replaces it (plants).
    pub fn is_replaceable(&self, block: BlockId) -> bool {
        flag(&self.replaceable, block)
    }

    /// The blocks as creatures looking for their way see them.
    pub fn paths(&self) -> &Arc<PathBlocks> {
        &self.paths
    }

    /// Neighbour reactions and liquids.
    pub fn updates(&self) -> &Arc<UpdateRules> {
        &self.updates
    }

    /// Creative mode: any block that has an item can be placed.
    pub fn container(&self, block: BlockId) -> Option<&ContainerDef> {
        self.containers.get(usize::from(block.0))?.as_ref()
    }

    /// The work station a block opens (crafting table).
    pub fn station(&self, block: BlockId) -> Option<StationDef> {
        self.stations.get(usize::from(block.0)).cloned().flatten()
    }

    /// The front and lit variants of a block that has a front (furnaces).
    pub fn facing(&self, block: BlockId) -> Option<Facing> {
        self.facings.get(usize::from(block.0)).copied().flatten()
    }

    pub fn furnace(&self, block: BlockId) -> Option<&FurnaceDef> {
        self.furnaces.get(usize::from(block.0))?.as_ref()
    }

    /// The slots of the block entity of `block`: its own, then its upgrade slots.
    pub fn layout(&self, block: BlockId) -> Option<&SlotLayout> {
        self.layouts.get(usize::from(block.0))?.as_ref()
    }

    pub fn items(&self) -> &Registry<ItemId, Item> {
        &self.items
    }

    /// The first entity type for items on the ground, if a pack has one.
    pub fn dropped_item_entity(
        &self,
    ) -> Option<(EntityTypeId, strata_core::content::DroppedItemDef)> {
        self.entities
            .iter()
            .find_map(|(kind, _, entity)| Some((kind, entity.dropped_item?)))
    }

    /// The first entity type for experience orbs, if a pack has one.
    pub fn xp_orb_entity(&self) -> Option<(EntityTypeId, XpOrbDef)> {
        self.xp_orb
    }

    /// A block that has an item can be placed (survival also needs it in hand).
    pub fn is_placeable(&self, block: BlockId) -> bool {
        flag(&self.placeable, block)
    }

    pub fn item_action(&self, item: ItemId) -> Option<ItemAction> {
        self.items.get(item)?.action
    }

    /// The first item doing `action` (the bucket full of a liquid, the empty bucket).
    pub fn item_with(&self, action: ItemAction) -> Option<ItemId> {
        self.items
            .iter()
            .find(|(_, _, item)| item.action == Some(action))
            .map(|(id, _, _)| id)
    }

    /// The item of the block that opens `bench`.
    pub fn bench_item(&self, bench: &Identifier) -> Option<ItemId> {
        let opens = |station: &Option<StationDef>| matches!(station, Some(StationDef::Bench(b)) if b == bench);
        let index = self.stations.iter().position(opens)?;
        self.block_items.get(index).copied().flatten()
    }

    pub fn block_item(&self, block: BlockId) -> Option<ItemId> {
        self.block_items
            .get(usize::from(block.0))
            .copied()
            .flatten()
    }

    /// Category of an item (sorting by type).
    pub fn item_category(&self, item: ItemId) -> Option<&strata_core::id::Identifier> {
        self.items.get(item)?.category.as_ref()
    }

    /// The liquid a body can swim in at this block.
    pub fn liquid(&self, block: BlockId) -> Option<LiquidCell> {
        self.liquids.get(usize::from(block.0)).copied().flatten()
    }

    /// Ropes and ladders: a body inside climbs instead of falling.
    pub fn climb(&self, block: BlockId) -> Option<Climb> {
        *self.climbs.get(usize::from(block.0))?
    }

    /// A tent or a sleeping bag.
    pub fn sleeping_spot(&self, block: BlockId) -> Option<strata_core::content::SleepingSpot> {
        self.sleeping_spots
            .get(usize::from(block.0))
            .copied()
            .flatten()
    }

    /// A rope or a folding ladder: how it lays itself out.
    pub fn unrolls(&self, block: BlockId) -> Option<strata_core::content::Unrolled> {
        self.unrolls.get(usize::from(block.0)).copied().flatten()
    }

    /// Fraction of a sliding speed kept per tick on top of the block.
    pub fn slipperiness(&self, block: BlockId) -> f64 {
        self.slipperiness
            .get(usize::from(block.0))
            .map_or(strata_core::physics::DEFAULT_SLIPPERINESS, |&s| {
                f64::from(s)
            })
    }

    /// The item of the block family `name` (the statistics count blocks by family).
    pub fn family_item(&self, name: &Identifier) -> Option<ItemId> {
        let index = self
            .block_names
            .iter()
            .position(|n| n.as_ref() == Some(name))?;
        self.block_item(BlockId(u16::try_from(index).ok()?))
    }

    /// The name of `block`'s family (a lying log is a log).
    pub fn block_name(&self, block: BlockId) -> Option<&strata_core::id::Identifier> {
        self.block_names.get(usize::from(block.0))?.as_ref()
    }

    /// The block keeping a dead player's belongings, if the packs name one.
    pub fn gravestone(&self) -> Option<BlockId> {
        self.gravestone
    }

    /// Whether the noises of a species, or of any, matter to some creature.
    pub fn is_heard(&self, kind: EntityTypeId) -> bool {
        self.heard.contains(&kind)
    }

    pub fn is_any_heard(&self) -> bool {
        !self.heard.is_empty()
    }

    pub fn mob(&self, kind: EntityTypeId) -> Option<&MobDef> {
        self.entity(kind)?.mob.as_ref()
    }

    pub fn entity(&self, kind: EntityTypeId) -> Option<&EntityType> {
        self.entities.get(kind)
    }

    /// Whether it is a liquid source (what an empty bucket takes).
    pub fn is_fluid_source(&self, block: BlockId) -> bool {
        self.updates
            .fluid_state(block)
            .is_some_and(|state| state.source == block)
    }

    /// Outside creative, blocks with a negative hardness (bedrock) cannot be broken.
    pub fn is_breakable(&self, block: BlockId) -> bool {
        flag(&self.breakable, block)
    }
}

fn flag(flags: &[bool], block: BlockId) -> bool {
    flags.get(usize::from(block.0)).copied().unwrap_or(false)
}

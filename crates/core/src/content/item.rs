use super::registry::{BlockId, EntityTypeId, ItemId, Registry, TextureId};
use super::{Block, EntityType, FluidLevel, TextureLibrary, ToolDef};
use crate::cooking::KitDef;
use crate::gear::{ArmorDef, Gear, GearFields, ItemGear, ToolSpec, WeaponDef};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use serde::Deserialize;

/// An item as written in `items/<name>.ron`. Blocks get their item automatically.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Item", deny_unknown_fields)]
pub struct ItemDef {
    pub texture: Identifier,
    /// Takes the colour of a dye: its texture is drawn in grey.
    #[serde(default)]
    pub paint: Option<super::PaintDef>,
    #[serde(default = "default_stack")]
    pub max_stack: u16,
    #[serde(default)]
    pub category: Option<Identifier>,
    /// What using it on the world does (right click).
    #[serde(default)]
    pub action: Option<ItemActionDef>,
    /// Uses before it breaks (tools, armour); such an item never stacks.
    #[serde(default)]
    pub durability: Option<u16>,
    /// Equipment slot it may be worn in (armour).
    #[serde(default)]
    pub equip: Option<EquipSlot>,
    /// What it mines and how well (pickaxes, axes, shears…).
    #[serde(default)]
    pub tool: Option<ToolSpec>,
    /// Material tier (`tiers/`): fills the tool's level and speed, the weapon's damage,
    /// the durability and the upgrade slots the item leaves out.
    #[serde(default)]
    pub tier: Option<Identifier>,
    #[serde(default)]
    pub weapon: Option<WeaponDef>,
    /// Protection and weight of a worn piece (with `equip`).
    #[serde(default)]
    pub armor: Option<ArmorDef>,
    /// Its own upgrade slot families, instead of its tier's (leather, named uniques).
    #[serde(default)]
    pub upgrade_slots: Option<Vec<Identifier>>,
    /// Mends it at the anvil, instead of its tier's material (leather for leather).
    #[serde(default)]
    pub repair: Option<crate::crafting::IngredientDef>,
    /// Left in the crafting grid when used in a recipe (a water bucket leaves a bucket).
    #[serde(default)]
    pub remainder: Option<Identifier>,
    /// Used on a block of a tier, makes it the next tier in place (furnace kits).
    #[serde(default)]
    pub kit: Option<KitDef>,
    /// The upgrade (`upgrades/`) it is once put in a block's upgrade slot (furnace
    /// modules, storage upgrades); such an item never stacks.
    #[serde(default)]
    pub upgrade: Option<Identifier>,
    /// What it gives while worn (with `equip`), in the bricks of upgrades.
    #[serde(default)]
    pub worn: Vec<crate::upgrade::Effect>,
    /// Makes it a bag that carries items (a backpack, a pouch); such an item never stacks.
    #[serde(default)]
    pub bag: Option<crate::bag::BagDef>,
    /// What it shows or does in hand (compass, clock, book, lantern).
    #[serde(default)]
    pub utility: UtilityDef,
}

/// What a utility item shows or does while held, as written.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UtilityDef {
    #[serde(default)]
    pub instrument: Option<Instrument>,
    #[serde(default)]
    pub book: Option<BookDef>,
    /// Light around the player holding it (hand or off hand), 1 to 15 (a lantern).
    #[serde(default)]
    pub held_light: Option<u8>,
    /// Read with a right click: the message in its data goes into the journal, and the
    /// place it marks onto the heading strip (`messages/`).
    #[serde(default)]
    pub note: bool,
}

/// An instrument read while held.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Instrument {
    /// Points to the world's spawn point or the player's bed (chosen by using it).
    Compass,
    /// Tells the time of day.
    Clock,
}

#[derive(Debug, Clone, Deserialize)]
pub enum BookDef {
    /// Written in by the player; signing it makes it this item (no longer changed).
    Writable(Identifier),
    /// Signed: read only, copied with a recipe.
    Written,
}

/// What a utility item does, resolved.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ItemUtility {
    pub instrument: Option<Instrument>,
    pub book: Option<BookKind>,
    pub held_light: Option<u8>,
    pub note: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookKind {
    /// Signing it makes it this item.
    Writable(ItemId),
    Written,
}

/// Where a worn item goes: an armour slot, an accessory slot (two rings, an amulet, a
/// belt, a cloak) or the back (a backpack). Special boots go in the feet slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, serde::Serialize)]
pub enum EquipSlot {
    Head,
    Chest,
    Legs,
    Feet,
    Ring,
    Amulet,
    Belt,
    Cloak,
    Back,
}

impl EquipSlot {
    /// In the order of the armour slots.
    pub const ARMOR: [Self; 4] = [Self::Head, Self::Chest, Self::Legs, Self::Feet];
    /// In the order of the accessory slots.
    pub const ACCESSORIES: [Self; 5] = [
        Self::Ring,
        Self::Ring,
        Self::Amulet,
        Self::Belt,
        Self::Cloak,
    ];
    /// Those seen on who wears them, from the skin outwards.
    pub const SEEN: [Self; 8] = [
        Self::Legs,
        Self::Feet,
        Self::Chest,
        Self::Head,
        Self::Amulet,
        Self::Belt,
        Self::Cloak,
        Self::Back,
    ];
}

/// `action` of an item, naming blocks by identifier.
#[derive(Debug, Clone, Deserialize)]
pub enum ItemActionDef {
    /// Pours a source of this liquid (a full bucket).
    PlaceFluid(Identifier),
    /// Takes the liquid source it is used on (an empty bucket).
    TakeFluid,
    /// Puts this entity on the aimed liquid or block (a boat).
    PlaceEntity(Identifier),
    /// Lights this fire against the aimed face (flint and steel).
    Ignite(Identifier),
    /// Turns the aimed block into what its `worked` says for one of the item's tool
    /// kinds (a hoe tills, a chisel carves).
    Work,
}

fn default_stack() -> u16 {
    64
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub max_stack: u16,
    pub category: Option<Identifier>,
    pub kind: ItemKind,
    pub paint: Option<super::Paint>,
    pub action: Option<ItemAction>,
    pub durability: Option<u16>,
    pub equip: Option<EquipSlot>,
    pub tool: Option<ToolDef>,
    /// What stays in the crafting grid after a recipe uses it.
    pub remainder: Option<ItemId>,
    pub kit: Option<KitDef>,
    /// The upgrade it is in a block's upgrade slot.
    pub upgrade: Option<Identifier>,
    /// As written; resolved in `Content::bags`.
    pub bag: Option<crate::bag::BagDef>,
    /// Tier, weapon and armour stats.
    pub gear: ItemGear,
    pub utility: ItemUtility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemAction {
    /// Source block of the liquid poured.
    PlaceFluid(BlockId),
    TakeFluid,
    PlaceEntity(EntityTypeId),
    /// Fire block lit.
    Ignite(BlockId),
    Work,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ItemKind {
    /// Places this block; drawn as the block.
    Block(BlockId),
    /// Drawn flat with this texture.
    Flat(TextureId),
}

/// What items may refer to.
pub(super) struct Known<'a> {
    pub(super) blocks: &'a Registry<BlockId, Block>,
    pub(super) entities: &'a Registry<EntityTypeId, EntityType>,
    pub(super) gear: &'a Gear,
    pub(super) dyes: &'a super::Dyes,
}

pub(super) fn load_items(
    packs: &PackSet,
    known: &Known<'_>,
    textures: &TextureLibrary,
    errors: &mut Vec<PackError>,
) -> Registry<ItemId, Item> {
    let mut items = Registry::default();
    for (block_id, id, block) in known.blocks.iter().filter(|(_, _, b)| b.has_item) {
        items.insert(
            id.clone(),
            Item {
                max_stack: block.max_stack,
                category: block.category.clone(),
                kind: ItemKind::Block(block_id),
                paint: block.paint,
                action: None,
                durability: None,
                equip: None,
                tool: None,
                remainder: None,
                kit: None,
                upgrade: None,
                bag: None,
                utility: ItemUtility {
                    held_light: block.held_light,
                    ..ItemUtility::default()
                },
                gear: ItemGear::default(),
            },
        );
    }
    let mut remainders = Vec::new();
    let mut books = Vec::new();
    for (id, Sourced { value, source }) in packs.layered::<ItemDef>("items", errors) {
        let texture = textures.layer(&value.texture).unwrap_or_else(|| {
            errors.push(PackError::invalid(
                &source,
                format!("unknown texture `{}`", value.texture),
            ));
            TextureId::MISSING
        });
        let action = value
            .action
            .and_then(|action| item_action(known, action, &source, errors));
        let resolved = known.gear.resolve(
            GearFields {
                tier: value.tier,
                tool: value.tool,
                weapon: value.weapon,
                armor: value.armor,
                durability: value.durability,
                equip: value.equip,
                upgrade_slots: value.upgrade_slots,
                repair: value.repair,
                worn: value.worn,
            },
            &source,
            errors,
        );
        let durable = resolved.durability;
        let single = durable.is_some() || value.upgrade.is_some() || value.bag.is_some();
        let item = Item {
            max_stack: if single { 1 } else { value.max_stack.max(1) },
            category: value.category,
            kind: ItemKind::Flat(texture),
            paint: (value.paint).and_then(|p| p.resolve(known.dyes, &source, errors)),
            action,
            durability: durable,
            equip: value.equip,
            tool: resolved.tool,
            remainder: None,
            kit: value.kit,
            upgrade: value.upgrade,
            bag: value.bag,
            gear: resolved.gear,
            utility: ItemUtility {
                instrument: value.utility.instrument,
                book: None,
                held_light: value.utility.held_light.map(|light| light.clamp(1, 15)),
                note: value.utility.note,
            },
        };
        match items.insert(id.clone(), item) {
            Some(key) => {
                remainders.extend(value.remainder.map(|left| (key, left, source.clone())));
                books.extend(value.utility.book.map(|book| (key, book, source)));
            }
            None => errors.push(PackError::invalid(
                &source,
                format!("`{id}` is already a block item"),
            )),
        }
    }
    resolve_books(&mut items, books, errors);
    for (key, left, source) in remainders {
        let found = items.key(&left);
        if found.is_none() {
            errors.push(PackError::invalid(
                &source,
                format!("remainder: unknown item `{left}`"),
            ));
        }
        if let Some(item) = items.get_mut(key) {
            item.remainder = found;
        }
    }
    items
}

/// Books name the item they become once signed: resolved once every item is known.
fn resolve_books(
    items: &mut Registry<ItemId, Item>,
    books: Vec<(ItemId, BookDef, std::path::PathBuf)>,
    errors: &mut Vec<PackError>,
) {
    for (key, book, source) in books {
        let kind = match book {
            BookDef::Written => Some(BookKind::Written),
            BookDef::Writable(signed) => {
                let found = items.key(&signed);
                if found.is_none() {
                    errors.push(PackError::invalid(
                        &source,
                        format!("book: unknown signed item `{signed}`"),
                    ));
                }
                found.map(BookKind::Writable)
            }
        };
        if let Some(item) = items.get_mut(key) {
            item.utility.book = kind;
        }
    }
}

fn item_action(
    known: &Known<'_>,
    action: ItemActionDef,
    source: &std::path::Path,
    errors: &mut Vec<PackError>,
) -> Option<ItemAction> {
    let blocks = known.blocks;
    match action {
        ItemActionDef::TakeFluid => Some(ItemAction::TakeFluid),
        ItemActionDef::Work => Some(ItemAction::Work),
        ItemActionDef::PlaceEntity(id) => {
            let entity = known.entities.key(&id);
            if entity.is_none() {
                errors.push(PackError::invalid(
                    source,
                    format!("PlaceEntity: unknown entity `{id}`"),
                ));
            }
            entity.map(ItemAction::PlaceEntity)
        }
        ItemActionDef::PlaceFluid(id) => {
            let fluid = blocks.key(&id).filter(|&key| {
                blocks
                    .get(key)
                    .and_then(|block| block.fluid)
                    .is_some_and(|state| state.level == FluidLevel::Source)
            });
            if fluid.is_none() {
                errors.push(PackError::invalid(
                    source,
                    format!("PlaceFluid: `{id}` is not a liquid source"),
                ));
            }
            fluid.map(ItemAction::PlaceFluid)
        }
        ItemActionDef::Ignite(id) => {
            let fire = blocks
                .key(&id)
                .filter(|&key| blocks.get(key).is_some_and(|block| block.fire.is_some()));
            if fire.is_none() {
                errors.push(PackError::invalid(
                    source,
                    format!("Ignite: `{id}` is not a fire"),
                ));
            }
            fire.map(ItemAction::Ignite)
        }
    }
}

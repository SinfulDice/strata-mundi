//! Advancements: goals of the progress tree, described in packs
//! (`advancements/<name>.ron`, tabs in `advancement_tabs/<name>.ron`). Each has a tab, a
//! parent, an item for icon, conditions built from generic bricks (`Criterion`) and an
//! optional reward. The server records events as they happen (`Advancements::record`);
//! nothing scans the inventory or the world for each advancement at each tick.

mod layout;
mod load;
mod progress;
mod resolve;

pub use layout::{NodePlace, TreeLayout};
pub(crate) use load::load_advancements;
pub use progress::{Event, ProgressState, SavedProgress};
pub(crate) use resolve::{AdvancementSources, pack_names};

use crate::content::{EntityTypeId, ItemId, RecipeId};
use crate::id::Identifier;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

/// Index of an advancement in `Advancements::list`.
pub type AdvancementId = usize;

/// Items a criterion accepts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemMatch {
    Any,
    /// One item, or the items of a tag.
    Items(BTreeSet<ItemId>),
}

impl ItemMatch {
    pub fn matches(&self, item: ItemId) -> bool {
        match self {
            Self::Any => true,
            Self::Items(items) => items.contains(&item),
        }
    }

    /// Whether one of `items` is accepted.
    pub fn any_of(&self, items: &BTreeSet<ItemId>) -> bool {
        match self {
            Self::Any => !items.is_empty(),
            Self::Items(wanted) => wanted.iter().any(|item| items.contains(item)),
        }
    }
}

/// Where the player slept.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub enum SleepPlace {
    /// A bed: it becomes the respawn point.
    Bed,
    /// A tent or a sleeping bag.
    Shelter,
    #[default]
    Anywhere,
}

/// What furniture is good for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Furnishing {
    Sit,
    WriteSign,
    /// A pattern put on a banner, or a banner copied.
    DecorateBanner,
    /// Equipment dyed, not washed.
    DyeGear,
    /// Every place of a shelf taken.
    FillShelf,
    PotPlant,
}

/// One condition of an advancement, resolved.
#[derive(Debug, Clone, PartialEq)]
pub enum Criterion {
    /// Holding the item in the inventory.
    Obtain(ItemMatch),
    Craft(ItemMatch),
    /// A block placed, by its item.
    Place(ItemMatch),
    /// A block mined, by its item.
    Mine(ItemMatch),
    /// Taken out of a furnace, a smoker or a blast furnace.
    Cook(ItemMatch),
    /// Cooked on a campfire.
    Grill(ItemMatch),
    /// Eaten or drunk.
    Consume(ItemMatch),
    /// Worn in an armour or accessory slot.
    Wear(ItemMatch),
    /// Studied on a study table.
    Study(ItemMatch),
    /// A note read (any, or this message).
    ReadNote(Option<Identifier>),
    /// A recipe learnt: any, or one of these (a recipe and those learnt with it).
    LearnRecipe(Option<Vec<RecipeId>>),
    Biome(Identifier),
    /// This many different biomes visited.
    Biomes(u32),
    Dimension(Identifier),
    /// Feet at this height or lower.
    Below(i32),
    /// Feet at this height or higher.
    Above(i32),
    Sleep(SleepPlace),
    Furnish(Furnishing),
    /// An upgrade put in an item at the anvil.
    Upgrade,
    /// A set bonus reached.
    SetBonus,
    /// This experience level reached.
    Level(u32),
    /// A blow landed on an entity (any, or this type).
    Strike(Option<EntityTypeId>),
    /// A creature defeated (any, or this type; from v0.4).
    Defeat(Option<EntityTypeId>),
    /// Heads of so many species found.
    Heads(u32),
    /// Those of every species of the packs.
    AllHeads,
    /// A statistic (per block or item with `kind`) at this value or more.
    Statistic {
        stat: Identifier,
        kind: Option<Identifier>,
        at_least: u64,
    },
}

/// What wakes a criterion up: events are only shown to the criteria listening to them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Trigger {
    Obtain,
    Craft,
    Place,
    Mine,
    Cook,
    Grill,
    Consume,
    Wear,
    Study,
    ReadNote,
    LearnRecipe,
    Biome,
    Dimension,
    Height,
    Sleep,
    Furnish,
    Upgrade,
    SetBonus,
    Level,
    Strike,
    Defeat,
    Heads,
    Statistic,
}

impl Criterion {
    pub fn trigger(&self) -> Trigger {
        match self {
            Self::Obtain(_) => Trigger::Obtain,
            Self::Craft(_) => Trigger::Craft,
            Self::Place(_) => Trigger::Place,
            Self::Mine(_) => Trigger::Mine,
            Self::Cook(_) => Trigger::Cook,
            Self::Grill(_) => Trigger::Grill,
            Self::Consume(_) => Trigger::Consume,
            Self::Wear(_) => Trigger::Wear,
            Self::Study(_) => Trigger::Study,
            Self::ReadNote(_) => Trigger::ReadNote,
            Self::LearnRecipe(_) => Trigger::LearnRecipe,
            Self::Biome(_) | Self::Biomes(_) => Trigger::Biome,
            Self::Dimension(_) => Trigger::Dimension,
            Self::Below(_) | Self::Above(_) => Trigger::Height,
            Self::Sleep(_) => Trigger::Sleep,
            Self::Furnish(_) => Trigger::Furnish,
            Self::Upgrade => Trigger::Upgrade,
            Self::SetBonus => Trigger::SetBonus,
            Self::Level(_) => Trigger::Level,
            Self::Strike(_) => Trigger::Strike,
            Self::Defeat(_) => Trigger::Defeat,
            Self::Heads(_) | Self::AllHeads => Trigger::Heads,
            Self::Statistic { .. } => Trigger::Statistic,
        }
    }
}

/// Given once, when the advancement is made.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Reward {
    pub items: Vec<(ItemId, u16)>,
    pub experience: u32,
    pub recipes: Vec<RecipeId>,
}

impl Reward {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.experience == 0 && self.recipes.is_empty()
    }
}

/// `advancements/<name>.ron`, resolved.
#[derive(Debug, Clone, PartialEq)]
pub struct Advancement {
    pub id: Identifier,
    pub tab: Identifier,
    pub parent: Option<AdvancementId>,
    pub icon: ItemId,
    pub criteria: Vec<Criterion>,
    /// One criterion is enough (else all are needed).
    pub any: bool,
    /// Not shown before its parent is made.
    pub hidden: bool,
    pub reward: Reward,
    /// Among its siblings, smaller first.
    pub order: i32,
}

impl Advancement {
    /// Fluent key of the title; the hint under it is `<key>-hint`.
    pub fn title_key(&self) -> String {
        self.id.translation_key("advancement")
    }

    pub fn hint_key(&self) -> String {
        format!("{}-hint", self.title_key())
    }
}

/// `advancement_tabs/<name>.ron`, resolved.
#[derive(Debug, Clone, PartialEq)]
pub struct AdvancementTab {
    pub id: Identifier,
    pub icon: ItemId,
    pub order: i32,
}

impl AdvancementTab {
    pub fn title_key(&self) -> String {
        self.id.translation_key("advancement-tab")
    }
}

/// Every advancement of the packs, with the criteria listening to each trigger.
#[derive(Debug, Clone, Default)]
pub struct Advancements {
    pub list: Vec<Advancement>,
    /// In their order; a tab without advancements is left out.
    pub tabs: Vec<AdvancementTab>,
    by_id: BTreeMap<Identifier, AdvancementId>,
    children: Vec<Vec<AdvancementId>>,
    listeners: BTreeMap<Trigger, Vec<(AdvancementId, u8)>>,
}

impl Advancements {
    fn new(list: Vec<Advancement>, mut tabs: Vec<AdvancementTab>) -> Self {
        let by_id = (list.iter().enumerate())
            .map(|(index, a)| (a.id.clone(), index))
            .collect();
        let mut children = vec![Vec::new(); list.len()];
        let mut listeners: BTreeMap<Trigger, Vec<(AdvancementId, u8)>> = BTreeMap::new();
        for (index, advancement) in list.iter().enumerate() {
            if let Some(parent) = advancement.parent.and_then(|p| children.get_mut(p)) {
                parent.push(index);
            }
            for (criterion, condition) in advancement.criteria.iter().enumerate() {
                let criterion = u8::try_from(criterion).unwrap_or(u8::MAX);
                let entry = listeners.entry(condition.trigger()).or_default();
                entry.push((index, criterion));
            }
        }
        for siblings in &mut children {
            siblings
                .sort_by(|&a, &b| (list[a].order, &list[a].id).cmp(&(list[b].order, &list[b].id)));
        }
        tabs.retain(|tab| list.iter().any(|a| a.tab == tab.id));
        tabs.sort_by(|a, b| (a.order, &a.id).cmp(&(b.order, &b.id)));
        Self {
            list,
            tabs,
            by_id,
            children,
            listeners,
        }
    }

    pub fn get(&self, id: AdvancementId) -> Option<&Advancement> {
        self.list.get(id)
    }

    pub fn key(&self, id: &Identifier) -> Option<AdvancementId> {
        self.by_id.get(id).copied()
    }

    pub fn children(&self, id: AdvancementId) -> &[AdvancementId] {
        self.children.get(id).map_or(&[], Vec::as_slice)
    }

    /// The advancements of `tab` without a parent, in their order.
    pub fn roots(&self, tab: &Identifier) -> Vec<AdvancementId> {
        let mut roots: Vec<AdvancementId> = (self.list.iter().enumerate())
            .filter(|(_, a)| a.parent.is_none() && a.tab == *tab)
            .map(|(index, _)| index)
            .collect();
        roots.sort_by(|&a, &b| {
            let (a, b) = (&self.list[a], &self.list[b]);
            (a.order, &a.id).cmp(&(b.order, &b.id))
        });
        roots
    }

    /// Whether `advancement` shows in the tree: not hidden, or its parent made.
    pub fn visible(&self, advancement: AdvancementId, done: &BTreeSet<AdvancementId>) -> bool {
        let Some(entry) = self.get(advancement) else {
            return false;
        };
        let parent_shown = entry.parent.is_none_or(|p| self.visible(p, done));
        parent_shown && (!entry.hidden || entry.parent.is_none_or(|p| done.contains(&p)))
    }

    /// Fluent keys of every title, hint and tab.
    pub fn translation_keys(&self) -> Vec<String> {
        let entries = self.list.iter().flat_map(|a| [a.title_key(), a.hint_key()]);
        entries
            .chain(self.tabs.iter().map(AdvancementTab::title_key))
            .collect()
    }

    /// Whether some criterion not met yet listens to `trigger` (else its event need not
    /// even be worked out).
    pub fn listens(&self, trigger: Trigger, state: &ProgressState) -> bool {
        (self.listeners.get(&trigger)).is_some_and(|criteria| {
            criteria
                .iter()
                .any(|&(advancement, criterion)| !state.has_met(advancement, criterion))
        })
    }

    fn listeners(&self, trigger: Trigger) -> &[(AdvancementId, u8)] {
        self.listeners.get(&trigger).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod progress_tests;

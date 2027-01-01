//! Names in advancement files resolved against what the packs define: items, tags,
//! recipes, entities, statistics, messages, biomes and dimensions.

use super::{Criterion, Furnishing, ItemMatch, Reward, SleepPlace};
use crate::content::{Block, BlockId, EntityType, EntityTypeId, Item, ItemId, ItemTags, Registry};
use crate::crafting::Recipes;
use crate::id::Identifier;
use crate::messages::Messages;
use crate::pack::{PackError, PackSet, category_files};
use crate::stats::{StatPer, StatisticDefs};
use serde::Deserialize;
use std::collections::BTreeSet;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub(super) enum ItemMatchDef {
    Any,
    Item(Identifier),
    Tag(Identifier),
}

#[derive(Debug, Clone, Deserialize)]
pub(super) enum CriterionDef {
    Obtain(ItemMatchDef),
    Craft(ItemMatchDef),
    Place(ItemMatchDef),
    Mine(ItemMatchDef),
    Cook(ItemMatchDef),
    Grill(ItemMatchDef),
    Consume(ItemMatchDef),
    Wear(ItemMatchDef),
    Study(ItemMatchDef),
    ReadNote(Option<Identifier>),
    LearnRecipe(Option<Identifier>),
    Biome(Identifier),
    Biomes(u32),
    Dimension(Identifier),
    Below(i32),
    Above(i32),
    Sleep(SleepPlace),
    Furnish(Furnishing),
    Upgrade,
    SetBonus,
    Level(u32),
    Strike(Option<Identifier>),
    Defeat(Option<Identifier>),
    Heads(u32),
    AllHeads,
    Statistic {
        stat: Identifier,
        #[serde(default)]
        kind: Option<Identifier>,
        at_least: u64,
    },
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename = "Reward", deny_unknown_fields)]
pub(super) struct RewardDef {
    #[serde(default)]
    items: Vec<(Identifier, u16)>,
    #[serde(default)]
    experience: u32,
    #[serde(default)]
    recipes: Vec<Identifier>,
}

/// What advancements may name.
pub(crate) struct AdvancementSources<'a> {
    pub items: &'a Registry<ItemId, Item>,
    pub tags: &'a ItemTags,
    pub recipes: &'a Recipes,
    pub entities: &'a Registry<EntityTypeId, EntityType>,
    pub statistics: &'a StatisticDefs,
    pub blocks: &'a Registry<BlockId, Block>,
    pub messages: &'a Messages,
    /// Read by `worldgen`: only their names are known here.
    pub biomes: BTreeSet<Identifier>,
    pub dimensions: BTreeSet<Identifier>,
}

/// The names `category` defines across the packs (files only, not read).
pub(crate) fn pack_names(packs: &PackSet, category: &str) -> BTreeSet<Identifier> {
    // Broken folders are reported by the loader that reads them.
    let mut ignored = Vec::new();
    (packs.packs().iter())
        .flat_map(|pack| category_files(pack, category, "ron", &mut ignored))
        .map(|(id, _)| id)
        .collect()
}

/// Resolves names in one file, collecting what is unknown.
pub(super) struct Resolver<'a, 'e> {
    pub known: &'a AdvancementSources<'a>,
    pub path: &'a Path,
    pub errors: &'e mut Vec<PackError>,
}

impl Resolver<'_, '_> {
    fn unknown(&mut self, what: &str, id: &Identifier) {
        let message = format!("unknown {what} `{id}`");
        self.errors.push(PackError::invalid(self.path, message));
    }

    pub(super) fn item(&mut self, id: &Identifier) -> Option<ItemId> {
        let item = self.known.items.key(id);
        if item.is_none() {
            self.unknown("item", id);
        }
        item
    }

    fn items(&mut self, def: &ItemMatchDef) -> Option<ItemMatch> {
        match def {
            ItemMatchDef::Any => Some(ItemMatch::Any),
            ItemMatchDef::Item(id) => Some(ItemMatch::Items([self.item(id)?].into())),
            ItemMatchDef::Tag(tag) => match self.known.tags.get(tag) {
                Some(items) => Some(ItemMatch::Items(items.iter().copied().collect())),
                None => {
                    self.unknown("tag", tag);
                    None
                }
            },
        }
    }

    fn entity(&mut self, id: &Option<Identifier>) -> Option<Option<EntityTypeId>> {
        let Some(id) = id else {
            return Some(None);
        };
        let kind = self.known.entities.key(id);
        if kind.is_none() {
            self.unknown("entity", id);
        }
        Some(Some(kind?))
    }

    pub(super) fn criterion(&mut self, def: &CriterionDef) -> Option<Criterion> {
        Some(match def {
            CriterionDef::Obtain(m) => Criterion::Obtain(self.items(m)?),
            CriterionDef::Craft(m) => Criterion::Craft(self.items(m)?),
            CriterionDef::Place(m) => Criterion::Place(self.items(m)?),
            CriterionDef::Mine(m) => Criterion::Mine(self.items(m)?),
            CriterionDef::Cook(m) => Criterion::Cook(self.items(m)?),
            CriterionDef::Grill(m) => Criterion::Grill(self.items(m)?),
            CriterionDef::Consume(m) => Criterion::Consume(self.items(m)?),
            CriterionDef::Wear(m) => Criterion::Wear(self.items(m)?),
            CriterionDef::Study(m) => Criterion::Study(self.items(m)?),
            CriterionDef::ReadNote(note) => {
                if let Some(id) = note
                    .as_ref()
                    .filter(|id| self.known.messages.get(id).is_none())
                {
                    self.unknown("message", id);
                    return None;
                }
                Criterion::ReadNote(note.clone())
            }
            CriterionDef::LearnRecipe(None) => Criterion::LearnRecipe(None),
            CriterionDef::LearnRecipe(Some(id)) => match self.known.recipes.key(id) {
                Some(recipe) => {
                    let group = self.known.recipes.learnt_with(recipe).collect();
                    Criterion::LearnRecipe(Some(group))
                }
                None => {
                    self.unknown("recipe", id);
                    return None;
                }
            },
            CriterionDef::Biome(biome) => {
                if !self.known.biomes.contains(biome) {
                    self.unknown("biome", biome);
                    return None;
                }
                Criterion::Biome(biome.clone())
            }
            CriterionDef::Biomes(count) => Criterion::Biomes((*count).max(1)),
            CriterionDef::Dimension(dimension) => {
                if !self.known.dimensions.contains(dimension) {
                    self.unknown("dimension", dimension);
                    return None;
                }
                Criterion::Dimension(dimension.clone())
            }
            CriterionDef::Below(y) => Criterion::Below(*y),
            CriterionDef::Above(y) => Criterion::Above(*y),
            CriterionDef::Sleep(place) => Criterion::Sleep(*place),
            CriterionDef::Furnish(what) => Criterion::Furnish(*what),
            CriterionDef::Upgrade => Criterion::Upgrade,
            CriterionDef::SetBonus => Criterion::SetBonus,
            CriterionDef::Level(level) => Criterion::Level(*level),
            CriterionDef::Strike(entity) => Criterion::Strike(self.entity(entity)?),
            CriterionDef::Defeat(entity) => {
                // Mobs come with v0.4: until then nothing is ever defeated.
                tracing::warn!(path = %self.path.display(), "`Defeat` is never met yet");
                Criterion::Defeat(self.entity(entity)?)
            }
            CriterionDef::Heads(count) => Criterion::Heads((*count).max(1)),
            CriterionDef::AllHeads => Criterion::AllHeads,
            CriterionDef::Statistic {
                stat,
                kind,
                at_least,
            } => {
                self.statistic(stat, kind.as_ref())?;
                Criterion::Statistic {
                    stat: stat.clone(),
                    kind: kind.clone(),
                    at_least: *at_least,
                }
            }
        })
    }

    /// A known statistic, and a kind it is counted for (a block or an item, as it says).
    fn statistic(&mut self, stat: &Identifier, kind: Option<&Identifier>) -> Option<()> {
        let Some((_, def)) = self.known.statistics.list.iter().find(|(id, _)| id == stat) else {
            self.unknown("statistic", stat);
            return None;
        };
        let Some(kind) = kind else {
            return Some(());
        };
        let known = match def.per {
            Some(StatPer::Block) => self.known.blocks.key(kind).is_some(),
            Some(StatPer::Item) => self.known.items.key(kind).is_some(),
            None => {
                let message = format!("statistic `{stat}` is not counted per kind");
                self.errors.push(PackError::invalid(self.path, message));
                return None;
            }
        };
        if !known {
            self.unknown("kind", kind);
            return None;
        }
        Some(())
    }

    pub(super) fn reward(&mut self, def: &RewardDef) -> Reward {
        let mut reward = Reward {
            experience: def.experience,
            ..Reward::default()
        };
        for (id, count) in &def.items {
            if let Some(item) = self.item(id) {
                reward.items.push((item, (*count).max(1)));
            }
        }
        for id in &def.recipes {
            match self.known.recipes.key(id) {
                Some(recipe) => reward.recipes.push(recipe),
                None => self.unknown("recipe", id),
            }
        }
        reward
    }
}

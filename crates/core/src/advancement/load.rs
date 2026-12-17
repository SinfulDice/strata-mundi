//! Reading `advancements/` and `advancement_tabs/`: names resolved, parents checked
//! (known, in the same tab, no cycle), the broken entries reported and left out.

use super::{Advancement, AdvancementTab, Advancements, Criterion, ItemMatch, Reward, SleepPlace};
use crate::content::{EntityType, EntityTypeId, Item, ItemId, ItemTags, Registry};
use crate::crafting::Recipes;
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use crate::stats::StatisticDefs;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "AdvancementTab", deny_unknown_fields)]
struct TabDef {
    icon: Identifier,
    #[serde(default)]
    order: i32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Advancement", deny_unknown_fields)]
struct AdvancementDef {
    tab: Identifier,
    #[serde(default)]
    parent: Option<Identifier>,
    icon: Identifier,
    criteria: Vec<CriterionDef>,
    #[serde(default)]
    any: bool,
    #[serde(default)]
    hidden: bool,
    #[serde(default)]
    reward: RewardDef,
    #[serde(default)]
    order: i32,
}

#[derive(Debug, Clone, Deserialize)]
enum ItemMatchDef {
    Any,
    Item(Identifier),
    Tag(Identifier),
}

#[derive(Debug, Clone, Deserialize)]
enum CriterionDef {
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
    Upgrade,
    SetBonus,
    Level(u32),
    Strike(Option<Identifier>),
    Defeat(Option<Identifier>),
    Statistic {
        stat: Identifier,
        #[serde(default)]
        kind: Option<Identifier>,
        at_least: u64,
    },
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename = "Reward", deny_unknown_fields)]
struct RewardDef {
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
}

/// Resolves names in one file, collecting what is unknown.
struct Resolver<'a, 'e> {
    known: &'a AdvancementSources<'a>,
    path: &'a Path,
    errors: &'e mut Vec<PackError>,
}

impl Resolver<'_, '_> {
    fn unknown(&mut self, what: &str, id: &Identifier) {
        let message = format!("unknown {what} `{id}`");
        self.errors.push(PackError::invalid(self.path, message));
    }

    fn item(&mut self, id: &Identifier) -> Option<ItemId> {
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

    fn criterion(&mut self, def: &CriterionDef) -> Option<Criterion> {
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
            CriterionDef::ReadNote(note) => Criterion::ReadNote(note.clone()),
            CriterionDef::LearnRecipe(None) => Criterion::LearnRecipe(None),
            CriterionDef::LearnRecipe(Some(id)) => match self.known.recipes.key(id) {
                Some(recipe) => Criterion::LearnRecipe(Some(recipe)),
                None => {
                    self.unknown("recipe", id);
                    return None;
                }
            },
            CriterionDef::Biome(biome) => Criterion::Biome(biome.clone()),
            CriterionDef::Biomes(count) => Criterion::Biomes((*count).max(1)),
            CriterionDef::Dimension(dimension) => Criterion::Dimension(dimension.clone()),
            CriterionDef::Below(y) => Criterion::Below(*y),
            CriterionDef::Above(y) => Criterion::Above(*y),
            CriterionDef::Sleep(place) => Criterion::Sleep(*place),
            CriterionDef::Upgrade => Criterion::Upgrade,
            CriterionDef::SetBonus => Criterion::SetBonus,
            CriterionDef::Level(level) => Criterion::Level(*level),
            CriterionDef::Strike(entity) => Criterion::Strike(self.entity(entity)?),
            CriterionDef::Defeat(entity) => Criterion::Defeat(self.entity(entity)?),
            CriterionDef::Statistic {
                stat,
                kind,
                at_least,
            } => {
                if !self.known.statistics.list.iter().any(|(id, _)| id == stat) {
                    self.unknown("statistic", stat);
                    return None;
                }
                Criterion::Statistic {
                    stat: stat.clone(),
                    kind: kind.clone(),
                    at_least: *at_least,
                }
            }
        })
    }

    fn reward(&mut self, def: &RewardDef) -> Reward {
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

/// An advancement read, its parent still a name.
struct Read {
    entry: Advancement,
    parent: Option<Identifier>,
    source: PathBuf,
}

pub(crate) fn load_advancements(
    packs: &PackSet,
    known: &AdvancementSources<'_>,
    errors: &mut Vec<PackError>,
) -> Advancements {
    let tabs = load_tabs(packs, known, errors);
    let mut read: BTreeMap<Identifier, Read> = BTreeMap::new();
    for (id, Sourced { value, source }) in packs.layered::<AdvancementDef>("advancements", errors) {
        if let Some(entry) = resolve(id.clone(), &value, &source, known, &tabs, errors) {
            let parent = value.parent.clone();
            read.insert(
                id,
                Read {
                    entry,
                    parent,
                    source,
                },
            );
        }
    }
    drop_broken_parents(&mut read, errors);
    let index: BTreeMap<Identifier, usize> = (read.keys().enumerate())
        .map(|(index, id)| (id.clone(), index))
        .collect();
    let list = (read.into_values())
        .map(
            |Read {
                 mut entry, parent, ..
             }| {
                entry.parent = parent.and_then(|p| index.get(&p).copied());
                entry
            },
        )
        .collect();
    Advancements::new(list, tabs)
}

fn load_tabs(
    packs: &PackSet,
    known: &AdvancementSources<'_>,
    errors: &mut Vec<PackError>,
) -> Vec<AdvancementTab> {
    let mut tabs = Vec::new();
    for (id, Sourced { value, source }) in packs.layered::<TabDef>("advancement_tabs", errors) {
        let mut resolver = Resolver {
            known,
            path: &source,
            errors,
        };
        if let Some(icon) = resolver.item(&value.icon) {
            tabs.push(AdvancementTab {
                id,
                icon,
                order: value.order,
            });
        }
    }
    tabs
}

fn resolve(
    id: Identifier,
    def: &AdvancementDef,
    source: &Path,
    known: &AdvancementSources<'_>,
    tabs: &[AdvancementTab],
    errors: &mut Vec<PackError>,
) -> Option<Advancement> {
    if !tabs.iter().any(|tab| tab.id == def.tab) {
        errors.push(PackError::invalid(
            source,
            format!("unknown tab `{}`", def.tab),
        ));
        return None;
    }
    if def.criteria.is_empty() {
        errors.push(PackError::invalid(
            source,
            "an advancement needs a criterion at least",
        ));
        return None;
    }
    let mut resolver = Resolver {
        known,
        path: source,
        errors,
    };
    let icon = resolver.item(&def.icon);
    let criteria: Vec<Criterion> = def
        .criteria
        .iter()
        .filter_map(|c| resolver.criterion(c))
        .collect();
    let reward = resolver.reward(&def.reward);
    if criteria.len() != def.criteria.len() || criteria.len() > usize::from(u8::MAX) {
        return None;
    }
    Some(Advancement {
        id,
        tab: def.tab.clone(),
        parent: None,
        icon: icon?,
        criteria,
        any: def.any,
        hidden: def.hidden,
        reward,
        order: def.order,
    })
}

/// Leaves out, until none is left, the advancements whose parent is unknown, in another
/// tab or in a cycle.
fn drop_broken_parents(read: &mut BTreeMap<Identifier, Read>, errors: &mut Vec<PackError>) {
    loop {
        let broken: Vec<(Identifier, String)> = (read.iter())
            .filter_map(|(id, entry)| Some((id.clone(), parent_problem(id, entry, read)?)))
            .collect();
        if broken.is_empty() {
            return;
        }
        for (id, problem) in broken {
            if let Some(entry) = read.remove(&id) {
                errors.push(PackError::invalid(&entry.source, problem));
            }
        }
    }
}

fn parent_problem(
    id: &Identifier,
    entry: &Read,
    read: &BTreeMap<Identifier, Read>,
) -> Option<String> {
    let parent_id = entry.parent.as_ref()?;
    let Some(parent) = read.get(parent_id) else {
        return Some(format!("unknown parent `{parent_id}`"));
    };
    if parent.entry.tab != entry.entry.tab {
        return Some(format!("parent `{parent_id}` is in another tab"));
    }
    let mut seen = BTreeSet::from([id]);
    let mut at = Some(parent_id);
    while let Some(current) = at {
        if !seen.insert(current) {
            return Some(format!("a cycle among the ancestors of `{id}`"));
        }
        at = read.get(current).and_then(|r| r.parent.as_ref());
    }
    None
}

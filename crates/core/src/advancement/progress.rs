//! One player's progress: the advancements made, the criteria met toward the others,
//! and how an event moves them on.

use super::{AdvancementId, Advancements, Criterion, Furnishing, SleepPlace, Trigger};
use crate::content::{EntityTypeId, ItemId, RecipeId};
use crate::id::Identifier;
use crate::nature::Insight;
use crate::stats::Statistics;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Something the player did or reached, told by the server where it happens.
#[derive(Debug, Clone, Copy)]
pub enum Event<'a> {
    /// The items in the inventory, after it changed.
    Holding(&'a BTreeSet<ItemId>),
    Crafted(ItemId),
    Placed(ItemId),
    Mined(ItemId),
    Cooked(ItemId),
    Grilled(ItemId),
    Consumed(ItemId),
    /// The items in the armour and accessory slots.
    Wearing(&'a BTreeSet<ItemId>),
    Studied(ItemId),
    ReadNote(&'a Identifier),
    LearnedRecipe(RecipeId),
    /// A recipe an advancement rewarded: it counts where that very recipe is asked for,
    /// but is no discovery.
    TaughtRecipe(RecipeId),
    Biome(&'a Identifier),
    Dimension(&'a Identifier),
    /// The height of the player's feet.
    Height(i32),
    Slept(SleepPlace),
    Furnished(Furnishing),
    Upgraded,
    SetBonus,
    Level(u32),
    Struck(EntityTypeId),
    Defeated(EntityTypeId),
    /// Of how many species a head was found, and how many there are.
    Heads {
        found: usize,
        all: usize,
    },
    Statistics(&'a Statistics),
}

impl Event<'_> {
    pub fn trigger(&self) -> Trigger {
        match self {
            Self::Holding(_) => Trigger::Obtain,
            Self::Crafted(_) => Trigger::Craft,
            Self::Placed(_) => Trigger::Place,
            Self::Mined(_) => Trigger::Mine,
            Self::Cooked(_) => Trigger::Cook,
            Self::Grilled(_) => Trigger::Grill,
            Self::Consumed(_) => Trigger::Consume,
            Self::Wearing(_) => Trigger::Wear,
            Self::Studied(_) => Trigger::Study,
            Self::ReadNote(_) => Trigger::ReadNote,
            Self::LearnedRecipe(_) | Self::TaughtRecipe(_) => Trigger::LearnRecipe,
            Self::Biome(_) => Trigger::Biome,
            Self::Dimension(_) => Trigger::Dimension,
            Self::Height(_) => Trigger::Height,
            Self::Slept(_) => Trigger::Sleep,
            Self::Furnished(_) => Trigger::Furnish,
            Self::Upgraded => Trigger::Upgrade,
            Self::SetBonus => Trigger::SetBonus,
            Self::Level(_) => Trigger::Level,
            Self::Struck(_) => Trigger::Strike,
            Self::Defeated(_) => Trigger::Defeat,
            Self::Heads { .. } => Trigger::Heads,
            Self::Statistics(_) => Trigger::Statistic,
        }
    }
}

/// What a player has made and met.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ProgressState {
    pub done: BTreeSet<AdvancementId>,
    /// Criteria met of the advancements not made yet.
    met: BTreeMap<AdvancementId, BTreeSet<u8>>,
    /// Biomes visited (`Criterion::Biomes`).
    pub biomes: BTreeSet<Identifier>,
    /// The heads ever held, by name.
    pub heads: BTreeSet<Identifier>,
    /// What harms species more or less, found out by striking them.
    pub insights: BTreeSet<Insight>,
    /// Made with packs now gone: saved again as they were.
    gone: Vec<Identifier>,
    /// Criteria looked at since the start (cost tests).
    pub checks: u64,
    /// Goes up whenever a criterion is met or an advancement made (the server sends the
    /// progress again).
    pub revision: u64,
}

/// `player.ron`'s progress, by identifier.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SavedProgress {
    #[serde(default)]
    pub done: Vec<Identifier>,
    /// Indices of the criteria met, by advancement not made yet.
    #[serde(default)]
    pub met: BTreeMap<Identifier, Vec<u8>>,
    #[serde(default)]
    pub biomes: Vec<Identifier>,
    #[serde(default)]
    pub heads: Vec<Identifier>,
    #[serde(default)]
    pub insights: BTreeSet<Insight>,
}

impl ProgressState {
    pub fn has_met(&self, advancement: AdvancementId, criterion: u8) -> bool {
        self.done.contains(&advancement)
            || (self.met.get(&advancement)).is_some_and(|met| met.contains(&criterion))
    }

    /// How many criteria of `advancement` are met.
    pub fn met_count(&self, advancement: AdvancementId) -> usize {
        self.met.get(&advancement).map_or(0, BTreeSet::len)
    }

    pub fn from_saved(saved: SavedProgress, advancements: &Advancements) -> Self {
        let mut state = Self {
            biomes: saved.biomes.into_iter().collect(),
            heads: saved.heads.into_iter().collect(),
            insights: saved.insights,
            ..Self::default()
        };
        for id in saved.done {
            match advancements.key(&id) {
                Some(advancement) => {
                    state.done.insert(advancement);
                }
                None => state.gone.push(id),
            }
        }
        for (id, met) in saved.met {
            let Some(advancement) = advancements.key(&id) else {
                continue;
            };
            let count = advancements
                .get(advancement)
                .map_or(0, |a| a.criteria.len());
            let met: BTreeSet<u8> = (met.into_iter())
                .filter(|&c| usize::from(c) < count)
                .collect();
            if !met.is_empty() && !state.done.contains(&advancement) {
                state.met.insert(advancement, met);
            }
        }
        state
    }

    pub fn to_saved(&self, advancements: &Advancements) -> SavedProgress {
        let name =
            |&advancement: &AdvancementId| advancements.get(advancement).map(|a| a.id.clone());
        SavedProgress {
            done: (self.done.iter().filter_map(name))
                .chain(self.gone.iter().cloned())
                .collect(),
            met: (self.met.iter())
                .filter_map(|(advancement, met)| {
                    Some((name(advancement)?, met.iter().copied().collect()))
                })
                .collect(),
            biomes: self.biomes.iter().cloned().collect(),
            heads: self.heads.iter().cloned().collect(),
            insights: self.insights.clone(),
        }
    }
}

impl Advancements {
    /// Shows `event` to the criteria listening to it; returns the advancements it made,
    /// each after its parent.
    pub fn record(&self, state: &mut ProgressState, event: &Event<'_>) -> Vec<AdvancementId> {
        if let Event::Biome(biome) = event
            && !state.biomes.contains(*biome)
        {
            state.biomes.insert((*biome).clone());
        }
        let mut touched = Vec::new();
        for &(advancement, criterion) in self.listeners(event.trigger()) {
            if state.has_met(advancement, criterion) {
                continue;
            }
            state.checks += 1;
            let condition = self
                .get(advancement)
                .and_then(|a| a.criteria.get(usize::from(criterion)));
            if condition.is_some_and(|c| matches(c, event, &state.biomes)) {
                state.met.entry(advancement).or_default().insert(criterion);
                state.revision += 1;
                touched.push(advancement);
            }
        }
        touched.dedup();
        self.settle(state, touched)
    }

    /// Makes every advancement whose criteria are met and whose parent is made (a world
    /// opened after its packs changed).
    pub fn settle_all(&self, state: &mut ProgressState) -> Vec<AdvancementId> {
        self.settle(state, (0..self.list.len()).collect())
    }

    fn complete(&self, state: &ProgressState, advancement: AdvancementId) -> bool {
        let Some(entry) = self.get(advancement) else {
            return false;
        };
        let met = state.met_count(advancement);
        if entry.any {
            met > 0
        } else {
            met >= entry.criteria.len()
        }
    }

    /// Makes those of `candidates` that are complete with their parent made, then their
    /// children complete in turn (criteria met before the parent count).
    fn settle(
        &self,
        state: &mut ProgressState,
        mut queue: Vec<AdvancementId>,
    ) -> Vec<AdvancementId> {
        queue.reverse();
        let mut made = Vec::new();
        while let Some(advancement) = queue.pop() {
            let Some(entry) = self.get(advancement) else {
                continue;
            };
            let parent_made = entry.parent.is_none_or(|p| state.done.contains(&p));
            if state.done.contains(&advancement)
                || !parent_made
                || !self.complete(state, advancement)
            {
                continue;
            }
            state.done.insert(advancement);
            state.met.remove(&advancement);
            state.revision += 1;
            made.push(advancement);
            queue.extend(self.children(advancement).iter().rev());
        }
        made
    }
}

fn matches(criterion: &Criterion, event: &Event<'_>, biomes: &BTreeSet<Identifier>) -> bool {
    match (criterion, *event) {
        (Criterion::Obtain(m), Event::Holding(items))
        | (Criterion::Wear(m), Event::Wearing(items)) => m.any_of(items),
        (Criterion::Craft(m), Event::Crafted(item))
        | (Criterion::Place(m), Event::Placed(item))
        | (Criterion::Mine(m), Event::Mined(item))
        | (Criterion::Cook(m), Event::Cooked(item))
        | (Criterion::Grill(m), Event::Grilled(item))
        | (Criterion::Consume(m), Event::Consumed(item))
        | (Criterion::Study(m), Event::Studied(item)) => m.matches(item),
        (Criterion::ReadNote(want), Event::ReadNote(id)) => want.as_ref().is_none_or(|w| w == id),
        (Criterion::Strike(want), Event::Struck(kind))
        | (Criterion::Defeat(want), Event::Defeated(kind)) => want.is_none_or(|w| w == kind),
        (Criterion::LearnRecipe(want), Event::LearnedRecipe(recipe)) => {
            (want.as_ref()).is_none_or(|group| group.contains(&recipe))
        }
        (Criterion::LearnRecipe(Some(group)), Event::TaughtRecipe(recipe)) => {
            group.contains(&recipe)
        }
        (Criterion::Biome(want), Event::Biome(id))
        | (Criterion::Dimension(want), Event::Dimension(id)) => want == id,
        (Criterion::Biomes(count), Event::Biome(_)) => biomes.len() >= *count as usize,
        (Criterion::Heads(count), Event::Heads { found, .. }) => found >= *count as usize,
        (Criterion::AllHeads, Event::Heads { found, all }) => all > 0 && found >= all,
        (Criterion::Below(y), Event::Height(at)) => at <= *y,
        (Criterion::Above(y), Event::Height(at)) => at >= *y,
        (Criterion::Sleep(want), Event::Slept(place)) => {
            *want == SleepPlace::Anywhere || *want == place
        }
        (Criterion::Furnish(want), Event::Furnished(done)) => *want == done,
        (Criterion::Upgrade, Event::Upgraded) | (Criterion::SetBonus, Event::SetBonus) => true,
        (Criterion::Level(level), Event::Level(at)) => at >= *level,
        (
            Criterion::Statistic {
                stat,
                kind,
                at_least,
            },
            Event::Statistics(stats),
        ) => {
            let value = match kind {
                Some(kind) => stats.get_for(stat, kind),
                None => stats.get(stat),
            };
            value >= *at_least
        }
        _ => false,
    }
}

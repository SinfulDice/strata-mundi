//! Reading `livestock/`. A part that names nothing real is left out; the others stay.

use super::{
    Breeding, Coat, CoatColor, Herds, Hides, Lays, Livestock, Milk, Taming, Traits, Young,
};
use crate::companion::CompanionDef;
use crate::content::{Dyes, EntityType, EntityTypeId, Item, ItemId, Registry, RigId, SkinId};
use crate::crafting::{Ingredient, IngredientDef, Names, RecipeShape, Recipes, ingredient};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Ranked};
use crate::physics::{MountDef, TICK};
use crate::rig::Rig;
use crate::texture::RgbaImage;
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Times in seconds, as in every pack.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Livestock", deny_unknown_fields)]
struct LivestockDef {
    species: Identifier,
    #[serde(default)]
    eats: Vec<IngredientDef>,
    #[serde(default)]
    young: Option<YoungDef>,
    #[serde(default)]
    breeding: Option<BreedingDef>,
    #[serde(default)]
    coat: Option<CoatDef>,
    #[serde(default)]
    milk: Option<MilkDef>,
    #[serde(default)]
    lays: Option<LaysDef>,
    #[serde(default)]
    taming: Option<TamingDef>,
    #[serde(default)]
    leashable: bool,
    #[serde(default)]
    hides: Option<Hides>,
    #[serde(default)]
    traits: Option<Traits>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Young", deny_unknown_fields)]
struct YoungDef {
    #[serde(default)]
    rig: Option<Identifier>,
    scale: (f32, f32),
    grows: f32,
    #[serde(default)]
    meal: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Breeding", deny_unknown_fields)]
struct BreedingDef {
    ready: f32,
    rests: f32,
    within: f64,
    most: u32,
    around: f64,
    #[serde(default)]
    xp: (u32, u32),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Coat", deny_unknown_fields)]
struct CoatDef {
    rig: Identifier,
    #[serde(default)]
    young_rig: Option<Identifier>,
    /// By dye.
    colors: BTreeMap<Identifier, CoatColorDef>,
    tool: Identifier,
    count: (u16, u16),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Color", deny_unknown_fields)]
struct CoatColorDef {
    gives: Identifier,
    #[serde(default)]
    natural: u32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Milk", deny_unknown_fields)]
struct MilkDef {
    takes: Identifier,
    gives: Identifier,
    every: f32,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Lays", deny_unknown_fields)]
struct LaysDef {
    item: Identifier,
    #[serde(default = "single")]
    count: (u16, u16),
    every: (f32, f32),
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Taming", deny_unknown_fields)]
struct TamingDef {
    eats: Vec<IngredientDef>,
    meals: (u16, u16),
    #[serde(default)]
    rig: Option<Identifier>,
    #[serde(default)]
    sits: bool,
    #[serde(default)]
    heals: f32,
    #[serde(default)]
    companion: Option<CompanionDef>,
}

fn single() -> (u16, u16) {
    (1, 1)
}

/// What livestock names.
pub(crate) struct LivestockSources<'a> {
    pub entities: &'a Registry<EntityTypeId, EntityType>,
    pub rigs: &'a Registry<RigId, Rig>,
    pub skins: &'a Registry<SkinId, RgbaImage>,
    pub names: &'a Names<'a>,
    pub dyes: &'a Dyes,
    pub recipes: &'a Recipes,
}

pub(crate) fn load_livestock(
    packs: &PackSet,
    sources: &LivestockSources<'_>,
    errors: &mut Vec<PackError>,
) -> Herds {
    let mut herds = Herds::new();
    let check = |_: &Identifier, def: &LivestockDef| mistake(def).map_or(Ok(()), Err);
    for Ranked { entry, .. } in packs.ranked_checked("livestock", check, errors) {
        let kind = sources.entities.key(&entry.value.species);
        let species = kind.and_then(|kind| Some((kind, sources.entities.get(kind)?)));
        match species {
            Some((kind, species)) if species.mob.is_some() => {
                let livestock = resolve(entry.value, sources, (&entry.source, errors));
                herds.insert(kind, livestock);
            }
            _ => {
                let message = format!("`{}` is no creature", entry.value.species);
                errors.push(PackError::invalid(&entry.source, message));
            }
        }
    }
    herds
}

fn mistake(def: &LivestockDef) -> Option<String> {
    let lasting = |seconds: f32| (1.0..=86_400.0).contains(&seconds);
    let size = |scale: f32| (0.1..=1.0).contains(&scale);
    let away = |blocks: f64| (1.0..=64.0).contains(&blocks);
    let young = |young: &YoungDef| {
        let (born, grown) = young.scale;
        let sizes = size(born) && size(grown) && born <= grown;
        sizes && lasting(young.grows) && (0.0..=1.0).contains(&young.meal)
    };
    let breeding = |breeding: &BreedingDef| {
        let times = lasting(breeding.ready) && lasting(breeding.rests);
        times && away(breeding.within) && away(breeding.around) && breeding.xp.0 <= breeding.xp.1
    };
    let rules = [
        (
            def.young.as_ref().is_none_or(young),
            "young: scale from the smallest to the largest, 0.1 to 1, grows from 1 to 86400 \
             seconds, meal from 0 to 1",
        ),
        (
            def.breeding.as_ref().is_none_or(breeding),
            "breeding: ready and rests from 1 to 86400 seconds, within and around from 1 to 64 \
             blocks, xp from the least to the most",
        ),
        (
            def.breeding.is_none() || def.young.is_some() && !def.eats.is_empty(),
            "breeding: what it `eats` and its `young` must be said",
        ),
        (
            (def.coat.as_ref()).is_none_or(|coat| {
                let natural = coat.colors.values().any(|color| color.natural > 0);
                natural && coat.count.0 >= 1 && coat.count.0 <= coat.count.1 && coat.count.1 <= 64
            }),
            "coat: some `natural` colour, count from the least to the most, 1 to 64",
        ),
        (
            def.milk.as_ref().is_none_or(|milk| lasting(milk.every)),
            "milk: every from 1 to 86400 seconds",
        ),
        (
            def.lays.as_ref().is_none_or(|lays| {
                let ((least, most), (soonest, latest)) = (lays.count, lays.every);
                let counted = least >= 1 && least <= most && most <= 64;
                counted && lasting(soonest) && lasting(latest) && soonest <= latest
            }),
            "lays: count and every from the least to the most, 1 to 64 and 1 to 86400 seconds",
        ),
        (
            def.taming.as_ref().is_none_or(|taming| {
                let (least, most) = taming.meals;
                let heals = (0.0..=1000.0).contains(&taming.heals);
                let told = taming.companion.is_none() || taming.sits;
                let dressed = (taming.companion.as_ref())
                    .is_none_or(|companion| companion.wears.len() <= MountDef::PLACES);
                least >= 1 && least <= most && !taming.eats.is_empty() && heals && told && dressed
            }),
            "taming: what it `eats`, meals from the least to the most, 1 at least, heals \
             0 or more, a companion that `sits` and `wears` four pieces at most",
        ),
    ];
    let strain = [
        def.hides.as_ref().and_then(Hides::mistake),
        def.traits.as_ref().and_then(Traits::mistake),
    ];
    let wrong = rules.into_iter().find(|(right, _)| !right);
    let wrong = wrong.map(|(_, rule)| rule);
    (wrong.into_iter().chain(strain.into_iter().flatten()).next()).map(str::to_owned)
}

fn ticks(seconds: f32) -> u32 {
    (f64::from(seconds) / TICK).round() as u32
}

fn resolve(
    def: LivestockDef,
    sources: &LivestockSources<'_>,
    (source, errors): (&Path, &mut Vec<PackError>),
) -> Livestock {
    let mut foods = |list: Vec<IngredientDef>| -> BTreeSet<ItemId> {
        (list.into_iter())
            .filter_map(|food| ingredient(food, sources.names, source, errors))
            .flat_map(|food| food.items().to_vec())
            .collect()
    };
    let eats = foods(def.eats);
    let taming = def.taming.map(|taming| Taming {
        eats: foods(taming.eats),
        meals: taming.meals,
        rig: taming.rig,
        sits: taming.sits,
        heals: taming.heals,
        companion: taming.companion,
    });
    let mut told = |message: String| errors.push(PackError::invalid(source, message));
    let milk = def.milk.and_then(|milk| {
        Some(Milk {
            takes: item(&milk.takes, sources, &mut told)?,
            gives: item(&milk.gives, sources, &mut told)?,
            every: ticks(milk.every),
        })
    });
    if let Some(rig) = taming.as_ref().and_then(|taming| taming.rig.as_ref())
        && sources.rigs.key(rig).is_none()
    {
        told(format!("unknown rig `{rig}`"));
    }
    let lays = def.lays.and_then(|lays| {
        Some(Lays {
            item: item(&lays.item, sources, &mut told)?,
            count: lays.count,
            every: (ticks(lays.every.0), ticks(lays.every.1)),
        })
    });
    let hides = def.hides.iter().flat_map(|hides| &hides.kinds);
    let worn = hides.flat_map(|hide| [Some(&hide.skin), hide.young_skin.as_ref()]);
    for skin in worn.flatten() {
        if sources.skins.key(skin).is_none() {
            told(format!("unknown skin `{skin}`"));
        }
    }
    Livestock {
        eats,
        hides: def.hides,
        traits: def.traits,
        lays,
        taming,
        leashable: def.leashable,
        young: def.young.map(|young| Young {
            rig: (young.rig).and_then(|rig| {
                let found = sources.rigs.key(&rig);
                if found.is_none() {
                    told(format!("unknown rig `{rig}`"));
                }
                found
            }),
            scale: young.scale,
            grows: ticks(young.grows),
            meal: young.meal,
        }),
        breeding: def.breeding.map(|breeding| Breeding {
            ready: ticks(breeding.ready),
            rests: ticks(breeding.rests),
            within: breeding.within,
            most: breeding.most,
            around: breeding.around,
            xp: breeding.xp,
        }),
        coat: def.coat.and_then(|def| coat(def, sources, &mut told)),
        milk,
    }
}

fn item(
    id: &Identifier,
    sources: &LivestockSources<'_>,
    told: &mut impl FnMut(String),
) -> Option<ItemId> {
    let found = sources.names.items.key(id);
    if found.is_none() {
        told(format!("unknown item `{id}`"));
    }
    found
}

fn coat(
    def: CoatDef,
    sources: &LivestockSources<'_>,
    told: &mut impl FnMut(String),
) -> Option<Coat> {
    for rig in [Some(&def.rig), def.young_rig.as_ref()]
        .into_iter()
        .flatten()
    {
        if sources.rigs.key(rig).is_none() {
            told(format!("unknown rig `{rig}`"));
        }
    }
    for dye in def
        .colors
        .keys()
        .filter(|dye| sources.dyes.get(dye).is_none())
    {
        told(format!("unknown dye `{dye}`"));
    }
    let mut tools = sources.names.items.iter();
    let cuts = |item: &Item| item.tool.as_ref().is_some_and(|tool| tool.is(&def.tool));
    if !tools.any(|(_, _, item)| cuts(item)) {
        told(format!("no item is a `{}`", def.tool));
    }
    let colors: Vec<CoatColor> = (sources.dyes.iter())
        .filter_map(|dye| {
            let color = def.colors.get(&dye.id)?;
            let [red, green, blue, _] = dye.color.0;
            Some(CoatColor {
                dye: dye.id.clone(),
                dye_item: sources.names.items.key(&dye.item)?,
                color: [red, green, blue],
                gives: item(&color.gives, sources, told)?,
                natural: color.natural,
            })
        })
        .collect();
    let mut coat = Coat {
        rig: def.rig,
        young_rig: def.young_rig,
        colors,
        tool: def.tool,
        count: def.count,
        mixes: BTreeMap::new(),
    };
    coat.mixes = mixes(&coat, sources.recipes);
    (!coat.colors.is_empty()).then_some(coat)
}

/// The recipes of two dyes that make a third.
fn mixes(coat: &Coat, recipes: &Recipes) -> BTreeMap<(u8, u8), u8> {
    let dye = |ingredient: &Ingredient| match ingredient.items() {
        &[item] => coat.dyed_by(item),
        _ => None,
    };
    (recipes.iter())
        .filter_map(|(_, _, recipe)| {
            let RecipeShape::Shapeless(both) = &recipe.shape else {
                return None;
            };
            let [a, b] = both.as_slice() else {
                return None;
            };
            let (a, b) = (dye(a)?, dye(b)?);
            Some(((a.min(b), a.max(b)), coat.dyed_by(recipe.result)?))
        })
        .collect()
}

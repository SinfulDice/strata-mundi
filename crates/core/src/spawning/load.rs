//! Reading `spawn_categories/` and `creature_spawns/`: a file with a wrong value leaves the
//! one of the packs before; a rule that names nothing real is left out.

use super::refuge::load_refuge;
use super::{
    CreatureSpawnDef, Habitat, Helmets, MAX_AWAY, MAX_GROUP, MAX_SPREAD, SpawnCategory, SpawnRule,
    Spawning,
};
use crate::content::{
    Block, BlockId, Breathes, EntityType, EntityTypeId, EquipSlot, Item, ItemId, Registry,
};
use crate::coords::WORLD_HEIGHT;
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Ranked, Sourced};
use std::collections::BTreeSet;
use std::path::Path;

/// What rules name.
pub(crate) struct SpawnSources<'a> {
    pub blocks: &'a Registry<BlockId, Block>,
    pub entities: &'a Registry<EntityTypeId, EntityType>,
    pub items: &'a Registry<ItemId, Item>,
    pub biomes: BTreeSet<Identifier>,
    pub dimensions: BTreeSet<Identifier>,
}

pub(crate) fn load_spawning(
    packs: &PackSet,
    sources: &SpawnSources<'_>,
    errors: &mut Vec<PackError>,
) -> Spawning {
    let check = |_: &Identifier, def: &SpawnCategory| mistake_in_category(def).map_or(Ok(()), Err);
    let categories = packs.ranked_checked("spawn_categories", check, errors);
    let mut spawning = Spawning {
        categories: (categories.into_iter())
            .map(|ranked| (ranked.id, ranked.entry.value))
            .collect(),
        refuge: load_refuge(packs, sources.blocks, errors),
        ..Spawning::default()
    };
    // In the order of the packs: a species stays in the category the first one gave it.
    let check = |_: &Identifier, def: &CreatureSpawnDef| mistake_in_rule(def).map_or(Ok(()), Err);
    for Ranked { entry, .. } in packs.ranked_checked("creature_spawns", check, errors) {
        let Sourced { value, source } = entry;
        match resolve(value, &spawning, sources, (&source, errors)) {
            Ok(rule) => {
                spawning.species.insert(rule.kind, rule.category);
                spawning.rules.push(rule);
            }
            Err(message) => errors.push(PackError::invalid(&source, message)),
        }
    }
    spawning
}

fn mistake_in_category(def: &SpawnCategory) -> Option<String> {
    let mistake = if def.limit > 1000 {
        "limit must be at most 1000"
    } else if !(def.every == 0.0 || (0.05..=3600.0).contains(&def.every)) {
        "every must be 0, or from 0.05 to 3600 seconds"
    } else if !(0.0..=1.0).contains(&def.settles) {
        "settles must be between 0 and 1"
    } else if def.monsters && def.settles > 0.0 {
        "monsters do not settle: the player may wake among them"
    } else if def.wild.is_some_and(|wild| !wild.is_right()) {
        "wild: near from 0 to even, even from 0.01 to 1, built from 0 to 1"
    } else if def.apart.is_some_and(|share| !(0.0..=1.0).contains(&share)) {
        "apart must be between 0 and 1"
    } else if def.apart.is_some() && def.vanishes.is_none() {
        "apart needs vanishes: the ones too many on a side go away"
    } else if def.vanishes.is_some() && def.settles > 0.0 {
        "settles is for those who stay, not with vanishes: the land would soon be empty for good"
    } else if (def.vanishes).is_some_and(|v| {
        !(16.0..=v.beyond).contains(&v.from)
            || !(1.0..=3600.0).contains(&v.after)
            || !(16.0..=512.0).contains(&v.beyond)
            || v.misplaced
                .is_some_and(|after| !(1.0..=3600.0).contains(&after))
    }) {
        "vanishes: from at least 16 blocks and at most beyond, after and misplaced from 1 to 3600 seconds, \
         beyond at most 512 blocks"
    } else {
        return None;
    };
    Some(mistake.to_owned())
}

fn mistake_in_rule(def: &CreatureSpawnDef) -> Option<String> {
    let (near, far) = def.distance;
    let mistake = if !(1..=1000).contains(&def.weight) {
        "weight must be from 1 to 1000".to_owned()
    } else if def.light.0 > def.light.1 || def.light.1 > 15 {
        "light must go from the least to the most, 0 to 15".to_owned()
    } else if def.heights.0 > def.heights.1 || def.heights.0 < 0 || def.heights.1 >= WORLD_HEIGHT {
        format!(
            "heights must go from the lowest to the highest, 0 to {}",
            WORLD_HEIGHT - 1
        )
    } else if def.group.0 == 0 || def.group.0 > def.group.1 || def.group.1 > MAX_GROUP {
        format!("group must go from the fewest to the most, 1 to {MAX_GROUP}")
    } else if !(0.0..=1.0).contains(&def.young) {
        "young must be a share from 0 to 1".to_owned()
    } else if def.spread > MAX_SPREAD || (def.group.1 > 1 && def.spread == 0) {
        format!("spread must be from 1 to {MAX_SPREAD} blocks for a group")
    } else if !(8.0..far).contains(&near) || !(8.0..=MAX_AWAY).contains(&far) {
        format!("distance must go from the nearest to the farthest, 8 to {MAX_AWAY} blocks")
    } else if !is_share(&def.helmets) {
        "the shares of the helmets must be from 0 to 1 together".to_owned()
    } else if def.habitat == Habitat::Water && !def.on.is_empty() {
        "`on` is for creatures of the ground".to_owned()
    } else {
        return None;
    };
    Some(mistake)
}

fn is_share(helmets: &[(Identifier, f32)]) -> bool {
    let shares = || helmets.iter().map(|(_, share)| *share);
    shares().all(|share| share >= 0.0) && shares().sum::<f32>() <= 1.0
}

fn helmets(def: &CreatureSpawnDef, items: &Registry<ItemId, Item>) -> Result<Helmets, String> {
    let helmet = |(name, share): &(Identifier, f32)| {
        let item = items.key(name).filter(|&item| {
            (items.get(item)).is_some_and(|item| item.equip == Some(EquipSlot::Head))
        });
        item.map(|item| (item, *share))
            .ok_or_else(|| format!("`{name}` is not worn on the head"))
    };
    let all: Result<_, String> = def.helmets.iter().map(helmet).collect();
    all.map(Helmets)
}

fn resolve(
    def: CreatureSpawnDef,
    spawning: &Spawning,
    sources: &SpawnSources<'_>,
    (source, errors): (&Path, &mut Vec<PackError>),
) -> Result<SpawnRule, String> {
    let creature = &def.creature;
    let kind = sources.entities.key(creature);
    let mob = kind.and_then(|kind| sources.entities.get(kind)?.mob);
    let (Some(kind), Some(mob)) = (kind, mob) else {
        return Err(format!("unknown creature `{creature}`"));
    };
    if mob.breathes == Breathes::Water && def.habitat != Habitat::Water {
        return Err(format!(
            "`{creature}` breathes water: its habitat must be Water"
        ));
    }
    let named = |(id, _): &(Identifier, SpawnCategory)| *id == def.category;
    let category = (spawning.categories.iter().position(named))
        .ok_or_else(|| format!("unknown spawn category `{}`", def.category))?;
    if (spawning.category_of(kind)).is_some_and(|other| other != category) {
        return Err(format!("`{creature}` already has another category"));
    }
    let vanishes = (spawning.category(category)).and_then(|category| category.vanishes);
    if vanishes.is_some_and(|vanishing| def.distance.1 >= vanishing.beyond) {
        return Err("it would vanish at once: distance reaches `beyond` of its category".into());
    }
    // One name wrong is told and passed over, but no list becomes « anywhere » that way.
    let mut known = |what: &str, names: &[Identifier], exists: &dyn Fn(&Identifier) -> bool| {
        let (found, lost): (Vec<_>, Vec<_>) = names.iter().cloned().partition(|name| exists(name));
        for name in &lost {
            let message = format!("unknown {what} `{name}`");
            errors.push(PackError::invalid(source, message));
        }
        match found.is_empty() && !lost.is_empty() {
            true => Err(format!("no {what} left for it to appear in")),
            false => Ok(found),
        }
    };
    let dimensions = known("dimension", &def.dimensions, &|id| {
        sources.dimensions.contains(id)
    })?;
    let biomes = known("biome", &def.biomes, &|id| sources.biomes.contains(id))?;
    let on = known("block", &def.on, &|id| sources.blocks.key(id).is_some())?;
    Ok(SpawnRule {
        kind,
        category,
        helmets: helmets(&def, sources.items)?,
        on: on.iter().filter_map(|id| sources.blocks.key(id)).collect(),
        def: CreatureSpawnDef {
            dimensions,
            biomes,
            ..def
        },
    })
}

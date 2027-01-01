//! Reading `advancements/` and `advancement_tabs/`: names resolved, parents checked
//! (known, in the same tab, no cycle), the broken entries reported and left out.

use super::resolve::{AdvancementSources, CriterionDef, Resolver, RewardDef};
use super::{Advancement, AdvancementTab, Advancements, Criterion};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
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
    // A picture missing is told, and takes nothing away: others may follow from it.
    let icon =
        (resolver.item(&def.icon)).or_else(|| known.items.iter().next().map(|(key, ..)| key));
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

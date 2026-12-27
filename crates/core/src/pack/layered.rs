use super::{PackError, PackSet, category_files, read_ron};
use crate::id::Identifier;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// An entry and the file it came from (for error messages and the wiki).
#[derive(Debug, Clone)]
pub struct Sourced<T> {
    pub value: T,
    pub source: PathBuf,
}

/// `remove.ron`: entries of lower-priority packs to delete, by category.
/// `{ "blocks": ["strata:sand"], "textures": [] }`
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(transparent)]
pub struct Removals(HashMap<String, Vec<Identifier>>);

/// Categories `remove.ron` may name.
pub const REMOVABLE: [&str; 44] = [
    "blocks",
    "items",
    "textures",
    "biomes",
    "features",
    "dimensions",
    "entities",
    "minds",
    "mind_changes",
    "creature_spawns",
    "livestock",
    "regrowth",
    "spawn_categories",
    "models",
    "rigs",
    "skins",
    "skin_parts",
    "skin_colors",
    "animations",
    "grips",
    "worn_looks",
    "dyeing",
    "particles",
    "loot_tables",
    "tags",
    "recipes",
    "cooking",
    "stonecutting",
    "fuels",
    "furnace_tiers",
    "tiers",
    "armor_weights",
    "upgrade_slots",
    "upgrades",
    "item_stats",
    "sets",
    "bench_recipes",
    "benches",
    "block_forms",
    "block_families",
    "dyes",
    "banner_patterns",
    "loadouts",
    "test_worlds",
];

impl Removals {
    pub fn unknown_categories(&self) -> impl Iterator<Item = &str> {
        self.0
            .keys()
            .map(String::as_str)
            .filter(|c| !REMOVABLE.contains(c))
    }

    pub fn get(&self, category: &str) -> &[Identifier] {
        self.0.get(category).map_or(&[], Vec::as_slice)
    }
}

/// A category read through every pack.
#[derive(Debug)]
pub struct Layers<T> {
    pub entries: BTreeMap<Identifier, Sourced<T>>,
    /// Entries a `remove.ron` (its path) took away and no later pack wrote again.
    pub removed: BTreeMap<Identifier, PathBuf>,
    /// Those of `removed`, or removed too early, that did not exist.
    pub missing: Vec<(Identifier, PathBuf)>,
}

/// An entry, its name, and the place of its pack in the order of priority.
#[derive(Debug)]
pub struct Ranked<T> {
    pub rank: usize,
    pub id: Identifier,
    pub entry: Sourced<T>,
}

/// What the entries of `PackSet::ranked` name: twice the same thing in one pack leaves the
/// choice to the names of the files, and is told.
#[derive(Debug, Default)]
pub struct Claims(HashSet<(usize, String)>);

impl Claims {
    pub fn claim(&mut self, rank: usize, what: String, source: &Path, errors: &mut Vec<PackError>) {
        let message = format!("{what} is already named by another file of this pack");
        if !self.0.insert((rank, what)) {
            errors.push(PackError::invalid(source, message));
        }
    }
}

impl PackSet {
    /// Reads `category` in every pack, in priority order: later packs replace or remove
    /// earlier entries. Broken files are reported and skipped.
    pub fn layered<T: DeserializeOwned>(
        &self,
        category: &str,
        errors: &mut Vec<PackError>,
    ) -> BTreeMap<Identifier, Sourced<T>> {
        self.layered_over(category, BTreeMap::new(), errors)
    }

    /// `layered`, in the order of the packs they come from, with the rank of each: for
    /// entries that name the things they are for, so that the last pack has the last word.
    pub fn ranked<T: DeserializeOwned>(
        &self,
        category: &str,
        errors: &mut Vec<PackError>,
    ) -> Vec<Ranked<T>> {
        self.ranked_checked(category, |_, _| Ok(()), errors)
    }

    /// `ranked`, with the entries `check` refuses left out as in `checked`.
    pub fn ranked_checked<T: DeserializeOwned>(
        &self,
        category: &str,
        check: impl Fn(&Identifier, &T) -> Result<(), String>,
        errors: &mut Vec<PackError>,
    ) -> Vec<Ranked<T>> {
        let packs = self.packs();
        let rank = |source: &Path| packs.iter().rposition(|p| source.starts_with(&p.root));
        let Layers {
            entries, missing, ..
        } = self.checked(category, BTreeMap::new(), check, errors);
        errors.extend((missing.iter()).map(|(id, file)| nothing_to_remove(category, id, file)));
        let mut ranked: Vec<_> = (entries.into_iter())
            .map(|(id, entry)| Ranked {
                rank: rank(&entry.source).unwrap_or(0),
                id,
                entry,
            })
            .collect();
        ranked.sort_by_key(|ranked| ranked.rank);
        ranked
    }

    /// `layered`, over the entries `base` made beforehand.
    pub fn layered_over<T: DeserializeOwned>(
        &self,
        category: &str,
        base: BTreeMap<Identifier, Sourced<T>>,
        errors: &mut Vec<PackError>,
    ) -> BTreeMap<Identifier, Sourced<T>> {
        let Layers {
            entries, missing, ..
        } = self.layers(category, base, errors);
        errors.extend((missing.iter()).map(|(id, file)| nothing_to_remove(category, id, file)));
        entries
    }

    /// `layered_over`, leaving the caller to report the removals of nothing.
    pub fn layers<T: DeserializeOwned>(
        &self,
        category: &str,
        base: BTreeMap<Identifier, Sourced<T>>,
        errors: &mut Vec<PackError>,
    ) -> Layers<T> {
        self.checked(category, base, |_, _| Ok(()), errors)
    }

    /// `layers`, where an entry `check` refuses is reported and leaves the one of the packs
    /// before.
    pub fn checked<T: DeserializeOwned>(
        &self,
        category: &str,
        base: BTreeMap<Identifier, Sourced<T>>,
        check: impl Fn(&Identifier, &T) -> Result<(), String>,
        errors: &mut Vec<PackError>,
    ) -> Layers<T> {
        let mut entries = base;
        let (mut removed, mut missing) = (BTreeMap::new(), Vec::new());
        for pack in self.packs() {
            for (id, source) in category_files(pack, category, "ron", errors) {
                let read = read_ron::<T>(&source).and_then(|value| {
                    let checked = check(&id, &value).map(|()| value);
                    checked.map_err(|message| PackError::invalid(&source, message))
                });
                match read {
                    Ok(value) => {
                        removed.remove(&id);
                        entries.insert(id, Sourced { value, source });
                    }
                    Err(error) => errors.push(error),
                }
            }
            let file = pack.root.join("remove.ron");
            for id in pack.removals.get(category) {
                if entries.remove(id).is_none() {
                    missing.push((id.clone(), file.clone()));
                }
                removed.insert(id.clone(), file.clone());
            }
        }
        Layers {
            entries,
            removed,
            missing,
        }
    }
}

pub(crate) fn nothing_to_remove(category: &str, id: &Identifier, file: &Path) -> PackError {
    let message = format!("cannot remove `{id}`: no such entry in `{category}`");
    PackError::invalid(file, message)
}

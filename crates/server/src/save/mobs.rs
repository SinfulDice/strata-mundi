//! `mobs/<namespace>/<dimension>/r.<x>.<z>.ron`: the creatures of a 32×32 area, by the
//! column they stand in. Those of loaded columns live in the game; the others wait here.
//! A world saved before creatures existed simply has no such file.

use super::region::{copy_aside, locate, region_path, set_aside};
use super::{SaveError, SavedData, write_atomic};
use ron::value::RawValue;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use strata_core::coords::ColumnPos;
use strata_core::id::Identifier;
use strata_core::survival::StatusEffects;

const FORMAT: u32 = 1;

/// A creature by species identifier, so a world survives packs being added or reordered.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename = "Mob")]
pub struct SavedMob {
    pub kind: Identifier,
    /// Bottom centre.
    pub position: [f64; 3],
    #[serde(default)]
    pub velocity: [f64; 3],
    #[serde(default)]
    pub yaw: f32,
    pub health: f32,
    /// Ticks lived.
    #[serde(default)]
    pub age: u32,
    /// Its size over that of its species.
    #[serde(default = "full_size")]
    pub scale: f32,
    /// The size it is to take as soon as there is room.
    #[serde(default)]
    pub growing: Option<f32>,
    #[serde(default)]
    pub flying: bool,
    /// Ticks without what it breathes.
    #[serde(default)]
    pub breathless: u32,
    #[serde(default)]
    pub effects: StatusEffects,
    /// What else is known of it (its owner, its name…), kept as it is when nothing in
    /// this version or these packs reads it.
    #[serde(default)]
    pub data: SavedData,
}

fn full_size() -> f32 {
    1.0
}

/// Written with `SavedMob`s, read first as text: one that cannot be read costs no other.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename = "Mobs")]
struct MobFile<M> {
    format: u32,
    columns: Vec<MobColumn<M>>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename = "Column")]
struct MobColumn<M> {
    x: i32,
    z: i32,
    mobs: Vec<M>,
}

type Region = (i32, i32);
type Columns = BTreeMap<(i32, i32), Vec<SavedMob>>;

/// The creatures of the columns not loaded, written region by region on `flush`. Without
/// a folder (benchmarks, tests) they are only remembered until the world closes.
#[derive(Default)]
pub struct MobStore {
    dir: Option<PathBuf>,
    regions: HashMap<Region, Columns>,
    /// Regions whose file no longer tells the truth.
    dirty: BTreeSet<Region>,
    /// Files that could not be read, or of a newer version: never overwritten.
    unreadable: HashSet<Region>,
}

impl MobStore {
    pub fn on_disk(dir: PathBuf) -> Self {
        Self {
            dir: Some(dir),
            ..Self::default()
        }
    }

    /// The creatures waiting in a column that is now loaded. Those of a species the packs
    /// no longer have go on waiting.
    pub fn take(&mut self, pos: ColumnPos, known: impl Fn(&Identifier) -> bool) -> Vec<SavedMob> {
        let region = locate(pos).0;
        let columns = self.region(region);
        let Some(waiting) = columns.remove(&(pos.x, pos.z)) else {
            return Vec::new();
        };
        let (awake, lost): (Vec<_>, Vec<_>) = (waiting.into_iter()).partition(|m| known(&m.kind));
        if let Some(mob) = lost.first() {
            let (count, kind) = (lost.len(), &mob.kind);
            tracing::warn!(?pos, count, %kind, "creatures of unknown species kept aside");
            columns.insert((pos.x, pos.z), lost);
        }
        if !awake.is_empty() {
            self.dirty.insert(region);
        }
        awake
    }

    pub fn put(&mut self, pos: ColumnPos, mob: SavedMob) {
        let region = locate(pos).0;
        let columns = self.region(region);
        columns.entry((pos.x, pos.z)).or_default().push(mob);
        self.dirty.insert(region);
    }

    /// Writes every region that changed, with the creatures of the loaded columns
    /// (`awake`), each atomically. A region that fails stays to be written by the next
    /// flush. Returns the first error.
    pub fn flush(&mut self, awake: Vec<(ColumnPos, SavedMob)>) -> Result<(), SaveError> {
        let Some(dir) = self.dir.clone() else {
            return Ok(());
        };
        let mut living: BTreeMap<Region, Columns> = BTreeMap::new();
        for (pos, mob) in awake {
            let columns = living.entry(locate(pos).0).or_default();
            columns.entry((pos.x, pos.z)).or_default().push(mob);
        }
        let mut changed = std::mem::take(&mut self.dirty);
        changed.extend(living.keys().copied());
        let mut first_error = None;
        for region in changed {
            let here = living.get(&region);
            if let Err(error) = self.write(&dir, region, here) {
                first_error.get_or_insert(error);
                self.dirty.insert(region);
            }
            if here.is_some() {
                // They will have moved by the next one.
                self.dirty.insert(region);
            }
        }
        let (dirty, unreadable) = (&self.dirty, &self.unreadable);
        self.regions
            .retain(|region, _| dirty.contains(region) || unreadable.contains(region));
        first_error.map_or(Ok(()), Err)
    }

    fn write(
        &mut self,
        dir: &Path,
        region: Region,
        living: Option<&Columns>,
    ) -> Result<(), SaveError> {
        let path = region_path(dir, region, "ron");
        let mut columns = self.region(region).clone();
        if self.unreadable.contains(&region) {
            let message = "unreadable creatures file kept untouched";
            return Err(SaveError::format(&path, message));
        }
        for (pos, mobs) in living.into_iter().flatten() {
            columns.entry(*pos).or_default().extend(mobs.clone());
        }
        if columns.is_empty() {
            return match std::fs::remove_file(&path) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(SaveError::io(&path, e)),
                _ => Ok(()),
            };
        }
        let columns = columns.into_iter();
        let file = MobFile {
            format: FORMAT,
            columns: columns
                .map(|((x, z), mobs)| MobColumn { x, z, mobs })
                .collect(),
        };
        // Compact: these files are written at every save.
        let text = ron::ser::to_string(&file).map_err(|e| SaveError::format(&path, e))?;
        std::fs::create_dir_all(dir).map_err(|e| SaveError::io(dir, e))?;
        write_atomic(&path, text.as_bytes()).map_err(|e| SaveError::io(&path, e))
    }

    fn region(&mut self, region: Region) -> &mut Columns {
        if !self.regions.contains_key(&region)
            && let Some(dir) = &self.dir
        {
            let columns = read(dir, region).unwrap_or_else(|error| {
                tracing::error!(%error, "creatures unreadable: their file will not be overwritten");
                self.unreadable.insert(region);
                Columns::default()
            });
            self.regions.insert(region, columns);
        }
        self.regions.entry(region).or_default()
    }
}

/// Only the version, readable whatever the rest of the file looks like.
#[derive(Deserialize)]
#[serde(rename = "Mobs")]
struct FormatOnly {
    format: u32,
}

/// A missing file holds nobody; a damaged one is set aside. One that cannot be read at
/// all or copied, or of a newer version, is an error: it must not be replaced.
fn read(dir: &Path, region: Region) -> Result<Columns, SaveError> {
    let path = region_path(dir, region, "ron");
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Columns::default()),
        Err(e) => return Err(SaveError::io(&path, e)),
    };
    if let Ok(FormatOnly { format }) = ron::from_str(&text)
        && format > FORMAT
    {
        let message = format!("format {format} is newer than {FORMAT}");
        return Err(SaveError::format(&path, message));
    }
    let Ok(file) = ron::from_str::<MobFile<Box<RawValue>>>(&text) else {
        set_aside(&path);
        return Ok(Columns::default());
    };
    let mut lost = 0;
    let columns = (file.columns.into_iter()).map(|column| {
        let read: Vec<SavedMob> = (column.mobs.iter())
            .filter_map(|mob| mob.into_rust().ok())
            .collect();
        lost += column.mobs.len() - read.len();
        ((column.x, column.z), read)
    });
    let columns = columns.collect();
    if lost > 0 {
        tracing::error!(
            lost,
            "creatures unreadable: left out, with a copy of their file"
        );
        copy_aside(&path)?;
    }
    Ok(columns)
}

#[cfg(test)]
#[path = "mobs_tests.rs"]
mod tests;

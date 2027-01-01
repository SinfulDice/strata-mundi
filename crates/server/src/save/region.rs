//! Region files: the modified columns of a 32×32 area, each compressed on its own.
//! Unmodified columns are never written: the generator rebuilds them from the seed.

use super::SaveError;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use strata_core::chunk::Column;
use strata_core::content::{Block, BlockId, Registry};
use strata_core::coords::ColumnPos;
use strata_core::files::write_atomic;
use strata_core::id::Identifier;

pub const REGION_SIZE: i32 = 32;
const MAGIC: &[u8; 4] = b"SMRG";
const ZSTD_LEVEL: i32 = 3;
/// Largest decompressed column accepted (a full column with 16-bit indices is ~300 KB):
/// a damaged or hostile file cannot make the game allocate more.
const MAX_COLUMN_BYTES: usize = 4 << 20;

/// Text identifiers of the blocks, both ways: files store identifiers, never numbers
/// (numeric ids change when packs change).
#[derive(Debug)]
pub struct BlockNames {
    names: Vec<Identifier>,
    ids: HashMap<Identifier, BlockId>,
}

impl BlockNames {
    pub fn new(blocks: &Registry<BlockId, Block>) -> Self {
        let names: Vec<Identifier> = blocks.iter().map(|(_, id, _)| id.clone()).collect();
        let ids = blocks
            .iter()
            .map(|(key, id, _)| (id.clone(), key))
            .collect();
        Self { names, ids }
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct RegionFile {
    /// Key: `z * 32 + x` inside the region; value: zstd-compressed `StoredColumn`.
    columns: BTreeMap<u16, Vec<u8>>,
}

#[derive(Debug, Serialize, Deserialize)]
struct StoredColumn {
    /// Block identifiers; the column's ids are indices into this list.
    blocks: Vec<Identifier>,
    column: Column,
}

/// Saved columns, kept compressed in memory and written region by region on `flush`.
/// Without a folder (benchmarks, tests) it only remembers changes until the world closes.
pub struct RegionStore {
    dir: Option<PathBuf>,
    names: Arc<BlockNames>,
    regions: HashMap<(i32, i32), RegionFile>,
    dirty: HashSet<(i32, i32)>,
    /// Region files that exist but could not be read: never overwritten.
    unreadable: HashSet<(i32, i32)>,
    /// Damaged columns already reported, generated again instead.
    damaged: HashSet<ColumnPos>,
}

impl RegionStore {
    pub fn on_disk(dir: PathBuf, names: Arc<BlockNames>) -> Self {
        Self {
            dir: Some(dir),
            ..Self::in_memory(names)
        }
    }

    pub fn in_memory(names: Arc<BlockNames>) -> Self {
        Self {
            dir: None,
            names,
            regions: HashMap::new(),
            dirty: HashSet::new(),
            unreadable: HashSet::new(),
            damaged: HashSet::new(),
        }
    }

    /// Whether a usable saved version of the column exists.
    pub fn has(&mut self, pos: ColumnPos) -> bool {
        let (region, key) = locate(pos);
        !self.damaged.contains(&pos) && self.region(region).columns.contains_key(&key)
    }

    /// The saved version of a column, if any. Damaged data is reported and ignored.
    pub fn load(&mut self, pos: ColumnPos) -> Option<Column> {
        if self.damaged.contains(&pos) {
            return None;
        }
        let (region, key) = locate(pos);
        let names = Arc::clone(&self.names);
        let bytes = self.region(region).columns.get(&key)?;
        match decode(bytes, &names).filter(|column| column.pos == pos) {
            Some(column) => Some(column),
            None => {
                tracing::error!(?pos, "saved column is damaged: generated again");
                self.damaged.insert(pos);
                None
            }
        }
    }

    /// Keeps a modified column, to be written by the next `flush`.
    pub fn store(&mut self, column: &Column) {
        let Some(bytes) = encode(column, &self.names) else {
            tracing::error!(pos = ?column.pos, "column could not be encoded");
            return;
        };
        let (region, key) = locate(column.pos);
        self.region(region).columns.insert(key, bytes);
        self.dirty.insert(region);
    }

    /// Writes every changed region, each atomically. A region that fails stays to be
    /// written by the next flush; the others are written anyway. Returns the first error.
    pub fn flush(&mut self) -> Result<(), SaveError> {
        let Some(dir) = self.dir.clone() else {
            return Ok(());
        };
        let mut first_error = None;
        for region in self.dirty.clone() {
            match self.write_region(&dir, region) {
                Ok(()) => {
                    self.dirty.remove(&region);
                }
                Err(error) => {
                    first_error.get_or_insert(error);
                }
            }
        }
        first_error.map_or(Ok(()), Err)
    }

    fn write_region(&self, dir: &Path, region: (i32, i32)) -> Result<(), SaveError> {
        let path = region_path(dir, region, "region");
        if self.unreadable.contains(&region) {
            return Err(SaveError::format(
                &path,
                "unreadable region file kept untouched",
            ));
        }
        let Some(file) = self.regions.get(&region) else {
            return Ok(());
        };
        let mut bytes = MAGIC.to_vec();
        bytes.extend(postcard::to_stdvec(file).map_err(|e| SaveError::format(&path, e))?);
        write_atomic(&path, &bytes).map_err(|e| SaveError::io(&path, e))
    }

    fn region(&mut self, region: (i32, i32)) -> &mut RegionFile {
        if !self.regions.contains_key(&region)
            && let Some(dir) = &self.dir
        {
            let file = read_region(dir, region).unwrap_or_else(|error| {
                tracing::error!(%error, "region file unreadable: it will not be overwritten");
                self.unreadable.insert(region);
                RegionFile::default()
            });
            self.regions.insert(region, file);
        }
        self.regions.entry(region).or_default()
    }
}

pub(super) fn locate(pos: ColumnPos) -> ((i32, i32), u16) {
    let region = (pos.x.div_euclid(REGION_SIZE), pos.z.div_euclid(REGION_SIZE));
    let local = pos.z.rem_euclid(REGION_SIZE) * REGION_SIZE + pos.x.rem_euclid(REGION_SIZE);
    (region, local as u16)
}

pub(super) fn region_path(dir: &Path, (x, z): (i32, i32), extension: &str) -> PathBuf {
    dir.join(format!("r.{x}.{z}.{extension}"))
}

/// A missing file is an empty region; a damaged one is set aside (`.damaged`) so that
/// saving does not overwrite what might still be recovered by hand. A file that cannot
/// be read at all (permissions, disk error) is an error: it must not be replaced.
fn read_region(dir: &Path, region: (i32, i32)) -> Result<RegionFile, SaveError> {
    let path = region_path(dir, region, "region");
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(RegionFile::default());
        }
        Err(error) => return Err(SaveError::io(&path, error)),
    };
    let parsed = bytes
        .strip_prefix(MAGIC)
        .and_then(|body| postcard::from_bytes(body).ok());
    Ok(parsed.unwrap_or_else(|| {
        set_aside(&path);
        RegionFile::default()
    }))
}

/// A damaged file, renamed so that it may still be recovered by hand.
pub(super) fn set_aside(path: &Path) {
    let aside = unused_name(path);
    tracing::error!(path = %path.display(), aside = %aside.display(), "damaged file set aside");
    if let Err(error) = std::fs::rename(path, &aside) {
        tracing::error!(%error, "it could not be renamed");
    }
}

/// Keeps a copy of a file about to lose what could not be read in it.
pub(super) fn copy_aside(path: &Path) -> Result<(), SaveError> {
    let aside = unused_name(path);
    let copied = std::fs::copy(path, &aside);
    copied.map(|_| ()).map_err(|e| SaveError::io(&aside, e))
}

/// `.damaged`, then `.damaged2`…: the copies made before stay.
fn unused_name(path: &Path) -> PathBuf {
    let mut aside = path.with_extension("damaged");
    let mut number = 1;
    while aside.exists() {
        number += 1;
        aside.set_extension(format!("damaged{number}"));
    }
    aside
}

fn encode(column: &Column, names: &BlockNames) -> Option<Vec<u8>> {
    let mut used: Vec<BlockId> = column
        .sections()
        .iter()
        .flat_map(|s| s.palette().iter().copied())
        .collect();
    used.sort_unstable();
    used.dedup();
    let local = |id: BlockId| BlockId(used.binary_search(&id).unwrap_or(0) as u16);
    let stored = StoredColumn {
        blocks: used
            .iter()
            .map(|id| names.names.get(usize::from(id.0)).cloned())
            .collect::<Option<_>>()?,
        column: column.remapped(local)?,
    };
    let raw = postcard::to_stdvec(&stored).ok()?;
    zstd::encode_all(raw.as_slice(), ZSTD_LEVEL).ok()
}

/// Blocks that no longer exist (pack removed) become air.
fn decode(bytes: &[u8], names: &BlockNames) -> Option<Column> {
    let raw = zstd::bulk::decompress(bytes, MAX_COLUMN_BYTES).ok()?;
    let stored: StoredColumn = postcard::from_bytes(&raw).ok()?;
    let current: Vec<BlockId> = stored
        .blocks
        .iter()
        .map(|id| names.ids.get(id).copied().unwrap_or(BlockId::AIR))
        .collect();
    stored.column.remapped(|local| {
        current
            .get(usize::from(local.0))
            .copied()
            .unwrap_or(BlockId::AIR)
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn names(ids: &[&str]) -> Arc<BlockNames> {
        let mut blocks = Registry::default();
        for id in ids {
            blocks.insert(id.parse().unwrap(), Block::air());
        }
        Arc::new(BlockNames::new(&blocks))
    }

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("strata-region-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn a_modified_column_survives_saving_and_loading() {
        let dir = temp("round-trip");
        let pos = ColumnPos { x: -33, z: 70 };
        let mut column = Column::empty(pos);
        column.set(3, 100, 4, BlockId(1));
        column.set(15, 0, 15, BlockId(2));
        let mut store = RegionStore::on_disk(dir.clone(), names(&["a:air", "a:stone", "a:dirt"]));
        store.store(&column);
        store.flush().unwrap();
        let mut reopened =
            RegionStore::on_disk(dir.clone(), names(&["a:air", "a:stone", "a:dirt"]));
        assert_eq!(reopened.load(pos), Some(column));
        assert_eq!(reopened.load(ColumnPos { x: -34, z: 70 }), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_head_comes_back_turned_as_it_was() {
        let dir = temp("heads");
        let packs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = strata_core::pack::PackSet::discover(&packs, &mut Vec::new());
        let content = strata_core::content::Content::load(&packs, &Default::default()).0;
        let names = Arc::new(BlockNames::new(&content.blocks));
        let pos = ColumnPos { x: 0, z: 0 };
        let mut column = Column::empty(pos);
        let wolf = "strata:wolf_head".parse().unwrap();
        let first = content.blocks.key(&wolf).unwrap();
        let form = content.blocks.get(first).unwrap().form.unwrap();
        for state in 0..form.kind.states() {
            column.set(3, 60 + i32::from(state), 4, form.with(state));
        }
        let mut store = RegionStore::on_disk(dir.clone(), Arc::clone(&names));
        store.store(&column);
        store.flush().unwrap();
        let mut reopened = RegionStore::on_disk(dir.clone(), names);
        assert_eq!(reopened.load(pos), Some(column));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn identifiers_survive_pack_changes() {
        let dir = temp("packs");
        let pos = ColumnPos { x: 1, z: 2 };
        let mut column = Column::empty(pos);
        column.set(0, 10, 0, BlockId(1));
        column.set(1, 10, 0, BlockId(2));
        let mut store = RegionStore::on_disk(dir.clone(), names(&["a:air", "a:stone", "a:gone"]));
        store.store(&column);
        store.flush().unwrap();
        let mut reordered =
            RegionStore::on_disk(dir.clone(), names(&["a:air", "b:new", "a:stone"]));
        let loaded = reordered.load(pos).unwrap();
        assert_eq!(loaded.get(0, 10, 0), BlockId(2), "stone found by name");
        assert_eq!(
            loaded.get(1, 10, 0),
            BlockId::AIR,
            "removed block becomes air"
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_failed_flush_keeps_the_region_for_the_next_one() {
        let dir = temp("failed");
        let blocker = dir.join("r.0.0.region.tmp");
        std::fs::create_dir_all(&blocker).unwrap();
        let mut store = RegionStore::on_disk(dir.clone(), names(&["a:air", "a:stone"]));
        let mut column = Column::empty(ColumnPos { x: 0, z: 0 });
        column.set(0, 0, 0, BlockId(1));
        store.store(&column);
        assert!(
            store.flush().is_err(),
            "the temporary file cannot be created"
        );
        std::fs::remove_dir(&blocker).unwrap();
        store.flush().unwrap();
        assert!(dir.join("r.0.0.region").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_damaged_region_is_set_aside() {
        let dir = temp("damaged");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(region_path(&dir, (0, 0), "region"), b"SMRG garbage").unwrap();
        let mut store = RegionStore::on_disk(dir.clone(), names(&["a:air"]));
        assert_eq!(store.load(ColumnPos { x: 0, z: 0 }), None);
        assert!(dir.join("r.0.0.damaged").is_file());
        std::fs::remove_dir_all(dir).unwrap();
    }
}

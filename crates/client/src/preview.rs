//! Dioramas from `assets/scenes/`: `preview.ron`, shown until the generated world exists
//! and in texture sheets, and the scenes of `--scene` captures (edits and liquid ticks
//! simulated before the capture).

use crate::world::ClientWorld;
use glam::DVec3;
use serde::Deserialize;
use std::path::Path;
use std::sync::Arc;
use strata_core::banner::{BannerLayer, BannerLayers};
use strata_core::content::{BlockId, Content};
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::pack::{PackError, read_ron};
use strata_core::physics::TICK;
use strata_core::sign_text::SignText;
use strata_core::updates::{BlockAccess, BlockUpdates, FluidSettings, UpdateRules};
use strata_protocol::{BlockDisplay, EntityAction, EntityState, Looks, NetEntity, Posture};

#[derive(Debug, Deserialize)]
struct SceneFile {
    fills: Vec<Fill>,
    /// Entities shown as they are (a boat on a pond).
    #[serde(default)]
    entities: Vec<SceneEntity>,
    /// What signs say and what stands on shelves and in pots, by position.
    #[serde(default)]
    signs: Vec<(Corner, Vec<String>)>,
    #[serde(default)]
    shown: Vec<(Corner, Vec<Option<Identifier>>)>,
    /// Patterns and dyes of the banners, the lowest first.
    #[serde(default)]
    banners: Vec<(Corner, Vec<(Identifier, Identifier)>)>,
    /// Changes made after the fills, which wake the liquids around them (a breach).
    #[serde(default)]
    edits: Vec<Fill>,
    /// Liquid ticks simulated after the edits, so a capture shows the flow.
    #[serde(default)]
    ticks: u32,
}

#[derive(Debug, Deserialize)]
struct SceneEntity {
    kind: Identifier,
    position: (f64, f64, f64),
    #[serde(default)]
    yaw: f32,
    /// What an item lying on the ground shows.
    #[serde(default)]
    item: Option<Identifier>,
    /// A creature arriving at `position`, in blocks per second.
    #[serde(default)]
    speed: f64,
    /// A creature's size over that of its model.
    #[serde(default = "one")]
    scale: f32,
    /// Drawn with the model of its young.
    #[serde(default)]
    young: bool,
    /// It has an owner.
    #[serde(default)]
    tame: bool,
    /// The dye its coat has the colour of; without one, it is shorn.
    #[serde(default)]
    coat: Option<Identifier>,
    #[serde(default)]
    posture: Posture,
    /// Where it looks: yaw in the world and pitch, in radians.
    #[serde(default)]
    look: Option<(f32, f32)>,
    /// What it did this many seconds before the capture.
    #[serde(default)]
    action: Option<(EntityAction, f64)>,
}

fn one() -> f32 {
    1.0
}

impl SceneEntity {
    /// Where it is `ticks` before the capture.
    fn place(&self, ticks: u32) -> DVec3 {
        let (sin, cos) = f64::from(self.yaw).sin_cos();
        let covered = self.speed * f64::from(ticks) * TICK;
        DVec3::from(self.position) - DVec3::new(sin, 0.0, -cos) * covered
    }
}

/// Ticks played by the creatures of a scene before its capture.
const REHEARSAL: u32 = 40;

#[derive(Debug, Deserialize)]
struct Fill {
    from: (i32, i32, i32),
    to: (i32, i32, i32),
    block: Identifier,
}

/// Fills are applied in order; later ones overwrite earlier ones.
pub fn load_preview(path: &Path, content: &Content) -> Result<ClientWorld, PackError> {
    let file: SceneFile = read_ron(path)?;
    let mut world = ClientWorld::default();
    let mut bounds = Bounds::default();
    for fill in &file.fills {
        let block = fill_block(path, content, fill)?;
        bounds.include(fill);
        for (x, y, z) in fill.cells() {
            world.set_block(x, y, z, block);
        }
    }
    let mut scene = SceneAccess {
        world: &mut world,
        bounds,
    };
    simulate(&mut scene, path, content, &file.edits, file.ticks)?;
    show(&mut world, path, content, file.signs, file.shown)?;
    hang(&mut world, path, content, file.banners)?;
    for (index, entity) in file.entities.iter().enumerate() {
        let kind = content
            .entities
            .key(&entity.kind)
            .ok_or_else(|| PackError::invalid(path, format!("unknown entity `{}`", entity.kind)))?;
        let item = match &entity.item {
            Some(id) => Some(
                content
                    .items
                    .key(id)
                    .ok_or_else(|| PackError::invalid(path, format!("unknown item `{id}`")))?,
            ),
            None => None,
        };
        let (id, place) = (NetEntity(index as u64), entity.place(REHEARSAL));
        let state = EntityState {
            item,
            posture: entity.posture,
            scale: entity.scale,
            looks: Looks {
                young: entity.young,
                tame: entity.tame,
                coat: (entity.coat.as_ref())
                    .and_then(|dye| content.livestock.get(&kind)?.coat.as_ref()?.color_of(dye)),
                ..Looks::default()
            },
            ..EntityState::new(id, kind, place.to_array(), entity.yaw)
        };
        world.entities.spawn_from(state, content);
    }
    let creature = |entity: &SceneEntity| {
        let kind = content.entities.by_identifier(&entity.kind);
        kind.is_some_and(|kind| kind.rig.is_some())
    };
    if file.entities.iter().any(creature) {
        rehearse(&mut world, content, &file.entities);
    }
    Ok(world)
}

/// Creatures walk to their place, look and act like on the server's messages.
fn rehearse(world: &mut ClientWorld, content: &Content, entities: &[SceneEntity]) {
    for left in (0..REHEARSAL).rev() {
        for (index, entity) in entities.iter().enumerate() {
            let id = NetEntity(index as u64);
            (world.entities).moved(id, entity.place(left).to_array(), entity.yaw);
            if let Some((yaw, pitch)) = entity.look {
                world.entities.looked(id, yaw, pitch);
            }
            if let Some((action, before)) = entity.action
                && (before / TICK).round() as u32 == left + 1
            {
                world.entities.acted(id, action, content);
            }
        }
        world.entities.advance(TICK);
    }
}

fn show(
    world: &mut ClientWorld,
    path: &Path,
    content: &Content,
    signs: Vec<(Corner, Vec<String>)>,
    shown: Vec<(Corner, Vec<Option<Identifier>>)>,
) -> Result<(), PackError> {
    for ((x, y, z), lines) in signs {
        let mut lines = lines.into_iter();
        let text = SignText(std::array::from_fn(|_| lines.next().unwrap_or_default()));
        let display = BlockDisplay::Sign(text.cleaned());
        world.show(BlockPos::new(x, y, z), Some(display));
    }
    for ((x, y, z), items) in shown {
        let find = |id: Identifier| {
            let unknown = || PackError::invalid(path, format!("unknown item `{id}`"));
            content.items.key(&id).ok_or_else(unknown)
        };
        let items: Result<Vec<_>, _> = (items.into_iter())
            .map(|i| i.map(find).transpose())
            .collect();
        world.show(BlockPos::new(x, y, z), Some(BlockDisplay::Items(items?)));
    }
    Ok(())
}

fn hang(
    world: &mut ClientWorld,
    path: &Path,
    content: &Content,
    banners: Vec<(Corner, Vec<(Identifier, Identifier)>)>,
) -> Result<(), PackError> {
    for ((x, y, z), layers) in banners {
        let layer = |(pattern, dye)| BannerLayer { pattern, dye };
        let layers = BannerLayers(layers.into_iter().map(layer).collect());
        let known = content.banners.known(layers.clone());
        if known != layers {
            let message =
                format!("banner at ({x}, {y}, {z}): unknown pattern or dye, or too many layers");
            return Err(PackError::invalid(path, message));
        }
        world.show(BlockPos::new(x, y, z), Some(BlockDisplay::Banner(known)));
    }
    Ok(())
}

fn fill_block(path: &Path, content: &Content, fill: &Fill) -> Result<BlockId, PackError> {
    content
        .blocks
        .key(&fill.block)
        .ok_or_else(|| PackError::invalid(path, format!("unknown block `{}`", fill.block)))
}

impl Fill {
    fn cells(&self) -> impl Iterator<Item = (i32, i32, i32)> + use<> {
        let (from, to) = (self.from, self.to);
        (from.0..=to.0).flat_map(move |x| {
            (from.1..=to.1).flat_map(move |y| (from.2..=to.2).map(move |z| (x, y, z)))
        })
    }
}

/// The edits go through the server's block updates, then the liquids flow for `ticks`.
fn simulate(
    scene: &mut SceneAccess,
    path: &Path,
    content: &Content,
    edits: &[Fill],
    ticks: u32,
) -> Result<(), PackError> {
    let rules = Arc::new(UpdateRules::new(content));
    let mut updates = BlockUpdates::new(rules, FluidSettings::default());
    let mut changes = Vec::new();
    for edit in edits {
        let block = fill_block(path, content, edit)?;
        for (x, y, z) in edit.cells() {
            let pos = BlockPos::new(x, y, z);
            if !scene.bounds.contains(pos) {
                return Err(PackError::invalid(
                    path,
                    format!("edit at {x},{y},{z} outside the scene's fills"),
                ));
            }
            updates.set_block(scene, pos, block, &mut changes);
            changes.clear();
        }
    }
    for _ in 0..ticks {
        if updates.active() == 0 {
            break;
        }
        updates.tick(scene, &mut changes);
        changes.clear();
    }
    Ok(())
}

type Corner = (i32, i32, i32);

/// Box holding every fill (none before the first): liquids reaching its edge wait as at
/// unloaded columns.
#[derive(Default)]
struct Bounds(Option<(Corner, Corner)>);

impl Bounds {
    fn include(&mut self, fill: &Fill) {
        let (a, b) = (fill.from, fill.to);
        let low = (a.0.min(b.0), a.1.min(b.1), a.2.min(b.2));
        let high = (a.0.max(b.0), a.1.max(b.1), a.2.max(b.2));
        let (min, max) = self.0.unwrap_or((low, high));
        self.0 = Some((
            (min.0.min(low.0), min.1.min(low.1), min.2.min(low.2)),
            (max.0.max(high.0), max.1.max(high.1), max.2.max(high.2)),
        ));
    }

    fn contains(&self, pos: BlockPos) -> bool {
        self.0.is_some_and(|(min, max)| {
            (min.0..=max.0).contains(&pos.x)
                && (min.1..=max.1).contains(&pos.y)
                && (min.2..=max.2).contains(&pos.z)
        })
    }
}

struct SceneAccess<'a> {
    world: &'a mut ClientWorld,
    bounds: Bounds,
}

impl BlockAccess for SceneAccess<'_> {
    fn block(&self, pos: BlockPos) -> Option<BlockId> {
        self.bounds.contains(pos).then(|| self.world.block_at(pos))
    }

    fn set_block(&mut self, pos: BlockPos, block: BlockId) -> bool {
        let inside = self.bounds.contains(pos);
        if inside {
            self.world.set_block(pos.x, pos.y, pos.z, block);
        }
        inside
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;
    use strata_core::pack::PackSet;

    #[test]
    fn the_breach_scene_flows_before_the_capture() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let packs = PackSet::discover(&assets.join("packs"), &mut Vec::new());
        let content = Content::load(&packs, &PackSet::default()).0;
        let world = load_preview(&assets.join("scenes/breach.ron"), &content).unwrap();
        let rules = UpdateRules::new(&content);
        let wet = |x, y, z| rules.fluid_state(world.block_at(BlockPos::new(x, y, z)));
        assert!(wet(-9, 12, 0).is_some(), "the breach lets the lake out");
        assert!(wet(-6, 12, 0).is_some(), "the stream runs down the steps");
        assert!(wet(-6, 12, 3).is_none(), "without widening");
    }

    #[test]
    fn bounds_start_at_the_first_fill() {
        let fill = |from, to| Fill {
            from,
            to,
            block: "strata:air".parse().unwrap(),
        };
        let mut bounds = Bounds::default();
        assert!(!bounds.contains(BlockPos::new(0, 0, 0)));
        bounds.include(&fill((5, 5, 5), (3, 6, 3)));
        assert!(bounds.contains(BlockPos::new(4, 6, 5)));
        assert!(
            !bounds.contains(BlockPos::new(0, 0, 0)),
            "not stretched to the origin"
        );
        bounds.include(&fill((-2, 5, 3), (-1, 5, 3)));
        assert!(bounds.contains(BlockPos::new(0, 5, 4)));
    }
}

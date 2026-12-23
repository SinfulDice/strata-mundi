//! How things are held (`grips/<name>.ron`): each grip fits families of items, or items
//! named one by one, which win. Only looks: resource packs may change them.

use super::block::Block;
use super::item::{Item, ItemKind};
use super::registry::{BlockId, ItemId, Registry};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use crate::rig::turn_degrees;
use glam::{Affine3A, Quat, Vec3};
use serde::Deserialize;
use std::collections::HashMap;

const SIXTEENTH: f32 = 1.0 / 16.0;
/// Farthest a held item is moved, in sixteenths of a block.
const MAX_OFFSET: f32 = 64.0;

type Triple = (f32, f32, f32);

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Grip", deny_unknown_fields)]
pub struct GripDef {
    #[serde(default)]
    pub fits: Vec<GripFamily>,
    #[serde(default)]
    pub items: Vec<Identifier>,
    /// In the hand of a body.
    pub held: HoldDef,
    /// In the player's own view, `held` if left out.
    #[serde(default)]
    pub view: Option<HoldDef>,
}

/// An item is a cube of 16 pixels a side, west, down and north sides at 0; a flat one is
/// a picture seen from the south, in the middle of that cube.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Hold", deny_unknown_fields)]
pub struct HoldDef {
    /// Side of the cube once held, in sixteenths of a block.
    pub size: f32,
    /// The point of the item that is in the hand, in its pixels.
    #[serde(default = "middle")]
    pub grab: Triple,
    /// Degrees `(pitch, yaw, roll)`, like the bones of a rig.
    #[serde(default)]
    pub turn: Triple,
    /// Moved from the hand, in sixteenths of a block.
    #[serde(default)]
    pub at: Triple,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
pub enum GripFamily {
    /// Drawn as a block.
    Block,
    /// A picture: materials, food, plants.
    Flat,
    Tool,
    Weapon,
}

/// From the item's cube (in blocks, corner at the origin) to the hand holding it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Grip {
    pub held: Affine3A,
    pub view: Affine3A,
}

#[derive(Debug, Clone, Default)]
pub struct Grips {
    families: HashMap<GripFamily, Grip>,
    items: HashMap<ItemId, Grip>,
}

impl Grips {
    pub(super) fn load(
        packs: &PackSet,
        items: &Registry<ItemId, Item>,
        errors: &mut Vec<PackError>,
    ) -> Self {
        let mut grips = Self::default();
        let mut fitted = Vec::new();
        for (rank, Sourced { value, source }) in packs.ranked::<GripDef>("grips", errors) {
            let targets = (value.fits.iter().map(|family| format!("{family:?}")))
                .chain(value.items.iter().map(|id| format!("`{id}`")));
            for target in targets {
                if fitted.contains(&(rank, target.clone())) {
                    let message = format!("{target} already has a grip in this pack");
                    errors.push(PackError::invalid(&source, message));
                }
                fitted.push((rank, target));
            }
            let grip = match value.build() {
                Ok(grip) => grip,
                Err(message) => {
                    errors.push(PackError::invalid(&source, message));
                    continue;
                }
            };
            grips.families.extend(value.fits.iter().map(|f| (*f, grip)));
            for id in &value.items {
                match items.key(id) {
                    Some(item) => drop(grips.items.insert(item, grip)),
                    None => {
                        errors.push(PackError::invalid(&source, format!("unknown item `{id}`")));
                    }
                }
            }
        }
        grips
    }

    /// How `item`, of this family, is held.
    pub fn of(&self, item: ItemId, family: GripFamily) -> Grip {
        let own = self.items.get(&item);
        let shared = || self.families.get(&family).copied();
        own.copied().or_else(shared).unwrap_or_else(Grip::plain)
    }
}

impl Grip {
    /// Without any pack: half a block wide, held by its middle.
    fn plain() -> Self {
        let small = Affine3A::from_scale(Vec3::splat(0.5));
        let place = small * Affine3A::from_translation(Vec3::splat(-0.5));
        Self {
            held: place,
            view: place,
        }
    }
}

impl GripFamily {
    pub fn of(item: &Item, blocks: &Registry<BlockId, Block>) -> Self {
        let solid = match item.kind {
            ItemKind::Block(block) => blocks.get(block).is_some_and(|b| b.flat_icon().is_none()),
            ItemKind::Flat(_) => false,
        };
        match (&item.tool, &item.gear.weapon) {
            _ if solid => Self::Block,
            (Some(_), _) => Self::Tool,
            (None, Some(_)) => Self::Weapon,
            (None, None) => Self::Flat,
        }
    }
}

impl GripDef {
    fn build(&self) -> Result<Grip, String> {
        let held = self.held.build()?;
        let view = self.view.as_ref().map_or(Ok(held), HoldDef::build)?;
        Ok(Grip { held, view })
    }
}

impl HoldDef {
    fn build(&self) -> Result<Affine3A, String> {
        if !(0.5..=64.0).contains(&self.size) {
            return Err("`size` must be between 0.5 and 64".into());
        }
        let near = |(x, y, z): Triple| {
            let offset = Vec3::new(x, y, z);
            let near = offset.is_finite() && offset.abs().max_element() <= MAX_OFFSET;
            near.then_some(offset * SIXTEENTH)
                .ok_or_else(|| format!("`grab` and `at` must be within ±{MAX_OFFSET}"))
        };
        let (grab, at) = (near(self.grab)?, near(self.at)?);
        let turn: Quat = turn_degrees(self.turn)?;
        let placed =
            Affine3A::from_scale_rotation_translation(Vec3::splat(self.size / 16.0), turn, at);
        Ok(placed * Affine3A::from_translation(-grab))
    }
}

fn middle() -> Triple {
    (8.0, 8.0, 8.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::Content;
    use std::path::Path;

    #[test]
    fn every_item_of_the_pack_has_a_finite_grip_near_the_hand() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = PackSet::discover(&dir, &mut Vec::new());
        let content = Content::load(&packs, &PackSet::default()).0;
        for (id, name, item) in content.items.iter() {
            let family = GripFamily::of(item, &content.blocks);
            assert!(content.grips.families.contains_key(&family), "{family:?}");
            let grip = content.grips.of(id, family);
            for hold in [grip.held, grip.view] {
                assert!(hold.is_finite(), "{name}");
                assert!(hold.matrix3.determinant() > 1e-4, "{name}");
                for corner in 0..8 {
                    let side = |bit: i32| f32::from(u8::from(corner & bit != 0));
                    let at = hold.transform_point3(Vec3::new(side(1), side(2), side(4)));
                    assert!(at.length() < 1.6, "{name}: {at}");
                }
            }
        }
    }

    #[test]
    fn the_grabbed_point_is_in_the_hand() {
        let hold: HoldDef = ron::from_str(
            "(size: 8.0, grab: (2.0, 3.0, 8.0), turn: (10.0, -90.0, 35.0), at: (0.0, 1.0, 0.0))",
        )
        .unwrap();
        let grab = Vec3::new(2.0, 3.0, 8.0) / 16.0;
        let at = hold.build().unwrap().transform_point3(grab);
        assert!(at.distance(Vec3::Y / 16.0) < 1e-6);
    }

    #[test]
    fn wrong_grips_are_refused() {
        for text in [
            "(size: 0.0)",
            "(size: 8.0, at: (900.0, 0.0, 0.0))",
            "(size: 8.0, turn: (900.0, 0.0, 0.0))",
        ] {
            let hold: HoldDef = ron::from_str(text).unwrap();
            assert!(hold.build().is_err(), "{text}");
        }
    }

    #[test]
    fn the_last_pack_decides_and_two_grips_in_one_are_reported() {
        let dir = std::env::temp_dir().join(format!("strata-grips-{}", std::process::id()));
        let write = |pack: &str, name: &str, size: f32| {
            let folder = dir.join(pack).join("grips");
            std::fs::create_dir_all(&folder).unwrap();
            let priority = if pack == "abc" { 5 } else { 0 };
            let manifest =
                format!("(namespace: \"{pack}\", version: \"1.0.0\", priority: {priority})");
            std::fs::write(dir.join(pack).join("pack.ron"), manifest).unwrap();
            let grip = format!("Grip(fits: [Tool], held: (size: {size:.1}))");
            std::fs::write(folder.join(name), grip).unwrap();
        };
        write("strata", "tool.ron", 8.0);
        write("abc", "tool.ron", 16.0);
        let load = |errors: &mut Vec<PackError>| {
            let packs = PackSet::discover(&dir, errors);
            Grips::load(&packs, &Registry::default(), errors)
        };
        let mut errors = Vec::new();
        let grips = load(&mut errors);
        assert!(errors.is_empty(), "{errors:?}");
        let side = |grips: &Grips| grips.families[&GripFamily::Tool].held.matrix3.x_axis.x;
        assert_eq!(side(&grips), 1.0, "the pack of highest priority");
        write("abc", "other.ron", 12.0);
        load(&mut errors);
        assert_eq!(errors.len(), 1, "{errors:?}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}

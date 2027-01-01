//! Heads of creatures: made from the model of each species, so that none goes without.
//! A head is a block (`<species>_head`), its item is worn, and its picture is drawn from
//! the model. A pack may replace its block, rig, textures or name by writing them.

mod def;
mod make;
mod names;
mod picture;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;

pub use def::{HeadDef, HeadRules};
pub(crate) use make::make_heads;
pub use names::NAME_KEY;

use crate::content::{
    BlockId, Content, EntityType, EntityTypeId, Item, ItemId, ItemKind, Registry, RigId,
};
use crate::id::Identifier;
use crate::rig::Rig;
use glam::{Affine3A, Vec3};
use std::collections::BTreeMap;

/// The head of one species.
#[derive(Debug, Clone, PartialEq)]
pub struct Head {
    /// Of its block and its item.
    pub name: Identifier,
    pub species: EntityTypeId,
    pub item: ItemId,
    /// The first of its blocks.
    pub block: BlockId,
    /// Facing -Z, the middle of its base at the origin; `None` if a pack broke the model.
    pub rig: Option<RigId>,
    /// Across, up and deep, without ears nor horns.
    pub size: Vec3,
    pub chance: f64,
    pub disguise: f64,
}

/// Every head, in the order of the species.
#[derive(Debug, Clone, Default)]
pub struct Heads {
    pub rules: HeadRules,
    list: Vec<Head>,
}

/// A head before its item is known.
pub(crate) struct Unresolved {
    pub species: Identifier,
    pub name: Identifier,
    pub rig: Option<RigId>,
    pub def: HeadDef,
}

pub(crate) struct MadeHeads {
    pub rules: HeadRules,
    pub list: Vec<Unresolved>,
}

/// Tag of every head.
const TAG: (&str, &str) = ("strata", "heads");

impl MadeHeads {
    pub fn resolve(
        self,
        items: &mut Registry<ItemId, Item>,
        entities: &Registry<EntityTypeId, EntityType>,
        rigs: &Registry<RigId, Rig>,
    ) -> Heads {
        let rules = self.rules;
        let list = self.list.into_iter().filter_map(|made| {
            let item = items.key(&made.name)?;
            let ItemKind::Block(block) = items.get(item)?.kind else {
                return None;
            };
            if let Some(item) = items.get_mut(item) {
                item.gear.disguise = made.def.disguise;
            }
            let bounds = (made.rig.and_then(|rig| rigs.get(rig)))
                .and_then(|rig| rig.bounds_of(0, rest_of(rig).first().copied()?));
            Some(Head {
                species: entities.key(&made.species)?,
                item,
                block,
                rig: made.rig,
                size: bounds.map_or(Vec3::splat(rules.size), |(min, max)| max - min),
                chance: made.def.chance.unwrap_or(rules.chance),
                disguise: made.def.disguise,
                name: made.name,
            })
        });
        Heads {
            list: list.collect(),
            rules,
        }
    }
}

fn rest_of(rig: &Rig) -> Vec<Affine3A> {
    let mut pose = Vec::new();
    rig.rest_pose(&mut pose);
    pose
}

impl Heads {
    pub fn iter(&self) -> impl Iterator<Item = &Head> {
        self.list.iter()
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn of_species(&self, species: EntityTypeId) -> Option<&Head> {
        self.list.iter().find(|head| head.species == species)
    }

    pub fn of_item(&self, item: ItemId) -> Option<&Head> {
        self.list.iter().find(|head| head.item == item)
    }

    /// `block`: the first of its form.
    pub fn of_block(&self, block: BlockId) -> Option<&Head> {
        self.list.iter().find(|head| head.block == block)
    }

    pub(crate) fn tag(
        &self,
        items: &Registry<ItemId, Item>,
        tags: &mut BTreeMap<Identifier, Vec<Identifier>>,
    ) {
        let names = (self.list.iter()).filter_map(|head| items.identifier(head.item).cloned());
        let tag = Identifier::builtin(TAG.0, TAG.1);
        tags.entry(tag).or_default().extend(names);
    }
}

/// Puts a worn head over that of `wearer`, whose bones are at `pose`: appends one matrix
/// per bone of `head`, and gathers the bones it hides into nothing.
pub fn wear_head(
    head: &Head,
    (rig, wearer): (&Rig, &Rig),
    pose: &mut [Affine3A],
    larger: f32,
    out: &mut Vec<Affine3A>,
) -> Option<()> {
    let bone = wearer.attachment(crate::rig::AttachPoint::Head)?.bone;
    let (min, max) = wearer.head_bounds()?;
    let middle = (min + max) / 2.0;
    // Between its width and its height: a horse's neck does not make its head tiny.
    let extent = (head.size.x * head.size.y).sqrt().max(f32::EPSILON);
    let scale = (max.x - min.x) * larger / extent;
    let seat =
        Affine3A::from_translation(middle.with_y(min.y)) * Affine3A::from_scale(Vec3::splat(scale));
    let worn = *pose.get(bone)? * seat;
    let first = out.len();
    rig.rest_pose(out);
    out[first..]
        .iter_mut()
        .for_each(|place| *place = worn * *place);
    hide(wearer, bone, pose);
    Some(())
}

/// Gathers `bone` and what it carries into a point: nothing of them is drawn.
fn hide(rig: &Rig, bone: usize, pose: &mut [Affine3A]) {
    let mut hidden = vec![false; rig.bones.len()];
    for (index, part) in rig.bones.iter().enumerate() {
        hidden[index] = index == bone || part.parent.is_some_and(|parent| hidden[parent]);
        if let (true, Some(place)) = (hidden[index], pose.get_mut(index)) {
            place.matrix3 = glam::Mat3A::ZERO;
        }
    }
}

impl Content {
    /// The head `item` is, when it may be drawn as its model.
    pub fn head_model(&self, item: ItemId) -> Option<(&Head, &Rig)> {
        let head = self.heads.of_item(item)?;
        Some((head, self.rigs.get(head.rig?)?))
    }
}

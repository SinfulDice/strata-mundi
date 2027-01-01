//! Families of building blocks (`block_families/`, `block_forms/`): a material written
//! once gives its slabs, stairs, walls, bricks… with their textures, recipes, tags and
//! names. Generated entries are the lowest layer: a file of the same name in any pack
//! replaces them, so an existing block is used as it is.

mod colors;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod colors_tests;
mod defs;
mod expand;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod joinery_tests;
mod make;
mod names;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod pack_tests;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(crate) mod tests;

pub use defs::{BlockFamilyDef, BlockFormDef};

use crate::content::{BlockDef, Dyes, MAX_SIDE, Placement, painting_size, painting_textures};
use crate::cooking::{CookingDef, CuttingDef};
use crate::crafting::RecipeDef;
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced, nothing_to_remove};
use crate::texture::TextureRecipe;
use std::collections::{BTreeMap, BTreeSet};

/// A block of a family, and what it is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyMember {
    pub block: Identifier,
    pub form: Identifier,
    /// The block the form is made over (the material, or another member).
    pub source: Identifier,
    pub material: Identifier,
    /// The colour it comes in.
    pub dye: Option<Identifier>,
}

/// Members of every family, each after its source.
#[derive(Debug, Clone, Default)]
pub struct Families {
    pub members: Vec<FamilyMember>,
    /// By block.
    index: BTreeMap<Identifier, usize>,
}

impl Families {
    pub fn member(&self, block: &Identifier) -> Option<&FamilyMember> {
        self.members.get(*self.index.get(block)?)
    }

    /// Where `block` goes in a list that keeps families together: with its material, in
    /// the order of the family.
    pub fn place<'a>(&'a self, block: &'a Identifier) -> (&'a Identifier, usize) {
        let order = self.index.get(block).map_or(0, |index| index + 1);
        (self.material_of(block), order)
    }

    /// The material `block` comes from (itself when it is one).
    pub fn material_of<'a>(&'a self, block: &'a Identifier) -> &'a Identifier {
        self.member(block).map_or(block, |member| &member.material)
    }

    pub fn of_material(&self, material: &Identifier) -> impl Iterator<Item = &FamilyMember> {
        (self.members.iter()).filter(move |member| member.material == *material)
    }

    fn add(&mut self, member: FamilyMember) {
        self.index.insert(member.block.clone(), self.members.len());
        self.members.push(member);
    }
}

/// Entries generated for each folder, under those of the packs.
#[derive(Debug, Default)]
pub(crate) struct Generated {
    pub families: Families,
    pub textures: Vec<(Identifier, Sourced<TextureRecipe>)>,
    pub recipes: BTreeMap<Identifier, GeneratedRecipe>,
    pub cuttings: BTreeMap<Identifier, Sourced<CuttingDef>>,
    pub cookings: BTreeMap<Identifier, Sourced<CookingDef>>,
    pub tags: BTreeMap<Identifier, Vec<Identifier>>,
    /// By tag: blocks that get it if their material (first) has it.
    pub heirs: BTreeMap<Identifier, Vec<(Identifier, Identifier)>>,
    /// Blocks not made because a pack removes them.
    pub left_out: BTreeSet<Identifier>,
}

#[derive(Debug)]
pub(crate) struct GeneratedRecipe {
    pub recipe: Sourced<RecipeDef>,
    /// Recipes of one group are learnt together.
    pub group: Identifier,
}

/// Reads the blocks, then the families that add theirs: those of the packs win, and a
/// block a pack removes is not made either. `base` was made beforehand.
pub(crate) fn load_families(
    packs: &PackSet,
    dyes: &Dyes,
    base: BTreeMap<Identifier, Sourced<BlockDef>>,
    errors: &mut Vec<PackError>,
) -> (BTreeMap<Identifier, Sourced<BlockDef>>, Generated) {
    let mut layers = packs.layers::<BlockDef>("blocks", base, errors);
    let forms = packs.layered::<BlockFormDef>("block_forms", errors);
    let families = packs.layered::<BlockFamilyDef>("block_families", errors);
    let mut generated = Generated::default();
    for (id, Sourced { value, source }) in families {
        expand::Expansion {
            id: &id,
            dyes,
            dye: None,
            forms: &forms,
            family: &value,
            source: &source,
            blocks: &mut layers.entries,
            removed: &layers.removed,
            generated: &mut generated,
            errors: &mut *errors,
        }
        .run();
    }
    pictures(&layers.entries, &mut generated, errors);
    for (id, file) in &layers.missing {
        if !generated.left_out.contains(id) {
            errors.push(nothing_to_remove("blocks", id, file));
        }
    }
    (layers.entries, generated)
}

/// The textures of the paintings, one per cell; those without an item are told about with
/// the one that has it.
fn pictures(
    blocks: &BTreeMap<Identifier, Sourced<BlockDef>>,
    generated: &mut Generated,
    errors: &mut Vec<PackError>,
) {
    let hung = (blocks.iter()).find(|(_, block)| {
        block.value.has_item && matches!(block.value.placement, Placement::Painting { .. })
    });
    for (id, Sourced { value, source }) in blocks {
        let Placement::Painting { size, art } = &value.placement else {
            continue;
        };
        if let Some((item, _)) = hung.filter(|_| !value.has_item) {
            generated.families.add(FamilyMember {
                block: id.clone(),
                form: item.clone(),
                source: item.clone(),
                material: item.clone(),
                dye: None,
            });
        }
        let within = painting_size(*size);
        if within != *size {
            let message = format!("a painting covers 1 to {MAX_SIDE} cells each way");
            errors.push(PackError::invalid(source, message));
        }
        if value.has_item && within != (1, 1) {
            let message = "a painting with an item covers one cell: the others follow by using it";
            errors.push(PackError::invalid(source, message));
        }
        for (cell, name) in painting_textures(id, within) {
            let value = TextureRecipe::Painting {
                art: art.clone(),
                size: within,
                cell,
            };
            let source = source.clone();
            (generated.textures).push((name, Sourced { value, source }));
        }
    }
}

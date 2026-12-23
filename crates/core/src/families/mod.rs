//! Families of building blocks (`block_families/`, `block_forms/`): a material written
//! once gives its slabs, stairs, walls, bricks… with their textures, recipes, tags and
//! names. Generated entries are the lowest layer: a file of the same name in any pack
//! replaces them, so an existing block is used as it is.

mod defs;
mod expand;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod joinery_tests;
mod make;
mod names;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;

pub use defs::{BlockFamilyDef, BlockFormDef};

use crate::content::BlockDef;
use crate::cooking::{CookingDef, CuttingDef};
use crate::crafting::RecipeDef;
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use crate::texture::TextureRecipe;
use std::collections::BTreeMap;

/// A block of a family, and what it is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyMember {
    pub block: Identifier,
    pub form: Identifier,
    /// The block the form is made over (the material, or another member).
    pub source: Identifier,
    pub material: Identifier,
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
}

#[derive(Debug)]
pub(crate) struct GeneratedRecipe {
    pub recipe: Sourced<RecipeDef>,
    /// Recipes of one group are learnt together.
    pub group: Identifier,
}

/// Reads the families and adds their blocks to `blocks` (those of the packs win).
pub(crate) fn load_families(
    packs: &PackSet,
    blocks: &mut BTreeMap<Identifier, Sourced<BlockDef>>,
    errors: &mut Vec<PackError>,
) -> Generated {
    let forms = packs.layered::<BlockFormDef>("block_forms", errors);
    let families = packs.layered::<BlockFamilyDef>("block_families", errors);
    let mut generated = Generated::default();
    for (_, Sourced { value, source }) in families {
        expand::Expansion {
            forms: &forms,
            family: &value,
            source: &source,
            blocks: &mut *blocks,
            generated: &mut generated,
            errors: &mut *errors,
        }
        .run();
    }
    generated
}

/// `explicit` over `generated`: the packs' own files win.
pub(crate) fn layered_over<T>(
    explicit: BTreeMap<Identifier, Sourced<T>>,
    generated: BTreeMap<Identifier, Sourced<T>>,
) -> BTreeMap<Identifier, Sourced<T>> {
    let mut entries = generated;
    entries.extend(explicit);
    entries
}

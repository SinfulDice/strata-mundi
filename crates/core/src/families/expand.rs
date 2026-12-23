//! Goes through a family: its materials, their colours, their worked versions, then the
//! forms of each. `make` writes the entries.

use super::Generated;
use super::defs::{BlockFamilyDef, BlockFormDef};
use super::make::Making;
use crate::content::{BlockDef, Dyes, Face, Placement, RenderKind};
use crate::id::Identifier;
use crate::pack::{PackError, Sourced};
use crate::texture::TextureRecipe;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(super) type Forms = BTreeMap<Identifier, Sourced<BlockFormDef>>;

pub(super) struct Expansion<'a> {
    /// Names the family.
    pub id: &'a Identifier,
    pub dyes: &'a Dyes,
    /// The colour being made.
    pub dye: Option<Identifier>,
    pub forms: &'a Forms,
    pub family: &'a BlockFamilyDef,
    pub source: &'a Path,
    pub blocks: &'a mut BTreeMap<Identifier, Sourced<BlockDef>>,
    /// Blocks a pack removes.
    pub removed: &'a BTreeMap<Identifier, PathBuf>,
    pub generated: &'a mut Generated,
    pub errors: &'a mut Vec<PackError>,
}

/// A block of the family made so far.
#[derive(Clone)]
pub(super) struct Made {
    pub block: Identifier,
    /// The stonecutter gets to it straight from the material.
    pub cuttable: bool,
}

impl<'a> Expansion<'a> {
    pub fn run(&mut self) {
        let family = self.family;
        for material in &family.materials {
            if !self.is_material(material) {
                continue;
            }
            self.dye = (family.colors.as_ref()).map(|colors| colors.own.clone());
            self.expand(material, material);
            self.colors(material);
            self.dye = None;
            for name in family.recolors.iter().flat_map(|r| &r.into) {
                if let Some(copy) = self.recolored(material, name) {
                    self.expand(&copy, &copy);
                }
            }
        }
    }

    pub(super) fn error(&mut self, message: String) {
        self.errors.push(PackError::invalid(self.source, message));
    }

    /// Whether a pack removes `block`, which is then not made.
    pub(super) fn is_removed(&mut self, block: &Identifier) -> bool {
        let removed = self.removed.contains_key(block);
        if removed {
            self.generated.left_out.insert(block.clone());
        }
        removed
    }

    fn is_material(&mut self, material: &Identifier) -> bool {
        if self.is_removed(material) {
            return false;
        }
        let Some(Sourced { value, .. }) = self.blocks.get(material) else {
            self.error(format!("unknown material `{material}`"));
            return false;
        };
        let plain = value.solid
            && matches!(value.placement, Placement::Fixed | Placement::Axis)
            && !matches!(value.render, RenderKind::Invisible | RenderKind::Cross)
            && value.fluid.is_none()
            && value.container.is_none()
            && value.station.is_none()
            && value.furnace.is_none();
        if !plain {
            self.error(format!(
                "`{material}` is no material: it takes a solid whole block without contents"
            ));
        }
        plain
    }

    /// A copy of `material` with its ramp swapped for `name`, also its own name.
    fn recolored(&mut self, material: &Identifier, name: &str) -> Option<Identifier> {
        let ramp = &self.family.recolors.as_ref()?.ramp;
        let Ok(copy) = Identifier::new(material.namespace(), name) else {
            self.error(format!("recolors: `{name}` cannot name a block"));
            return None;
        };
        if self.is_removed(&copy) {
            return None;
        }
        let mut def = self.blocks.get(material)?.value.clone();
        // One texture for each of the material's, the first one named like the block.
        let mut painted: Vec<(Identifier, Identifier)> = Vec::new();
        for face in Face::ALL {
            let Some(base) = def.textures.face(face).cloned() else {
                continue;
            };
            if !painted.iter().any(|(_, known)| *known == base) {
                let texture = match painted.len() {
                    0 => Some(copy.clone()),
                    n => named(&copy, &format!("{{}}_{n}")),
                };
                painted.extend(texture.map(|texture| (texture, base)));
            }
        }
        def.textures = def.textures.mapped(|texture| {
            (painted.iter().find(|(_, base)| base == texture))
                .map_or_else(|| texture.clone(), |(id, _)| id.clone())
        });
        for (id, base) in painted {
            let swap = BTreeMap::from([(ramp.clone(), name.to_owned())]);
            self.add_texture(id, TextureRecipe::Recolor { base, swap });
        }
        self.add_block(copy.clone(), def);
        Some(copy)
    }

    fn form(&mut self, id: &Identifier) -> Option<&'a BlockFormDef> {
        let forms = self.forms;
        let form = forms.get(id).map(|form| &form.value);
        if form.is_none() {
            self.error(format!("unknown block form `{id}`"));
        }
        form
    }

    /// The forms of `material`, told about with those of `root`.
    pub(super) fn expand(&mut self, material: &Identifier, root: &Identifier) {
        let family = self.family;
        let whole = Made {
            block: material.clone(),
            cuttable: true,
        };
        let made = self.variants((material, root), &whole);
        self.shapes((material, root), &whole, &family.shapes);
        for (variant, made) in made {
            if let Some(def) = family.variants.get(variant) {
                self.shapes((material, root), &made, &def.shapes);
            }
        }
    }

    /// The worked versions of a material; those made over another wait for it.
    fn variants(
        &mut self,
        (material, root): (&Identifier, &Identifier),
        whole: &Made,
    ) -> Vec<(&'a Identifier, Made)> {
        let mut waiting: Vec<(&'a Identifier, &'a BlockFormDef)> = Vec::new();
        for id in self.family.variants.keys() {
            waiting.extend(self.form(id).map(|form| (id, form)));
        }
        let mut made: Vec<(&'a Identifier, Made)> = Vec::new();
        while !waiting.is_empty() {
            let needs = |form: &BlockFormDef| [form.on.clone(), form.from.clone()];
            let (ready, later): (Vec<_>, Vec<_>) = waiting.iter().partition(|(_, form)| {
                let mut needs = needs(form).into_iter().flatten();
                needs.all(|need| !waiting.iter().any(|(id, _)| **id == need))
            });
            if ready.is_empty() {
                self.error("block forms made over each other in a loop".to_owned());
                break;
            }
            for (form_id, form) in ready {
                let over = |need: &Option<Identifier>| {
                    let need = need.as_ref()?;
                    (made.iter().find(|(id, _)| *id == need)).map(|(_, made)| made.clone())
                };
                let on = over(&form.on);
                let from = over(&form.from).or_else(|| on.clone());
                let making = Making {
                    form_id,
                    form,
                    material,
                    root,
                    on: on.map_or_else(|| material.clone(), |on| on.block),
                    from: from.unwrap_or_else(|| whole.clone()),
                };
                if let Some(block) = self.make(&making) {
                    made.push((form_id, block));
                }
            }
            waiting = later;
        }
        made
    }

    fn shapes(
        &mut self,
        (material, root): (&Identifier, &Identifier),
        source: &Made,
        shapes: &'a [Identifier],
    ) {
        for form_id in shapes {
            if let Some(form) = self.form(form_id) {
                self.make(&Making {
                    form_id,
                    form,
                    material,
                    root,
                    on: source.block.clone(),
                    from: source.clone(),
                });
            }
        }
    }
}

/// `pattern` with `{}` replaced by the name of `id`, in its namespace.
pub(super) fn named(id: &Identifier, pattern: &str) -> Option<Identifier> {
    Identifier::new(id.namespace(), &pattern.replace("{}", id.name())).ok()
}

//! Registering the states of a form.

use super::{Form, FormKind, chain_axis};
use crate::content::block::{Block, Face, Orientation};
use crate::content::placement::Placement;
use crate::content::registry::{BlockId, Registry, TextureId};
use crate::content::textures::TextureLibrary;
use crate::id::Identifier;
use crate::pack::PackError;
use std::path::Path;

/// A form as a block file asks for it.
#[derive(Debug, Clone, Copy)]
pub(in crate::content) struct FormLook {
    kind: FormKind,
    /// Drawn on the upper half of a door.
    upper: Option<TextureId>,
}

/// The form a placement asks for, its textures resolved; `None` for the other placements.
pub(in crate::content) fn form_look(
    placement: &Placement,
    textures: &TextureLibrary,
    source: &Path,
    errors: &mut Vec<PackError>,
) -> Option<FormLook> {
    let kind = placement.form()?;
    let upper = match placement {
        Placement::Door { upper: Some(name) } => {
            let layer = textures.layer(name);
            if layer.is_none() {
                errors.push(PackError::invalid(
                    source,
                    format!("unknown texture `{name}`"),
                ));
            }
            layer
        }
        _ => None,
    };
    Some(FormLook { kind, upper })
}

/// Registers every state of the form: the first one under `id`, the others under
/// `<name>__<state>`, without an item. `false` when a name is taken or the registry full.
pub(in crate::content) fn insert_form(
    blocks: &mut Registry<BlockId, Block>,
    id: &Identifier,
    block: &Block,
    look: FormLook,
) -> bool {
    let kind = look.kind;
    let names = (0..kind.states()).map(|state| {
        Identifier::new(
            id.namespace(),
            &format!("{}{}", id.name(), kind.suffix(state)),
        )
    });
    let Some(ids) = names
        .collect::<Result<Vec<_>, _>>()
        .ok()
        .filter(|ids| ids.iter().all(|id| blocks.key(id).is_none()))
        .filter(|ids| blocks.len() + ids.len() <= usize::from(u16::MAX) + 1)
    else {
        return false;
    };
    let first = BlockId(blocks.len() as u16);
    for (state, id) in (0..kind.states()).zip(ids) {
        let form = Form { kind, first, state };
        blocks.insert(id, variant(block, form, look));
    }
    true
}

fn variant(block: &Block, form: Form, look: FormLook) -> Block {
    let shape = form.kind.shape(form.state);
    let mut variant = Block {
        shape,
        // Light goes through the open part of the cell; the covered sides stop it.
        light_opacity: if shape.is_full() {
            block.light_opacity
        } else {
            0
        },
        has_item: block.has_item && form.state == 0,
        rooted: false,
        hanging: false,
        form: Some(form),
        ..block.clone()
    };
    if form.gate().is_some_and(|gate| gate.open) {
        variant.solid = false;
    }
    // One climbs out of a ladder through the trapdoor above it.
    if form.trapdoor().is_some_and(|trapdoor| trapdoor.open) {
        variant.climbable = true;
    }
    if let (Some(upper), Some(true)) = (look.upper, form.door().map(|door| door.upper)) {
        for face in [Face::North, Face::South, Face::East, Face::West] {
            variant.faces[face.index()] = upper;
        }
    }
    if form.kind == FormKind::Chain {
        // Turns its texture with it.
        variant.orientation = Some(Orientation {
            axis: chain_axis(form.state),
            variants: [form.with(1), form.with(0), form.with(2)],
        });
    }
    variant
}

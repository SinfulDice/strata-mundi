//! The box models that draw entities (`models/<name>.ron`).

use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use serde::Deserialize;
use std::collections::BTreeMap;

/// Largest model coordinate, in sixteenths of a block from the entity's origin.
const MAX_MODEL_EXTENT: i32 = 64;
const MAX_BOXES: usize = 64;

/// `models/<name>.ron`: boxes in sixteenths of a block, around the entity's origin
/// (bottom centre); the model's front is towards -Z (north at yaw 0).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Model", deny_unknown_fields)]
struct ModelDef {
    boxes: Vec<ModelBox>,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ModelBox {
    pub from: (i32, i32, i32),
    pub to: (i32, i32, i32),
}

impl ModelBox {
    fn is_valid(&self) -> bool {
        let (from, to) = (
            [self.from.0, self.from.1, self.from.2],
            [self.to.0, self.to.1, self.to.2],
        );
        from.iter()
            .zip(&to)
            .all(|(&a, &b)| a < b && a.abs() <= MAX_MODEL_EXTENT && b.abs() <= MAX_MODEL_EXTENT)
    }
}

pub(super) fn load_models(
    packs: &PackSet,
    errors: &mut Vec<PackError>,
) -> BTreeMap<Identifier, Vec<ModelBox>> {
    let mut models = BTreeMap::new();
    for (id, Sourced { value, source }) in packs.layered::<ModelDef>("models", errors) {
        let valid = !value.boxes.is_empty()
            && value.boxes.len() <= MAX_BOXES
            && value.boxes.iter().all(ModelBox::is_valid);
        if valid {
            models.insert(id, value.boxes);
        } else {
            errors.push(PackError::invalid(
                &source,
                format!(
                    "a model has 1 to {MAX_BOXES} boxes, `from` below `to`, \
                     coordinates within ±{MAX_MODEL_EXTENT}"
                ),
            ));
        }
    }
    models
}

//! What a creature wears over its own model: rigs made for it (`Rig::over`), drawn with
//! the matrices of its pose.

use strata_core::content::{Content, RigId, SkinId, WornLayer};
use strata_core::id::Identifier;
use strata_core::rig::{Reach, Rig};

#[derive(Debug, Clone, PartialEq)]
pub struct Worn {
    pub rig: Identifier,
    /// Instead of the rig's own.
    pub skin: Option<Identifier>,
}

impl From<&WornLayer> for Worn {
    fn from(layer: &WornLayer) -> Self {
        Self {
            rig: layer.rig.clone(),
            skin: layer.skin.clone(),
        }
    }
}

/// Kept by name, since numbers change when the packs are read again.
#[derive(Debug, Clone, Default)]
pub struct Outfit {
    worn: Vec<Worn>,
    /// Blocks by which what else hangs from the creature (a held item) goes past its model.
    margin: f32,
    layers: Vec<(RigId, SkinId)>,
}

impl Outfit {
    /// Puts `worn` on a creature drawn with `rig`, the first against its skin.
    pub fn wear(&mut self, worn: Vec<Worn>, margin: f32, content: &Content, rig: RigId) {
        self.worn = worn;
        self.margin = if margin.is_finite() {
            margin.max(0.0)
        } else {
            0.0
        };
        self.fit(content, rig);
    }

    /// Finds everything again in `content`, for a creature drawn with `rig`. What was not
    /// made for that rig is left out.
    pub fn fit(&mut self, content: &Content, rig: RigId) {
        let found = self.worn.iter().filter_map(|worn| {
            let id = content.rigs.key(&worn.rig)?;
            let over = content.rigs.get(id)?;
            let fits = over.over == Some(rig);
            fits.then(|| (id, skin_of(worn, over, content)))
        });
        self.layers.clear();
        self.layers.extend(found);
        if self.layers.len() < self.worn.len() {
            tracing::warn!(worn = ?self.worn, "worn models that do not fit are not drawn");
        }
    }

    pub fn layers(&self) -> &[(RigId, SkinId)] {
        &self.layers
    }

    /// What holds `rig` with everything on it.
    pub fn reach(&self, content: &Content, rig: &Rig, down: bool) -> Reach {
        let worn = self.layers.iter();
        worn.filter_map(|(id, _)| content.rigs.get(*id))
            .fold(rig.reach(down), |all, worn| all.union(worn.reach(down)))
            .grown(self.margin)
    }
}

fn skin_of(worn: &Worn, rig: &Rig, content: &Content) -> SkinId {
    let asked = worn.skin.as_ref().and_then(|name| {
        let id = content.skins.key(name)?;
        rig.skin_factor(content.skins.get(id)?).map(|_| id)
    });
    asked.unwrap_or(rig.skin)
}

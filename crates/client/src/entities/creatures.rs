//! The entities with an articulated model: what moves them, what they wear, how they show.

use super::{ClientEntities, Creature};
use crate::avatar::stance_of;
use crate::creatures::{Cost, CreatureFrame, CreatureView, Drawn, Layer, Posing, Worn};
use glam::DVec3;
use strata_core::content::{Content, EntityTypeId, EquipSlot, RigId, SeenItem, SkinId};
use strata_core::id::Identifier;
use strata_core::light::PackedLight;
use strata_core::livestock::Coat;
use strata_core::rig::Rig;
use strata_core::survival::StatusEffectDef;
use strata_protocol::{EntityAction, Looks, NetEntity, Posture};

/// The young of some species have a model of their own.
fn model_of(kind: EntityTypeId, looks: Looks, content: &Content) -> Option<RigId> {
    let young = (content.livestock.get(&kind).filter(|_| looks.young))
        .and_then(|livestock| livestock.young?.rig);
    young.or_else(|| content.entities.get(kind)?.rig)
}

/// Those that glow are seen in the dark.
fn with_glow(around: PackedLight, kind: EntityTypeId, content: &Content) -> PackedLight {
    let glow = content.entities.get(kind).map_or(0, |species| species.glow);
    PackedLight::new(around.sky(), around.block().max(glow))
}

impl Creature {
    fn dress(&mut self, kind: EntityTypeId, content: &Content) {
        let mut worn = self.coat(kind, content);
        worn.extend(self.helmet(content));
        self.outfit.wear(worn, 0.0, content, self.rig);
    }

    fn helmet(&self, content: &Content) -> Vec<Worn> {
        let seen = (self.looks.helmet).map(|helmet| (EquipSlot::Head, SeenItem::from(helmet)));
        let worn: Vec<_> = seen.into_iter().collect();
        let layers = content.worn_looks.over(&worn, self.rig);
        let worn = layers.map(|(layer, tint)| Worn {
            rig: layer.rig.clone(),
            skin: layer.skin.clone(),
            tint,
        });
        worn.collect()
    }

    /// Its coat, and the sign that it has an owner; a species without either wears nothing.
    fn coat(&mut self, kind: EntityTypeId, content: &Content) -> Vec<Worn> {
        let Some(livestock) = content.livestock.get(&kind) else {
            self.skin = None;
            return Vec::new();
        };
        self.skin = (livestock.hides.as_ref())
            .and_then(|hides| hides.get(self.looks.hide?))
            .and_then(|hide| match self.looks.young {
                true => hide.young_skin.as_ref(),
                false => Some(&hide.skin),
            })
            .and_then(|skin| content.skins.key(skin));
        let collar = livestock
            .taming
            .as_ref()
            .and_then(|taming| taming.rig.as_ref());
        let harness = self.harness(content);
        // Another collar takes the place of the plain one.
        let bare = |rig: &&Identifier| harness.iter().all(|worn| worn.rig != **rig);
        let collar = collar.filter(|_| self.looks.tame).filter(bare);
        let collar = collar.map(|rig| Worn {
            rig: rig.clone(),
            skin: None,
            tint: None,
        });
        let coat = (livestock.coat.as_ref()).and_then(|coat| self.fleece(coat));
        (coat.into_iter().chain(collar)).chain(harness).collect()
    }

    /// Of each piece it wears, the model made for its own.
    fn harness(&self, content: &Content) -> Vec<Worn> {
        let made_for_it = |rig| {
            let rig = content.rigs.by_identifier(rig);
            rig.is_some_and(|rig| rig.over == Some(self.rig))
        };
        (self.looks.harness.iter().flatten())
            .filter_map(|piece| content.harnesses.get(piece))
            .flat_map(|harness| &harness.worn)
            .filter(|look| made_for_it(&look.rig))
            .map(|look| Worn {
                rig: look.rig.clone(),
                skin: look.skin.clone(),
                tint: None,
            })
            .collect()
    }

    /// Its skin, if it is made for its model.
    fn skin_on(&self, rig: &Rig, content: &Content) -> SkinId {
        let fits = |skin: &SkinId| {
            let picture = content.skins.get(*skin);
            picture.is_some_and(|picture| rig.skin_factor(picture).is_some())
        };
        self.skin.filter(fits).unwrap_or(rig.skin)
    }

    fn fleece(&self, coat: &Coat) -> Option<Worn> {
        let rig = match self.looks.young {
            true => coat.young_rig.as_ref(),
            false => Some(&coat.rig),
        };
        let color = self.looks.coat.and_then(|color| coat.get(color));
        rig.zip(color).map(|(rig, color)| Worn {
            rig: rig.clone(),
            skin: None,
            tint: Some(color.color),
        })
    }
}

/// Whether an effect it bears keeps it from being drawn.
fn is_hidden(looks: Looks, content: &Content) -> bool {
    let hides = |place: u8| {
        let mut effects = content.survival.effects.values();
        (effects.nth(usize::from(place))).is_some_and(StatusEffectDef::hides)
    };
    looks.effects.into_iter().flatten().any(hides)
}

impl ClientEntities {
    /// Where creatures light the way from, and how much. One that could have an owner and has
    /// none is only seen from afar: the light would leap from one of them to another.
    pub fn lamps<'a>(&'a self, content: &'a Content) -> impl Iterator<Item = (DVec3, u8)> + 'a {
        self.entities.values().filter_map(|entity| {
            let species = content.entities.get(entity.kind).filter(|s| s.glow > 0)?;
            let livestock = content.livestock.get(&entity.kind);
            let tame = (entity.creature.as_ref()).is_some_and(|creature| creature.looks.tame);
            let shines = tame || livestock.is_none_or(|livestock| livestock.taming.is_none());
            let middle = DVec3::Y * species.size.height / 2.0;
            let brighter = (entity.creature.as_ref()).map_or(0, |c| c.looks.brighter);
            let glow = species.glow.saturating_add(brighter).min(15);
            (shines && !entity.is_dying()).then(|| (entity.pose().position + middle, glow))
        })
    }

    /// Other packs are in use: the creatures take their models of the same species and go
    /// on with what they were doing. The server does not say again who is dying or where
    /// each one looks.
    pub fn use_content(&mut self, content: &Content) {
        self.entities.retain(|&id, entity| {
            let dying = entity.is_dying();
            let looks = entity.creature.as_ref().map(|creature| creature.looks);
            let rig = model_of(entity.kind, looks.unwrap_or_default(), content);
            let before = entity.creature.take();
            entity.creature = rig.map(|rig| {
                let mut creature = before.unwrap_or_else(|| Creature::new(id, rig));
                creature.rig = rig;
                creature.puppet.drop_pose();
                creature.outfit.fit(content, rig);
                let raised = content.livestock.contains_key(&entity.kind);
                if raised || creature.looks.helmet.is_some() {
                    creature.dress(entity.kind, content);
                }
                creature
            });
            entity.creature.is_some() || !dying
        });
    }

    /// Its model and its coat.
    pub fn appears(&mut self, id: NetEntity, looks: Looks, content: &Content) {
        let Some(entity) = self.entities.get_mut(&id) else {
            return;
        };
        let rig = model_of(entity.kind, looks, content);
        if let (Some(creature), Some(rig)) = (&mut entity.creature, rig)
            && creature.looks != looks
        {
            creature.looks = looks;
            creature.unseen = is_hidden(looks, content);
            if creature.rig != rig {
                creature.rig = rig;
                creature.puppet.drop_pose();
            }
            creature.dress(entity.kind, content);
        }
    }

    pub fn looked(&mut self, id: NetEntity, yaw: f32, pitch: f32) {
        let Some(entity) = (self.entities.get_mut(&id)).filter(|_| (yaw + pitch).is_finite())
        else {
            return;
        };
        match &mut entity.creature {
            Some(creature) => creature.puppet.look(yaw, pitch),
            // Something thrown points where it flies, from the start.
            None => {
                entity.current.pitch = pitch;
                if entity.age == 0.0 {
                    entity.previous.pitch = pitch;
                }
            }
        }
    }

    pub fn acted(&mut self, id: NetEntity, action: EntityAction, content: &Content) {
        self.sign(id, action);
        let yaw = self.pose(id).map_or(0.0, |pose| pose.yaw);
        let creature = self.creature(id);
        let rigged = creature.and_then(|c| Some((content.rigs.get(c.rig)?, c)));
        match (rigged, action) {
            (Some((rig, creature)), _) => creature.puppet.act(action, rig, yaw),
            (None, EntityAction::Die) => self.remove(id),
            (None, _) => {}
        }
    }

    /// `scale`: its size over that of its model.
    pub fn posed(&mut self, id: NetEntity, posture: Posture, scale: f32) {
        if let Some(creature) = self.creature(id) {
            creature.puppet.resize(scale);
            creature.puppet.hold(Posing {
                stance: stance_of(posture),
                ..Posing::default()
            });
        }
    }

    /// The size of a creature over that of its type, as its box is.
    pub fn scale(&self, id: NetEntity) -> f32 {
        let creature = self.entities.get(&id).and_then(|e| e.creature.as_ref());
        creature.map_or(1.0, |creature| creature.puppet.scale())
    }

    /// `margin`: see `Outfit`.
    pub fn dress(&mut self, id: NetEntity, worn: Vec<Worn>, margin: f32, content: &Content) {
        if let Some(creature) = self.creature(id) {
            creature.outfit.wear(worn, margin, content, creature.rig);
        }
    }

    fn creature(&mut self, id: NetEntity) -> Option<&mut Creature> {
        self.entities.get_mut(&id)?.creature.as_mut()
    }

    /// Fills `frame` with the creatures in view; only their animations move on.
    pub fn show_creatures(
        &mut self,
        view: &CreatureView<'_>,
        light: impl Fn(DVec3) -> PackedLight,
        frame: &mut CreatureFrame,
    ) {
        frame.clear();
        let seen = view.culling();
        for (&id, entity) in &self.entities {
            if let Some(creature) = entity.creature.as_ref().filter(|c| !c.unseen)
                && let Some(rig) = view.content.rigs.get(creature.rig)
            {
                let (puppet, outfit) = (&creature.puppet, &creature.outfit);
                let reach = outfit.reach(view.content, rig, puppet.is_down());
                let distance = seen.distance(entity.pose().position, reach, puppet.scale());
                let cost = Cost {
                    bones: rig.bones.len(),
                    models: 1 + view.layers(outfit).len(),
                };
                frame.consider(id, distance, cost);
            }
        }
        frame.keep_nearest();
        let magnification = view.camera.magnification();
        let mut next = 0;
        while let Some((id, distance)) = frame.candidate(next) {
            next += 1;
            let Some(entity) = self.entities.get_mut(&id) else {
                continue;
            };
            let pose = entity.pose();
            if let Some(creature) = &mut entity.creature
                && let Some(rig) = view.content.rigs.get(creature.rig)
            {
                let skin = creature.skin_on(rig, view.content);
                let puppet = &mut creature.puppet;
                let apparent = distance / (puppet.scale() * magnification);
                puppet.refresh(rig, view.quality.refresh(apparent), pose.yaw, self.clock);
                let drawn = Drawn {
                    rig: creature.rig,
                    skin,
                    over: view.layers(&creature.outfit),
                    pose: puppet.pose(),
                    position: view.camera.relative(pose.position),
                    yaw: pose.yaw,
                    scale: puppet.scale(),
                    light: with_glow(light(pose.position), entity.kind, view.content),
                    flash: puppet.flash(),
                };
                frame.add(Layer::World, &drawn);
            }
        }
        frame.batch();
    }
}

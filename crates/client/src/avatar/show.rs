//! Puts the player in the image.

use super::{Avatar, BODY_RIG, HANDS_RIG, rig_of};
use crate::camera::Camera;
use crate::creatures::{CreatureFrame, Drawn, Garment, Layer};
use crate::models::{ModelKind, ModelPlace, yaw_rotation};
use crate::render::Renderer;
use glam::{Affine3A, DVec3, Mat3A, Vec3, Vec3A};
use strata_core::content::{Content, GripFamily, ItemId};
use strata_core::heads::wear_head;
use strata_core::light::PackedLight;
use strata_core::rig::{AttachPoint, Rig};

const HANDS: [AttachPoint; 2] = [AttachPoint::MainHand, AttachPoint::OffHand];
const NOTHING: Affine3A = Affine3A {
    matrix3: Mat3A::ZERO,
    translation: Vec3A::ZERO,
};

/// What the image is made with.
pub struct Surroundings<'a> {
    pub content: &'a Content,
    pub camera: &'a Camera,
    /// Of the cell they are in.
    pub light: PackedLight,
    /// Level of the light in their hand.
    pub hand_light: f32,
    /// What they wear shows.
    pub equipment: bool,
    /// The body is far enough to be seen, else the arms are.
    pub body: bool,
    /// Alive, awake and looking through their eyes: the arms show there.
    pub hands: bool,
}

impl Avatar {
    /// Adds the arms or the body to an image whose creatures are gathered.
    pub fn show(&self, around: &Surroundings<'_>, renderer: &mut Renderer) {
        renderer.models.in_hand.clear();
        renderer.hand_light = around.hand_light;
        for item in self.shown.into_iter().flatten() {
            renderer.models.library.hold(around.content, item, None);
        }
        if let Some((item, stage)) = self.drawn_bow(around.content) {
            (renderer.models.library).hold(around.content, item, Some(stage));
        }
        let frame = &mut renderer.creatures.frame;
        if around.body {
            let held = self.show_body(around, frame);
            renderer.models.entities.extend(held);
        } else if around.hands {
            renderer.models.in_hand = self.show_hands(around, frame);
        }
        renderer.creatures.frame.batch();
    }

    pub(super) fn show_body(
        &self,
        around: &Surroundings<'_>,
        frame: &mut CreatureFrame,
    ) -> Vec<(ModelKind, ModelPlace, PackedLight)> {
        let (Some((id, rig)), Some(feet)) = (rig_of(around.content, BODY_RIG), self.feet) else {
            return Vec::new();
        };
        let pose = self.body.pose();
        if pose.len() != rig.bones.len() {
            return Vec::new();
        }
        // On the ground, they lie on what they have on their back.
        let sunk = match self.body.is_down() {
            true => self.lowest(around, rig, pose).min(0.0),
            false => 0.0,
        };
        let origin = feet - DVec3::Y * f64::from(sunk);
        let (mut bones, mut on_head) = (pose.to_vec(), Vec::new());
        let head = (self.head.filter(|_| around.equipment))
            .and_then(|item| around.content.head_model(item));
        if let Some((head, model)) = head {
            let larger = around.content.heads.rules.worn;
            wear_head(head, (model, rig), &mut bones, larger, &mut on_head);
        }
        let body = Drawn {
            rig: id,
            skin: frame.custom_skin.unwrap_or(rig.skin),
            over: self.layers(0, around),
            pose: &bones,
            position: around.camera.relative(origin),
            yaw: self.facing,
            scale: 1.0,
            light: around.light,
            flash: self.body.flash(),
        };
        if !frame.add(Layer::World, &body) {
            return Vec::new();
        }
        if let Some((id, model)) = head.and_then(|(head, model)| Some((head.rig?, model))) {
            let head = Drawn {
                rig: id,
                skin: model.skin,
                over: &[],
                pose: &on_head,
                ..body
            };
            frame.add(Layer::World, &head);
        }
        let turned = Affine3A::from_quat(yaw_rotation(self.facing));
        self.items(around.content, rig, pose, false)
            .map(|(kind, matrix)| {
                let place = ModelPlace {
                    origin,
                    matrix: turned * matrix,
                };
                (kind, place, around.light)
            })
            .collect()
    }

    pub(super) fn show_hands(
        &self,
        around: &Surroundings<'_>,
        frame: &mut CreatureFrame,
    ) -> Vec<(ModelKind, Affine3A, PackedLight)> {
        let Some((id, rig)) = rig_of(around.content, HANDS_RIG) else {
            return Vec::new();
        };
        let mut pose = self.hands.pose().to_vec();
        if pose.len() != rig.bones.len() {
            return Vec::new();
        }
        let items: Vec<_> = (self.items(around.content, rig, &pose, true))
            .map(|(kind, matrix)| (kind, matrix, around.light))
            .collect();
        // The other arm only comes up with something.
        if let (None, Some(off)) = (self.shown[1], rig.attachment(AttachPoint::OffHand)) {
            pose[off.bone] = NOTHING;
        }
        let hands = Drawn {
            rig: id,
            skin: frame.custom_skin.unwrap_or(rig.skin),
            over: self.layers(1, around),
            pose: &pose,
            position: Vec3::ZERO,
            yaw: 0.0,
            scale: 1.0,
            light: around.light,
            flash: self.hands.flash(),
        };
        if frame.add(Layer::View, &hands) {
            items
        } else {
            Vec::new()
        }
    }

    /// What the body (0) or the arms (1) wear.
    fn layers(&self, model: usize, around: &Surroundings<'_>) -> &[Garment] {
        if around.equipment {
            self.outfits[model].layers()
        } else {
            &[]
        }
    }

    /// Height of the lowest point of the body and its clothes, over the feet of the model.
    fn lowest(&self, around: &Surroundings<'_>, rig: &Rig, pose: &[Affine3A]) -> f32 {
        let worn = self.layers(0, around).iter();
        let worn = worn.filter_map(|worn| around.content.rigs.get(worn.rig));
        let corners = (std::iter::once(rig).chain(worn))
            .flat_map(Rig::quads)
            .flat_map(|quad| quad.corners.map(|(point, _)| (quad.bone, point)));
        corners
            .filter_map(|(bone, point)| Some(pose.get(bone)?.transform_point3(point).y))
            .fold(f32::INFINITY, f32::min)
    }

    /// The bow in the main hand and which of its pictures shows, while it is drawn.
    fn drawn_bow(&self, content: &Content) -> Option<(ItemId, u8)> {
        let item = self.shown[0]?;
        let bow = content.items.get(item)?.bow.as_ref()?;
        Some((item, u8::try_from(bow.frame(self.tension?)?).ok()?))
    }

    /// What the hands hold, from the model of `rig` posed.
    fn items<'a>(
        &'a self,
        content: &'a Content,
        rig: &'a Rig,
        pose: &'a [Affine3A],
        view: bool,
    ) -> impl Iterator<Item = (ModelKind, Affine3A)> + 'a {
        let held = self.shown.into_iter().zip(HANDS).enumerate();
        held.filter_map(move |(index, (item, point))| {
            let item = item?;
            let grip = grip_of(content, item, view)?;
            // The other hand holds things as in a mirror.
            let grip = if index == 1 {
                Affine3A::from_scale(Vec3::new(-1.0, 1.0, 1.0)) * grip
            } else {
                grip
            };
            let drawn = self.drawn_bow(content).filter(|_| index == 0);
            let stage = drawn.map(|(_, stage)| stage);
            Some((
                ModelKind::Held(item, stage),
                rig.attached(point, pose)? * grip,
            ))
        })
    }
}

fn grip_of(content: &Content, item: ItemId, view: bool) -> Option<Affine3A> {
    let family = GripFamily::of(content.items.get(item)?, &content.blocks);
    let grip = content.grips.of(item, family);
    Some(if view { grip.view } else { grip.held })
}

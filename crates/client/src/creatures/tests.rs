#![allow(clippy::unwrap_used)]

mod cadence;
mod culling;
mod layers;
mod life;

use super::*;
use crate::entities::ClientEntities;
use std::f32::consts::{PI, TAU};
use std::path::Path;
use strata_core::light::PackedLight;
use strata_core::pack::PackSet;
use strata_core::physics::TICK;
use strata_protocol::{EntityAction, EntityState, NetEntity};

const FRAME: f64 = 1.0 / 60.0;

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    Content::load(&packs, &PackSet::default()).0
}

fn spawn(entities: &mut ClientEntities, content: &Content, id: u64, name: &str, at: DVec3) {
    let state = EntityState {
        id: NetEntity(id),
        kind: content.entities.key(&name.parse().unwrap()).unwrap(),
        position: at.to_array(),
        yaw: 0.0,
        item: None,
    };
    entities.spawn_from(state, content);
}

/// Cows in a row before a camera looking north, `distance` blocks away.
fn herd(content: &Content, count: u64, distance: f64) -> ClientEntities {
    let mut entities = ClientEntities::default();
    for id in 0..count {
        let x = (id as f64 / count as f64 - 0.5) * distance;
        let at = DVec3::new(x, 0.0, -distance);
        spawn(&mut entities, content, id, "strata:cow", at);
    }
    entities
}

struct Stage {
    content: Content,
    camera: Camera,
    distance: f32,
    quality: AnimationQuality,
    frame: CreatureFrame,
}

impl Stage {
    fn new() -> Self {
        Self {
            content: content(),
            camera: Camera::new(DVec3::Y * 1.6, 0.0, 0.0, 70.0),
            distance: 64.0,
            quality: AnimationQuality::Full,
            frame: CreatureFrame::default(),
        }
    }

    fn show(&mut self, entities: &mut ClientEntities) -> &CreatureFrame {
        let view = CreatureView {
            content: &self.content,
            camera: &self.camera,
            aspect: 16.0 / 9.0,
            distance: self.distance,
            quality: self.quality,
            equipment: true,
        };
        entities.show_creatures(&view, |_| PackedLight::OPEN_SKY, &mut self.frame);
        &self.frame
    }
}

/// The bones of the only creature after `ticks` of `step` blocks, one image per tick.
fn walk(stage: &mut Stage, ticks: u32, step: DVec3) -> Vec<BoneRows> {
    stage.distance = 1e9;
    let mut entities = ClientEntities::default();
    spawn(
        &mut entities,
        &stage.content,
        1,
        "strata:zombie",
        DVec3::NEG_Z * 10.0,
    );
    for tick in 1..=ticks {
        let at = DVec3::NEG_Z * 10.0 + step * f64::from(tick);
        entities.moved(NetEntity(1), at.to_array(), 0.0);
        entities.advance(TICK);
        stage.camera.position = at - DVec3::NEG_Z * 10.0;
        stage.show(&mut entities);
    }
    stage.frame.bones.clone()
}

/// Something added by hand, before the camera.
fn still(rig: strata_core::content::RigId, pose: &[glam::Affine3A]) -> Drawn<'_> {
    Drawn {
        rig,
        skin: strata_core::content::SkinId::MISSING,
        over: &[],
        pose,
        position: Vec3::ZERO,
        yaw: 0.0,
        scale: 1.0,
        light: PackedLight::DARK,
        flash: 0.0,
    }
}

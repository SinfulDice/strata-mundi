//! What blocks show of their contents: the text of signs, the things on shelves and in
//! flower pots. Sent by the server with each column; nothing here is ever decided.

use super::ClientWorld;
use crate::banner_cloth::{HungBanner, painted_layers};
use crate::models::{ModelKind, ModelPlace, ModelPose};
use crate::sign_ink::WrittenFace;
use glam::DVec3;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::Arc;
use strata_core::banner::BannerLayers;
use strata_core::content::{Axis, Content, Face, Form, FormKind, ItemId};
use strata_core::coords::{BlockPos, ColumnPos};
use strata_core::light::PackedLight;
use strata_core::sign_text::SignText;
use strata_protocol::BlockDisplay;

/// Top of a shelf's plank, and how far from its back things stand.
const SHELF_TOP: f64 = 7.0 / 16.0;
const SHELF_DEPTH: f64 = 4.0 / 16.0;
/// The earth of a flower pot.
const POT_TOP: f64 = 5.0 / 16.0;

#[derive(Debug, Clone)]
enum Shown {
    Sign(Arc<SignText>),
    Items(Vec<Option<ItemId>>),
    Banner(BannerLayers),
}

#[derive(Debug, Default)]
pub(super) struct Displays {
    columns: HashMap<ColumnPos, HashMap<BlockPos, Shown>>,
}

impl Displays {
    pub fn forget(&mut self, column: ColumnPos) {
        self.columns.remove(&column);
    }

    fn set(&mut self, pos: BlockPos, display: Option<BlockDisplay>) {
        let shown = match display {
            Some(BlockDisplay::Sign(text)) if !text.is_blank() => Shown::Sign(Arc::new(text)),
            Some(BlockDisplay::Items(items)) if items.iter().any(Option::is_some) => {
                Shown::Items(items)
            }
            Some(BlockDisplay::Banner(layers)) if !layers.is_empty() => Shown::Banner(layers),
            _ => {
                if let Some(column) = self.columns.get_mut(&pos.column()) {
                    column.remove(&pos);
                }
                return;
            }
        };
        self.columns
            .entry(pos.column())
            .or_default()
            .insert(pos, shown);
    }

    fn near(&self, camera: DVec3, distance: u32) -> impl Iterator<Item = (BlockPos, &Shown)> {
        let reach = f64::from(distance);
        let column_reach = reach + 16.0;
        self.columns
            .iter()
            .filter(move |(column, _)| {
                let centre = |c: i32| f64::from(c) * 16.0 + 8.0;
                (centre(column.x) - camera.x).abs() <= column_reach
                    && (centre(column.z) - camera.z).abs() <= column_reach
            })
            .flat_map(|(_, blocks)| blocks.iter().map(|(&pos, shown)| (pos, shown)))
            .filter(move |(pos, _)| {
                (corner(*pos) + 0.5).distance_squared(camera) <= reach * reach && distance > 0
            })
    }
}

fn corner(pos: BlockPos) -> DVec3 {
    DVec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z))
}

impl ClientWorld {
    /// The server says what the block at `pos` shows; nothing is kept for a column that
    /// is not there.
    pub fn show(&mut self, pos: BlockPos, display: Option<BlockDisplay>) {
        if self.is_loaded(pos) {
            self.displays.set(pos, display);
        }
    }

    /// The things on shelves and in pots within `distance` blocks. A block changed since
    /// (predicted broken, replaced) shows nothing.
    pub fn shown_items(
        &self,
        content: &Content,
        camera: DVec3,
        distance: u32,
    ) -> Vec<(ModelKind, ModelPlace, PackedLight)> {
        let mut models = Vec::new();
        for (pos, shown) in self.displays.near(camera, distance) {
            let form = (content.blocks.get(self.block_at(pos))).and_then(|b| b.form);
            let (Shown::Items(items), Some(form)) = (shown, form) else {
                continue;
            };
            let light = self.light_at(pos);
            for (place, item) in items.iter().take(form.kind.places()).enumerate() {
                if let Some((kind, pose)) = item.and_then(|item| laid(form, pos, place, item)) {
                    models.push((kind, pose.into(), light));
                }
            }
        }
        models
    }

    /// The written faces of the `count` nearest signs seen from their front within
    /// `distance` blocks (0: none), always in the same order for the same signs.
    pub fn written_signs(
        &self,
        content: &Content,
        camera: DVec3,
        distance: u32,
        count: u32,
    ) -> Vec<WrittenFace> {
        let mut faces = Vec::new();
        for (pos, shown) in self.displays.near(camera, distance) {
            let form = (content.blocks.get(self.block_at(pos))).and_then(|b| b.form);
            let (Shown::Sign(text), Some(sign)) = (shown, form.and_then(Form::sign)) else {
                continue;
            };
            let centre = corner(pos) + DVec3::from_array(sign.text_centre());
            if is_before(camera, centre, sign.front) {
                faces.push(WrittenFace {
                    text: Arc::clone(text),
                    centre,
                    front: sign.front,
                    light: self.light_at(pos),
                });
            }
        }
        keep_nearest(&mut faces, camera, count, |face| face.centre);
        faces
    }

    /// The patterns of the `count` nearest banners seen from their front, `distance` being
    /// how far signs are read.
    pub fn hung_banners(
        &self,
        content: &Content,
        camera: DVec3,
        distance: u32,
        count: u32,
    ) -> Vec<HungBanner> {
        let mut banners = Vec::new();
        let distance = distance * BANNER_REACH;
        for (pos, shown) in self.displays.near(camera, distance) {
            let form = (content.blocks.get(self.block_at(pos))).and_then(|b| b.form);
            let (Shown::Banner(layers), Some(state)) = (shown, form.and_then(Form::banner)) else {
                continue;
            };
            let centre = corner(pos) + DVec3::from_array(state.cloth_centre());
            if is_before(camera, centre, state.front) {
                banners.push((centre, pos, state.front, layers));
            }
        }
        // Only the banners kept are worth looking their patterns up.
        keep_nearest(&mut banners, camera, count, |(centre, ..)| *centre);
        (banners.into_iter())
            .map(|(centre, pos, front, layers)| HungBanner {
                layers: painted_layers(content, layers),
                centre,
                front,
                light: self.light_at(pos),
            })
            .collect()
    }
}

/// A pattern is made out from further than writing, for a few rectangles only.
const BANNER_REACH: u32 = 3;

/// Whether the camera is on the side `front` of `centre`.
fn is_before(camera: DVec3, centre: DVec3, front: Face) -> bool {
    let (x, _, z) = front.offset();
    (camera - centre).dot(DVec3::new(f64::from(x), 0.0, f64::from(z))) > 0.0
}

/// The `count` nearest, always in the same order for the same ones.
fn keep_nearest<T>(list: &mut Vec<T>, camera: DVec3, count: u32, centre: impl Fn(&T) -> DVec3) {
    let count = count as usize;
    if list.len() > count {
        let far = |face: &T| centre(face).distance_squared(camera);
        list.sort_by(|a, b| far(a).total_cmp(&far(b)));
        list.truncate(count);
    }
    list.sort_by(|a, b| {
        let key = |face: &T| centre(face).to_array();
        key(a).partial_cmp(&key(b)).unwrap_or(Ordering::Equal)
    });
}

/// Where the thing in `place` stands, facing away from the back of its shelf.
fn laid(form: Form, pos: BlockPos, place: usize, item: ItemId) -> Option<(ModelKind, ModelPose)> {
    if form.kind == FormKind::Pot {
        let pose = ModelPose {
            position: corner(pos) + DVec3::new(0.5, POT_TOP, 0.5),
            yaw: 0.0,
            pitch: 0.0,
        };
        return Some((ModelKind::Potted(item), pose));
    }
    let back = form.back()?;
    let along = (place as f64 + 0.5) / form.kind.places().max(1) as f64;
    let depth = match back {
        Face::North | Face::West => SHELF_DEPTH,
        _ => 1.0 - SHELF_DEPTH,
    };
    let (x, z) = match back.axis() {
        Axis::X => (depth, along),
        _ => (along, depth),
    };
    let (dx, _, dz) = back.opposite().offset();
    let pose = ModelPose {
        position: corner(pos) + DVec3::new(x, SHELF_TOP, z),
        yaw: (dx as f32).atan2(-dz as f32),
        pitch: 0.0,
    };
    Some((ModelKind::Shown(item), pose))
}

#[cfg(test)]
#[path = "displays_tests.rs"]
#[allow(clippy::unwrap_used)]
mod tests;

//! Every skin of the articulated models in one picture, so that a single binding serves
//! all of them whatever their sizes.

use super::texture_array::half;
use crate::avatar::body_rig;
use std::borrow::Cow;
use strata_core::content::{Content, SkinId};
use strata_core::texture::{MAX_SKIN_SIDE, RgbaImage};

/// Largest side of the picture: 64 MB at most on the card.
const MAX_SIDE: u32 = 4096;

type Size = (u32, u32);

pub struct SkinAtlas<'a> {
    pub size: Size,
    /// The skins that fit, as they are drawn, and their top left corner.
    pub pictures: Vec<(Cow<'a, RgbaImage>, Size)>,
    /// Corner and size of each skin, 0 to 1, by `SkinId`, then of the custom one. One that
    /// did not fit has the place of the missing skin.
    pub places: Vec<[f32; 4]>,
    pub custom: CustomPlace,
}

/// Room for a skin the player chooses while playing, of any size a pack's may have.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustomPlace {
    pub corner: Size,
    atlas: Size,
}

impl CustomPlace {
    /// Where `image` goes, as in `SkinAtlas::places`; `None` when it is too large.
    pub fn place_of(&self, image: &RgbaImage) -> Option<[f32; 4]> {
        let size = (image.width(), image.height());
        let fits = size.0.max(size.1) <= MAX_SKIN_SIDE;
        fits.then(|| part_of(self.atlas, self.corner, size))
    }
}

fn part_of(atlas: Size, corner: Size, size: Size) -> [f32; 4] {
    let part = |pixels: u32, side: u32| pixels as f32 / side as f32;
    [
        part(corner.0, atlas.0),
        part(corner.1, atlas.1),
        part(size.0, atlas.0),
        part(size.1, atlas.1),
    ]
}

impl<'a> SkinAtlas<'a> {
    /// `max_size` is the largest block texture kept (0: any): skins finer than that are
    /// halved too. `max_side` is what the card takes.
    pub fn new(content: &'a Content, max_size: u32, max_side: u32) -> Self {
        let skins = content.skins.iter().map(|(id, _, image)| {
            let mut image = Cow::Borrowed(image);
            let mut density = pixels_per_block(content, id, &image).unwrap_or(0.0);
            while max_size > 0 && density / 2.0 >= max_size as f32 && can_halve(size_of(&image)) {
                image = Cow::Owned(half(&image));
                density /= 2.0;
            }
            image
        });
        let player = body_rig(content).map(|rig| rig.skin);
        Self::pack(skins.collect(), player, max_side.min(MAX_SIDE))
    }

    /// `kept` is never made smaller to leave room for the others.
    fn pack(mut skins: Vec<Cow<'a, RgbaImage>>, kept: Option<SkinId>, max_side: u32) -> Self {
        let mut sizes: Vec<Size> = skins.iter().map(|skin| size_of(skin)).collect();
        let custom = sizes.len();
        sizes.push((MAX_SKIN_SIDE, MAX_SKIN_SIDE));
        // These always have a place: the missing skin (the first) and those not reduced.
        let kept = |i: usize| i == 0 || i == custom || Some(i) == kept.map(|id| id.0.into());
        let mut order: Vec<usize> = (0..sizes.len()).collect();
        order.sort_by_key(|&i| (!kept(i), std::cmp::Reverse(sizes[i].1)));
        let mut limit = MAX_SKIN_SIDE;
        let (size, corners) = loop {
            let (size, corners) = smallest(&sizes, &order, max_side);
            if corners.iter().all(Option::is_some) || limit == 1 {
                break (size, corners);
            }
            limit /= 2;
            for (index, size) in sizes.iter_mut().enumerate().filter(|(i, _)| !kept(*i)) {
                while size.0.max(size.1) > limit && can_halve(*size) {
                    *size = (size.0 / 2, size.1 / 2);
                    skins[index] = Cow::Owned(half(&skins[index]));
                }
            }
        };
        let left_out = corners.iter().filter(|corner| corner.is_none()).count();
        if limit < MAX_SKIN_SIDE {
            tracing::warn!(
                side = size.0,
                reduced_to = limit,
                left_out,
                "the packs have too many large skins: they are drawn smaller"
            );
        }
        let place = |index: usize| Some(part_of(size, (*corners.get(index)?)?, sizes[index]));
        let missing = place(0).unwrap_or([0.0, 0.0, 1.0, 1.0]);
        Self {
            size,
            places: (0..sizes.len())
                .map(|index| place(index).unwrap_or(missing))
                .collect(),
            custom: CustomPlace {
                corner: corners[custom].unwrap_or_default(),
                atlas: size,
            },
            pictures: (skins.into_iter().zip(&corners))
                .filter_map(|(skin, corner)| Some((skin, (*corner)?)))
                .collect(),
        }
    }
}

fn size_of(image: &RgbaImage) -> Size {
    (image.width(), image.height())
}

fn can_halve((width, height): Size) -> bool {
    width.is_multiple_of(2) && height.is_multiple_of(2)
}

/// How fine `image` is on the models that name it; or else, for a skin given to creatures
/// one by one, on those it fits. The coarsest counts.
fn pixels_per_block(content: &Content, id: SkinId, image: &RgbaImage) -> Option<f32> {
    let on = |named: bool| {
        let rigs = content.rigs.iter().map(|(_, _, rig)| rig);
        rigs.filter(|rig| !named || rig.skin == id)
            .filter_map(|rig| Some(rig.skin_factor(image)? as f32 * rig.density()))
            .reduce(f32::min)
    };
    if id == SkinId::MISSING {
        return None;
    }
    on(true).or_else(|| on(false))
}

/// Doubles one side, then the other, until all fit or `max_side` is reached.
fn smallest(sizes: &[Size], order: &[usize], max_side: u32) -> (Size, Vec<Option<Size>>) {
    let start = MAX_SKIN_SIDE.min(max_side);
    let (mut width, mut height) = (start, start);
    loop {
        let corners = shelves(sizes, order, (width, height));
        if corners.iter().all(Option::is_some) || height >= max_side {
            return ((width, height), corners);
        }
        if width <= height {
            width = (width * 2).min(max_side);
        } else {
            height = (height * 2).min(max_side);
        }
    }
}

/// The corner of each skin in rows, `None` past the end.
fn shelves(sizes: &[Size], order: &[usize], (width, height): Size) -> Vec<Option<Size>> {
    let mut corners = vec![None; sizes.len()];
    let (mut left, mut top, mut row) = (0, 0, 0);
    for &index in order {
        let size = sizes[index];
        if left + size.0 > width {
            (left, top, row) = (0, top + row, 0);
        }
        if left + size.0 <= width && top + size.1 <= height {
            corners[index] = Some((left, top));
            left += size.0;
            row = row.max(size.1);
        }
    }
    corners
}

#[cfg(test)]
#[path = "skin_atlas_tests.rs"]
mod tests;

//! Every skin of the articulated models in one picture, so that a single binding serves
//! all of them whatever their sizes.

use super::texture_array::half;
use strata_core::content::{Content, SkinId};
use strata_core::texture::{Rgba, RgbaImage};

pub struct SkinAtlas {
    pub image: RgbaImage,
    /// Corner and size of each skin, 0 to 1, by `SkinId`. One that did not fit has the
    /// place of the missing skin.
    pub places: Vec<[f32; 4]>,
}

/// Pixels per block of the plainest skins: finer ones are compared to it.
const PLAIN: u32 = 16;

impl SkinAtlas {
    /// `max_size` is the largest block texture kept (0: any): skins finer than that are
    /// halved too. `max_side` is what the card takes.
    pub fn new(content: &Content, max_size: u32, max_side: u32) -> Self {
        let skins = (content.skins.iter()).map(|(id, _, image)| {
            let widths = (content.rigs.iter())
                .filter(|(_, _, rig)| rig.skin == id && id != SkinId::MISSING)
                .map(|(_, _, rig)| rig.texture_size().0);
            let mut finer = widths.min().map_or(1, |width| image.width() / width.max(1));
            let mut image = image.clone();
            while max_size > 0 && finer * PLAIN > max_size && finer.is_multiple_of(2) {
                image = half(&image);
                finer /= 2;
            }
            image
        });
        Self::pack(&skins.collect::<Vec<_>>(), max_side)
    }

    /// Rows of pictures, the tallest first, in a square that doubles until all fit.
    fn pack(skins: &[RgbaImage], max_side: u32) -> Self {
        let mut order: Vec<usize> = (0..skins.len()).collect();
        // The missing skin (the first) always has a place.
        order.sort_by_key(|&i| (i != 0, std::cmp::Reverse(skins[i].height())));
        let mut side = 64.min(max_side);
        let corners = loop {
            let corners = shelves(skins, &order, side);
            if corners.iter().all(Option::is_some) || side >= max_side {
                break corners;
            }
            side = (side * 2).min(max_side);
        };
        let left_out = corners.iter().filter(|c| c.is_none()).count();
        if left_out > 0 {
            tracing::warn!(left_out, side, "too many skins for the graphics card");
        }
        let mut image = RgbaImage::new(side, side, Rgba([0; 4]));
        for (skin, corner) in skins.iter().zip(&corners) {
            if let Some((left, top)) = *corner {
                for (x, y) in
                    (0..skin.height()).flat_map(|y| (0..skin.width()).map(move |x| (x, y)))
                {
                    image.set(left + x, top + y, skin.get(x, y));
                }
            }
        }
        let part = |pixels: u32| pixels as f32 / side as f32;
        let place = |index: usize| {
            let (left, top) = (*corners.get(index)?)?;
            let skin = &skins[index];
            Some([
                part(left),
                part(top),
                part(skin.width()),
                part(skin.height()),
            ])
        };
        let missing = place(0).unwrap_or([0.0, 0.0, 1.0, 1.0]);
        let places = (0..skins.len()).map(|index| place(index).unwrap_or(missing));
        Self {
            places: places.collect(),
            image,
        }
    }
}

/// The corner of each skin in a square of this side, `None` past its end.
fn shelves(skins: &[RgbaImage], order: &[usize], side: u32) -> Vec<Option<(u32, u32)>> {
    let mut corners = vec![None; skins.len()];
    let (mut left, mut top, mut height) = (0, 0, 0);
    for &index in order {
        let skin = &skins[index];
        if left + skin.width() > side {
            (left, top, height) = (0, top + height, 0);
        }
        if left + skin.width() <= side && top + skin.height() <= side {
            corners[index] = Some((left, top));
            left += skin.width();
            height = height.max(skin.height());
        }
    }
    corners
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skin(width: u32, height: u32, shade: u8) -> RgbaImage {
        RgbaImage::new(width, height, Rgba([shade, 0, 0, 255]))
    }

    #[test]
    fn skins_of_all_sizes_keep_their_pixels() {
        let sizes = [
            (16, 16),
            (64, 32),
            (512, 512),
            (64, 64),
            (128, 16),
            (16, 64),
        ];
        let skins: Vec<_> = (sizes.iter().enumerate())
            .map(|(i, &(w, h))| skin(w, h, i as u8 + 1))
            .collect();
        let atlas = SkinAtlas::pack(&skins, 8192);
        let side = atlas.image.width() as f32;
        for (skin, [x, y, w, h]) in skins.iter().zip(&atlas.places) {
            let [x, y, w, h] = [x, y, w, h].map(|v| (v * side) as u32);
            assert_eq!((w, h), (skin.width(), skin.height()));
            for corner in [
                (x, y),
                (x + w - 1, y),
                (x, y + h - 1),
                (x + w - 1, y + h - 1),
            ] {
                assert_eq!(atlas.image.get(corner.0, corner.1), skin.get(0, 0));
            }
        }
    }

    #[test]
    fn a_skin_the_card_cannot_take_shows_the_missing_one() {
        let atlas = SkinAtlas::pack(&[skin(16, 16, 1), skin(512, 512, 2), skin(64, 64, 3)], 128);
        assert_eq!(atlas.image.width(), 128);
        assert_eq!(atlas.places[1], atlas.places[0]);
        assert_ne!(atlas.places[2], atlas.places[0]);
        assert_eq!(SkinAtlas::pack(&[], 128).places.len(), 0);
    }
}

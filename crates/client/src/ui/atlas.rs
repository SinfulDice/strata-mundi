use super::rect::Rect;
use std::collections::HashMap;
use strata_core::content::{Content, Face, Item, ItemId, ItemKind, Paint};
use strata_core::font::Font;
use strata_core::texture::{Rgba, RgbaImage, shape_icon, upscale};

/// Twice `MAX_FONT_ATLAS` high: the font (top left) always fits, icons fill the rest.
const ATLAS_WIDTH: u32 = 2048;
const ATLAS_HEIGHT: u32 = 1024;
/// World captures (16:9), drawn into slots at the bottom of the atlas when needed.
pub const ICON_SIZE: (u32, u32) = (96, 54);
const WORLD_ICON_SLOTS: u32 = 20;
const WORLD_ICONS_PER_ROW: u32 = ATLAS_WIDTH / ICON_SIZE.0;
/// First row kept free for world captures.
const WORLD_ICONS_TOP: u32 =
    ATLAS_HEIGHT - WORLD_ICON_SLOTS.div_ceil(WORLD_ICONS_PER_ROW) * ICON_SIZE.1;
/// The map of the generation editor, above the world captures.
const PREVIEW_SIZE: u32 = 96;
const PREVIEW_TOP: u32 = WORLD_ICONS_TOP - PORTRAIT_SIZE.1;
/// The player as they are dressed, beside that map.
pub const PORTRAIT_SIZE: (u32, u32) = (96, 160);
/// Icons are drawn twice the texture resolution (crisp at the 16-pixel slot size scaled up).
const MAX_ICON: u32 = 64;
const MIN_ICON: u32 = 16;

/// One texture holding everything the interface draws: font, item icons, a white pixel.
pub struct UiAtlas {
    pub image: RgbaImage,
    pub font: Font,
    pub white: Rect,
    /// Icon of each item, by `ItemId` index.
    icons: Vec<Option<Rect>>,
    /// Banner patterns, brightened so that a dye's colour multiplies them as it is.
    patterns: Vec<Option<Rect>>,
    dyes: Vec<Rgba>,
    /// What a dye colours of the icon of an item, brightened too.
    dyed: HashMap<ItemId, Rect>,
}

impl UiAtlas {
    pub fn build(content: &Content, font: Font) -> Self {
        let mut image = RgbaImage::new(ATLAS_WIDTH, ATLAS_HEIGHT, Rgba([0; 4]));
        image.draw(&font.atlas, 0, 0);
        let white_y = font.atlas.height();
        image.set(0, white_y, Rgba([255; 4]));
        let white = Rect::new(0, white_y as i32, 1, 1);
        let font_corner = (font.atlas.width(), white_y + 2);
        let patterns = content.banners.patterns();
        let wanted = (content.textures.resolution * 2).min(MAX_ICON);
        let icon_size = fitting_icon(
            content.items.len() + patterns.len() + content.dyed_icons.len(),
            wanted,
            font_corner,
        );
        let mut places = icon_places(icon_size, font_corner);
        let icons = content
            .items
            .iter()
            .map(|(_, _, item)| {
                let icon = item_icon(content, item, icon_size)?;
                let Some((x, y)) = places.next() else {
                    tracing::warn!("interface atlas full: some item icons are missing");
                    return None;
                };
                image.draw(&icon, x, y);
                Some(Rect::new(x as i32, y as i32, icon_size, icon_size))
            })
            .collect();
        let white_dye = Paint::of(Rgba([255; 4]));
        let patterns = (patterns.iter())
            .map(|pattern| {
                let picture = content.textures.images.get(pattern.texture)?;
                let Some((x, y)) = places.next() else {
                    tracing::warn!("interface atlas full: some banner patterns are missing");
                    return None;
                };
                image.draw(&white_dye.image(&upscale(picture, icon_size)), x, y);
                Some(Rect::new(x as i32, y as i32, icon_size, icon_size))
            })
            .collect();
        let dyed = (content.dyed_icons.iter())
            .filter_map(|(item, picture)| {
                let Some((x, y)) = places.next() else {
                    tracing::warn!("interface atlas full: some dyed icons are missing");
                    return None;
                };
                image.draw(&white_dye.image(&upscale(picture, icon_size)), x, y);
                let place = Rect::new(x as i32, y as i32, icon_size, icon_size);
                Some((*item, place))
            })
            .collect();
        Self {
            dyed,
            image,
            font,
            white,
            icons,
            patterns,
            dyes: content.dyes.iter().map(|dye| dye.color).collect(),
        }
    }

    pub fn icon(&self, item: ItemId) -> Option<Rect> {
        self.icons.get(usize::from(item.0)).copied().flatten()
    }

    pub fn dyed(&self, item: ItemId) -> Option<Rect> {
        self.dyed.get(&item).copied()
    }

    /// The picture and the colour of a layer of a banner (`LayerPlaces`).
    pub fn banner_layer(&self, pattern: u8, dye: u8) -> Option<(Rect, Rgba)> {
        let picture = self.patterns.get(usize::from(pattern)).copied().flatten()?;
        Some((picture, *self.dyes.get(usize::from(dye))?))
    }

    /// Where world capture number `slot` goes (`None` beyond the reserved slots).
    pub fn world_icon_slot(slot: usize) -> Option<Rect> {
        let slot = u32::try_from(slot).ok().filter(|&s| s < WORLD_ICON_SLOTS)?;
        let x = (slot % WORLD_ICONS_PER_ROW) * ICON_SIZE.0;
        let y = WORLD_ICONS_TOP + (slot / WORLD_ICONS_PER_ROW) * ICON_SIZE.1;
        Some(Rect::new(x as i32, y as i32, ICON_SIZE.0, ICON_SIZE.1))
    }

    /// Where a map of `size` pixels goes (`None` if larger than the place kept for it).
    pub fn preview_slot(size: (u32, u32)) -> Option<Rect> {
        let fits = size.0 <= PREVIEW_SIZE && size.1 <= PREVIEW_SIZE && size.0 * size.1 > 0;
        fits.then(|| Rect::new(0, PREVIEW_TOP as i32, size.0, size.1))
    }

    pub fn portrait_slot() -> Rect {
        let (width, height) = PORTRAIT_SIZE;
        Rect::new(PREVIEW_SIZE as i32, PREVIEW_TOP as i32, width, height)
    }

    /// Glyph rectangle in the atlas and pen advance, in atlas pixels.
    pub fn glyph(&self, ch: char) -> (Rect, u32) {
        let glyph = self.font.glyph(ch);
        let rect = Rect::new(
            glyph.x as i32,
            glyph.y as i32,
            glyph.width,
            self.font.line_height * self.font.density,
        );
        (rect, glyph.advance)
    }
}

/// Cells for icons of `size` pixels, around the corner the font takes.
fn icon_places(size: u32, font: (u32, u32)) -> impl Iterator<Item = (u32, u32)> {
    let rows = (0..PREVIEW_TOP / size).map(move |row| row * size);
    rows.flat_map(move |y| {
        let first = if y < font.1 { font.0.div_ceil(size) } else { 0 };
        (first..ATLAS_WIDTH / size).map(move |column| (column * size, y))
    })
}

/// The largest icons, `wanted` pixels at most, of which `count` fit.
fn fitting_icon(count: usize, wanted: u32, font: (u32, u32)) -> u32 {
    let mut size = wanted;
    while size > MIN_ICON && icon_places(size, font).count() < count {
        size /= 2;
    }
    size
}

/// Icon of an item: blocks drawn in three-quarter view, plants, doors and other items flat.
pub fn item_icon(content: &Content, item: &Item, size: u32) -> Option<RgbaImage> {
    let image = |layer| content.textures.images.get(layer);
    let icon = match item.kind {
        ItemKind::Block(block) => {
            let block = content.blocks.get(block)?;
            let face = |f: Face| image(block.texture(f));
            if let Some(icon) = block.flat_icon() {
                upscale(image(icon)?, size)
            } else {
                let faces = [face(Face::Up)?, face(Face::South)?, face(Face::East)?];
                shape_icon(block.item_shape(), faces, size)
            }
        }
        ItemKind::Flat(texture) => upscale(image(texture)?, size),
    };
    Some(match item.paint {
        Some(paint) => paint.image(&icon),
        None => icon,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_shrink_until_they_all_fit_beside_the_font() {
        let font = (512, 514);
        assert_eq!(fitting_icon(1000, 32, font), 32);
        assert_eq!(fitting_icon(1000, 64, font), 32);
        let apart = |(x, y): (u32, u32)| x >= font.0 || y >= font.1;
        assert!(icon_places(32, font).all(apart));
        assert!(icon_places(32, font).all(|(_, y)| y + 32 <= PREVIEW_TOP));
    }
}

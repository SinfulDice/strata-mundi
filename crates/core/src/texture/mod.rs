//! Deterministic textures: procedural materials and text sprites drawn from a global palette,
//! or PNG files, layered across packs and resource packs.

mod art;
mod color;
mod cracks;
mod generate;
mod image;
mod isometric;
mod multi;
mod noise;
mod patterns;
mod recipe;
mod relief;
mod skin;
mod sprite;

pub use art::ArtLayer;
pub use color::{HexColor, Palette, PaletteFile, Ramp, linear_to_srgb, parse_hex, srgb_to_linear};
pub(crate) use generate::compose;
pub use generate::{Generated, Source, generate, seed_of, upscale};
pub use image::{Rgba, RgbaImage};
pub(crate) use isometric::shaded;
pub use isometric::shape_icon;
pub use multi::{Connection, DEFAULT_FRAME_TIME, Frames, Layout, MAX_IMAGES};
pub use recipe::{BASE_SIZE, ColorRef, Pattern, TextureRecipe};
pub use skin::{
    MAX_SKIN_SIDE, Rect, SkinLayer, SkinRecipe, check_size, paint_layers, paint_skin, unfold,
    unfolded_size,
};

use super::art::{self, ArtLayer};
use super::color::{HexColor, Palette, Ramp};
use super::multi::{Connection, Frames, MAX_FRAME_TIME, MAX_IMAGES};
use super::{Rgba, RgbaImage, patterns, sprite};
use crate::id::Identifier;
use serde::Deserialize;
use std::collections::BTreeMap;

/// Size of procedurally generated textures, in pixels.
pub const BASE_SIZE: u32 = 16;
const MAX_OCTAVES: u32 = 6;
const MAX_CLUSTERS: u32 = 64;

/// How a texture is drawn, from a `textures/<name>.ron` file. Colors always come from
/// named ramps of the global palette, so a resource pack can restyle everything at once.
#[derive(Debug, Clone, Deserialize)]
pub enum TextureRecipe {
    /// A whole texture painted with one ramp and one pattern.
    Material { ramp: String, pattern: Pattern },
    /// `base` with a pattern painted on top (transparent pixels keep the base).
    Overlay {
        base: Identifier,
        ramp: String,
        pattern: Pattern,
    },
    /// `base` sprinkled with small ore clusters, lit from the top left.
    Ore {
        base: Identifier,
        ramp: String,
        #[serde(default = "default_clusters")]
        clusters: u32,
    },
    /// `base` carved: its colours evened out by `smooth` (0 to 1), then each pixel
    /// darkened (`1` to `4`, `4` the darkest) or lightened (`5` to `8`) by the character
    /// of `rows`, `.` leaving it, `_` cutting it out and those of `colors` painting it.
    Relief {
        base: Identifier,
        #[serde(default)]
        smooth: f32,
        #[serde(default)]
        colors: BTreeMap<char, ColorRef>,
        rows: Vec<String>,
    },
    /// Hand-drawn pixel art: one character per pixel, `.` = transparent.
    Sprite {
        colors: BTreeMap<char, ColorRef>,
        rows: Vec<String>,
    },
    /// Another texture with some ramps swapped: one drawing, many materials.
    Recolor {
        base: Identifier,
        swap: BTreeMap<String, String>,
    },
    /// One cell of a painting, made by the block that hangs it (`Placement::Painting`).
    Painting {
        art: Vec<ArtLayer>,
        size: (u8, u8),
        cell: (u8, u8),
    },
    /// Pixels drawn by the engine (the heads of creatures, from their models).
    #[serde(skip)]
    Drawn(RgbaImage),
    /// Images played in a loop, `frame_time` ticks (1/20 s) each.
    Animated {
        frames: Frames,
        #[serde(default = "default_frame_time")]
        frame_time: u32,
    },
    /// One image picked per block from its position; `weights` default to all equal.
    Random {
        variants: Frames,
        #[serde(default)]
        weights: Vec<u32>,
    },
    /// `base` losing its border on the sides where the same block continues.
    Connected {
        base: Identifier,
        connect: Connection,
        #[serde(default = "default_border")]
        border: u32,
    },
}

#[derive(Debug, Clone, Deserialize)]
pub enum Pattern {
    /// Value noise; `cells` = lattice cells across the texture on x and y.
    Noise { cells: (u32, u32), octaves: u32 },
    /// Tree rings with a bark border (log ends).
    Rings { border: String },
    /// Horizontal boards with dark seams (planks).
    Planks { boards: u32 },
    /// Foliage with see-through holes.
    Leaves { holes: f32 },
    /// Vertical ribs (cactus).
    Stripes { period: u32 },
    /// Jagged band hanging from the top edge (grass on the side of dirt).
    TopFringe { depth: u32 },
    /// Border only, transparent center with glints (glass).
    Frame,
    /// Uneven patches over about `cover` of the surface (moss), thicker at the bottom.
    Patches { cover: f32 },
    /// Cracks of a block being broken, stage `stage` of `stages`; the stages of a series
    /// share `seed`, so each one grows the cracks of the one before.
    Cracks { stage: u32, stages: u32, seed: u32 },
}

/// A sprite color: `("ramp", level)` or a fixed `"#rrggbb"`.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum ColorRef {
    Ramp(String, usize),
    Hex(HexColor),
}

fn default_clusters() -> u32 {
    4
}

fn default_frame_time() -> u32 {
    super::multi::DEFAULT_FRAME_TIME
}

fn default_border() -> u32 {
    1
}

/// What a recipe needs to draw itself.
pub struct Painter<'a> {
    pub palette: &'a Palette,
    pub swap: &'a BTreeMap<String, String>,
    pub seed: u64,
}

impl Painter<'_> {
    pub fn ramp(&self, name: &str) -> Result<&Ramp, String> {
        let name = self.swap.get(name).map_or(name, String::as_str);
        self.palette
            .ramp(name)
            .ok_or_else(|| format!("unknown palette ramp `{name}`"))
    }

    pub fn color(&self, color: &ColorRef) -> Result<Rgba, String> {
        match color {
            ColorRef::Hex(hex) => Ok(hex.0),
            ColorRef::Ramp(name, level) => {
                let ramp = self.ramp(name)?;
                ramp.get(*level)
                    .copied()
                    .ok_or_else(|| format!("ramp `{name}` has no level {level}"))
            }
        }
    }
}

impl TextureRecipe {
    /// Texture this recipe is painted on top of.
    pub fn base(&self) -> Option<&Identifier> {
        match self {
            Self::Overlay { base, .. } | Self::Ore { base, .. } | Self::Relief { base, .. } => {
                Some(base)
            }
            _ => None,
        }
    }

    /// Animations, variants and connected textures: drawn by `generate` as several images.
    pub fn is_multi(&self) -> bool {
        matches!(
            self,
            Self::Animated { .. } | Self::Random { .. } | Self::Connected { .. }
        )
    }

    /// Paints this recipe's own pixels on a transparent `BASE_SIZE` canvas; the caller
    /// composes it over the base texture, whatever the base resolution.
    pub fn paint_layer(&self, painter: &Painter<'_>) -> Result<RgbaImage, String> {
        let blank = RgbaImage::new(BASE_SIZE, BASE_SIZE, Rgba([0; 4]));
        match self {
            Self::Material { ramp, pattern } | Self::Overlay { ramp, pattern, .. } => {
                patterns::paint(blank, painter.ramp(ramp)?, pattern, painter)
            }
            Self::Ore { ramp, clusters, .. } => Ok(patterns::ore(
                blank,
                painter.ramp(ramp)?,
                *clusters,
                painter.seed,
            )),
            Self::Painting { art, size, cell } => Ok(art::paint(art, *size, *cell)),
            Self::Sprite { colors, rows } => sprite::draw(colors, rows, painter),
            Self::Drawn(image) => Ok(image.clone()),
            _ => Err("recolors and multi-image textures are resolved by `generate`".into()),
        }
    }

    /// Pack data must never freeze or crash the game: parameters are bounded.
    pub fn validate(&self) -> Result<(), String> {
        match self {
            Self::Ore { clusters, .. } => at_most("clusters", *clusters, MAX_CLUSTERS),
            Self::Material { pattern, .. } | Self::Overlay { pattern, .. } => match pattern {
                Pattern::Noise { cells, octaves } => {
                    at_most("octaves", *octaves, MAX_OCTAVES)?;
                    at_most("cells", cells.0.max(cells.1), BASE_SIZE)
                }
                Pattern::Planks { boards } => at_most("boards", *boards, BASE_SIZE),
                Pattern::Stripes { period } => at_most("period", *period, BASE_SIZE),
                Pattern::TopFringe { depth } => at_most("depth", *depth, BASE_SIZE),
                Pattern::Patches { cover } if !(0.0..=1.0).contains(cover) => {
                    Err("`cover` must be between 0 and 1".into())
                }
                Pattern::Leaves { holes } if !(0.0..=1.0).contains(holes) => {
                    Err("`holes` must be between 0 and 1".into())
                }
                Pattern::Cracks { stage, stages, .. } => {
                    at_most("stages", *stages, BASE_SIZE)?;
                    if *stage >= *stages {
                        return Err("`stage` must be below `stages`".into());
                    }
                    Ok(())
                }
                Pattern::Leaves { .. }
                | Pattern::Patches { .. }
                | Pattern::Rings { .. }
                | Pattern::Frame => Ok(()),
            },
            Self::Animated { frames, frame_time } => {
                frames.validate()?;
                if *frame_time == 0 {
                    return Err("`frame_time` must be at least 1".into());
                }
                at_most("frame_time", *frame_time, MAX_FRAME_TIME)
            }
            Self::Random { variants, weights } => {
                variants.validate()?;
                validate_weights(weights, variants.count())
            }
            Self::Connected { border, .. } => at_most("border", *border, BASE_SIZE / 4),
            Self::Relief {
                smooth,
                colors,
                rows,
                ..
            } => super::relief::validate(*smooth, colors, rows),
            Self::Painting { art, .. } => art::validate(art),
            Self::Sprite { .. } | Self::Recolor { .. } | Self::Drawn(_) => Ok(()),
        }
    }
}

fn validate_weights(weights: &[u32], count: u32) -> Result<(), String> {
    if !weights.is_empty() && weights.len() != count as usize {
        return Err(format!("{} weights for {count} variants", weights.len()));
    }
    if weights.iter().any(|&w| w == 0 || w > MAX_IMAGES) {
        return Err(format!("weights must be between 1 and {MAX_IMAGES}"));
    }
    Ok(())
}

fn at_most(name: &str, value: u32, max: u32) -> Result<(), String> {
    if value <= max {
        Ok(())
    } else {
        Err(format!("`{name}` is {value}, the maximum is {max}"))
    }
}

//! Choices of the graphics settings.

use serde::{Deserialize, Serialize};

/// How many plants (crossed planes) are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Vegetation {
    #[default]
    Full,
    /// One plant in `REDUCED_SHARE`, chosen by position so it never flickers.
    Reduced,
    Off,
}

impl Vegetation {
    pub const ALL: [Vegetation; 3] = [Self::Full, Self::Reduced, Self::Off];
    pub const REDUCED_SHARE: u32 = 3;

    pub const fn id(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Reduced => "reduced",
            Self::Off => "off",
        }
    }
}

/// How the clouds are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CloudMode {
    Off,
    /// One flat layer: a single face per cloud cell.
    Flat,
    /// Volumes with sides, top and underside.
    #[default]
    Full,
}

impl CloudMode {
    pub const ALL: [CloudMode; 3] = [Self::Off, Self::Flat, Self::Full];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Flat => "flat",
            Self::Full => "full",
        }
    }
}

/// How many particles (block fragments, drips, bubbles) are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ParticleMode {
    Off,
    /// A quarter of each burst, fewer drips, a smaller pool.
    Reduced,
    #[default]
    Full,
}

impl ParticleMode {
    pub const ALL: [ParticleMode; 3] = [Self::Off, Self::Reduced, Self::Full];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Reduced => "reduced",
            Self::Full => "full",
        }
    }
}

/// Map of the generation editor: its size, or none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MapPreview {
    Off,
    /// Half the pixels on each side, as wide an area.
    Coarse,
    #[default]
    Detailed,
}

impl MapPreview {
    pub const ALL: [MapPreview; 3] = [Self::Off, Self::Coarse, Self::Detailed];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Coarse => "coarse",
            Self::Detailed => "detailed",
        }
    }
}

/// How light is computed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Lighting {
    /// Sky and lamps, on a background thread.
    #[default]
    Full,
    /// Nothing computed: everything is lit like the open sky.
    Flat,
}

impl Lighting {
    pub const ALL: [Lighting; 2] = [Self::Full, Self::Flat];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Flat => "flat",
        }
    }
}

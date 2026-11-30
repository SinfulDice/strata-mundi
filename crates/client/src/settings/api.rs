use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// Graphics API, chosen when the game starts (`WGPU_BACKEND` and `--backend` win).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GraphicsApi {
    /// Vulkan; on Windows, Direct3D 12 when Vulkan is missing or only runs on the processor.
    #[default]
    Auto,
    Vulkan,
    Dx12,
}

impl GraphicsApi {
    pub const ALL: [GraphicsApi; 3] = [Self::Auto, Self::Vulkan, Self::Dx12];

    /// The choices that make sense on this system.
    pub fn available() -> &'static [GraphicsApi] {
        if cfg!(windows) {
            &Self::ALL
        } else {
            &Self::ALL[..2]
        }
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Vulkan => "vulkan",
            Self::Dx12 => "dx12",
        }
    }
}

impl fmt::Display for GraphicsApi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

impl FromStr for GraphicsApi {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|api| api.id() == text)
            .ok_or_else(|| format!("unknown graphics API `{text}` (expected auto, vulkan or dx12)"))
    }
}

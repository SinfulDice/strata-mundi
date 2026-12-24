//! What the player looks like.

use serde::{Deserialize, Serialize};
use strata_core::content::SkinDesign;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SkinChoice {
    /// The one of the packs.
    #[default]
    Default,
    /// The one made in the editor.
    Made,
    /// A picture of the skins folder.
    File,
}

/// Each look is kept while another is worn.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SkinSettings {
    pub worn: SkinChoice,
    /// Name of a file of the skins folder.
    pub file: String,
    pub design: SkinDesign,
}

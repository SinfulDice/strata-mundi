//! What the packs write about families of blocks.

use crate::content::{PaintDef, Placement, RenderKind};
use crate::crafting::IngredientDef;
use crate::id::Identifier;
use crate::texture::{ColorRef, Pattern};
use serde::Deserialize;
use std::collections::BTreeMap;

/// `block_families/<name>.ron`: materials, and the forms made of each.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "BlockFamily", deny_unknown_fields)]
pub struct BlockFamilyDef {
    /// Blocks the family starts from; the generated ones inherit all they do not change.
    pub materials: Vec<Identifier>,
    /// End of the materials' names left out of the generated ones (`oak_planks` with
    /// `_planks` gives `oak_stairs`).
    #[serde(default)]
    pub strip: Option<String>,
    /// More materials, copies of each one above in other colours.
    #[serde(default)]
    pub recolors: Option<RecolorsDef>,
    /// The same material in the colour of each dye.
    #[serde(default)]
    pub colors: Option<ColorsDef>,
    /// Forms of the material itself (`block_forms/`).
    #[serde(default)]
    pub shapes: Vec<Identifier>,
    /// Worked versions of the material (polished, bricks…), each with its own forms.
    #[serde(default)]
    pub variants: BTreeMap<Identifier, VariantDef>,
    /// The stonecutter makes them.
    #[serde(default = "yes")]
    pub cutting: bool,
    /// Tags given to the items of a form (`strata:slab` → `strata:wooden_slabs`).
    #[serde(default)]
    pub tags: BTreeMap<Identifier, Vec<Identifier>>,
    /// Blocks not generated.
    #[serde(default)]
    pub except: Vec<Identifier>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename = "Variant", default, deny_unknown_fields)]
pub struct VariantDef {
    pub shapes: Vec<Identifier>,
}

/// One block per palette ramp of `into`, named like it, drawn with that ramp instead of
/// `ramp`: a family of sixteen colours takes one block file.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Recolors", deny_unknown_fields)]
pub struct RecolorsDef {
    pub ramp: String,
    pub into: Vec<String>,
}

/// One block per dye (`dyes/`), painted when it is drawn: sixteen colours take the
/// textures of one. They are named after their dye (`white_wool` gives `red_wool`) by
/// `block-form-<ns>-<family>`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Colors", deny_unknown_fields)]
pub struct ColorsDef {
    /// The colour of the material, whose name starts with it.
    pub own: Identifier,
    /// How the others are painted, if not like the material.
    #[serde(default)]
    pub paint: Option<PaintDef>,
    /// The grey texture of the others, if not the material's.
    #[serde(default)]
    pub texture: Option<Identifier>,
    /// Dyes the material, `D` being the dye; learnt for every colour at once.
    #[serde(default)]
    pub recipe: Option<FormRecipe>,
    /// Tags every colour gets.
    #[serde(default)]
    pub tags: Vec<Identifier>,
}

/// `block_forms/<name>.ron`: how a form is made out of a block.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "BlockForm", deny_unknown_fields)]
pub struct BlockFormDef {
    /// Name of the generated block, `{}` standing for the source's.
    pub id: String,
    /// Made over this other form of the family when it has it (cracks on bricks).
    #[serde(default)]
    pub on: Option<Identifier>,
    /// Crafted from this other form of the family when it has it (bricks from polished).
    #[serde(default)]
    pub from: Option<Identifier>,
    #[serde(default)]
    pub placement: Placement,
    /// Creative tab; the source's if absent.
    #[serde(default)]
    pub category: Option<Identifier>,
    /// How its textures are drawn over the source's, which it keeps if absent.
    #[serde(default)]
    pub textures: Option<FormTextures>,
    /// Flat picture of the item, instead of the block seen at an angle.
    #[serde(default)]
    pub icon: Option<FormPaint>,
    /// A flat picture shared by every material, painted like the block.
    #[serde(default)]
    pub shared_icon: Option<Identifier>,
    /// What it does not take from its source.
    #[serde(default)]
    pub changes: FormChanges,
    /// In a crafting grid, `#` being the source.
    #[serde(default)]
    pub recipe: Option<FormRecipe>,
    /// Back to the source in a crafting grid, `#` being the form.
    #[serde(default)]
    pub back: Option<FormRecipe>,
    /// How many the stonecutter makes of one source (0: it does not).
    #[serde(default)]
    pub cutting: u16,
    /// The source cooked gives the form.
    #[serde(default)]
    pub cooking: bool,
    #[serde(default)]
    pub tags: Vec<Identifier>,
    /// Tags of the material the form gets too.
    #[serde(default)]
    pub inherited_tags: Vec<Identifier>,
}

#[derive(Debug, Clone, Deserialize)]
pub enum FormTextures {
    All(FormPaint),
    /// Another texture as it is, one for every material.
    Use(Identifier),
    Column {
        end: FormPaint,
        side: FormPaint,
    },
    /// The two halves of a door.
    Halves {
        upper: FormPaint,
        lower: FormPaint,
    },
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename = "Changes", default, deny_unknown_fields)]
pub struct FormChanges {
    pub hardness: Option<f32>,
    pub render: Option<RenderKind>,
    pub max_stack: Option<u16>,
    /// Never falls by structural integrity: what holds it is said by its placement.
    pub rigid: bool,
    pub climbable: bool,
}

/// A drawing over the source's texture (that of its sides).
#[derive(Debug, Clone, Deserialize)]
pub enum FormPaint {
    Relief {
        #[serde(default)]
        smooth: f32,
        #[serde(default)]
        colors: BTreeMap<char, ColorRef>,
        rows: Vec<String>,
    },
    Overlay {
        ramp: String,
        pattern: Pattern,
    },
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "FormRecipe", deny_unknown_fields)]
pub struct FormRecipe {
    pub pattern: Vec<String>,
    /// Ingredients other than `#`.
    #[serde(default)]
    pub key: BTreeMap<char, IngredientDef>,
    pub count: u16,
}

fn yes() -> bool {
    true
}

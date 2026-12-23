//! One form of one block: its block definition, textures, recipes and tags, as if the
//! pack had written each of them.

use super::defs::{BlockFormDef, FormPaint, FormRecipe, FormTextures};
use super::expand::{Expansion, Made, named};
use super::{FamilyMember, GeneratedRecipe};
use crate::content::{BlockDef, BlockTextures, Face, Placement};
use crate::cooking::{CookingDef, CuttingDef, DEFAULT_COOK_TIME};
use crate::crafting::{IngredientDef, RecipeDef, ResultDef};
use crate::id::Identifier;
use crate::pack::Sourced;
use crate::texture::TextureRecipe;

/// Stands for the source in the pattern of a form.
const SOURCE: char = '#';
/// Texture of the upper half of a door.
const UPPER: &str = "{}_upper";
/// Stands for the dye in the recipe of a colour.
const DYE: char = 'D';
const COOKING_XP: f32 = 0.1;

/// A form to make: drawn and named over `on`, crafted from `from`.
pub(super) struct Making<'a> {
    pub form_id: &'a Identifier,
    pub form: &'a BlockFormDef,
    pub material: &'a Identifier,
    /// The material whose page and place in the lists it shares.
    pub root: &'a Identifier,
    pub on: Identifier,
    pub from: Made,
}

impl Expansion<'_> {
    pub(super) fn make(&mut self, making: &Making<'_>) -> Option<Made> {
        let Making { form, on, .. } = making;
        let stem = match self.family.strip.as_deref() {
            Some(end) => on.name().strip_suffix(end).unwrap_or(on.name()),
            None => on.name(),
        };
        let id = form.id.replace("{}", stem);
        let Ok(block) = Identifier::new(on.namespace(), &id) else {
            self.error(format!(
                "form `{}`: `{id}` cannot name a block",
                making.form_id
            ));
            return None;
        };
        if self.family.except.contains(&block) || self.is_removed(&block) {
            return None;
        }
        if self.generated.families.member(&block).is_some() {
            self.error(format!("`{block}` is made twice by the block families"));
            return None;
        }
        self.add_form_block(making, &block);
        self.generated.families.add(FamilyMember {
            block: block.clone(),
            form: making.form_id.clone(),
            source: on.clone(),
            material: making.root.clone(),
            dye: self.dye.clone(),
        });
        self.add_recipes(making, &block);
        self.add_tags(making, &block);
        let cuttable = making.from.cuttable && self.family.cutting && form.cutting > 0;
        Some(Made { block, cuttable })
    }

    pub(super) fn add_block(&mut self, id: Identifier, value: BlockDef) {
        let source = self.source.to_owned();
        (self.blocks.entry(id)).or_insert(Sourced { value, source });
    }

    pub(super) fn add_texture(&mut self, id: Identifier, value: TextureRecipe) {
        let source = self.source.to_owned();
        self.generated
            .textures
            .push((id, Sourced { value, source }));
    }

    fn add_form_block(&mut self, making: &Making<'_>, id: &Identifier) {
        let Some(source) = self.blocks.get(&making.on).map(|b| b.value.clone()) else {
            return;
        };
        let form = making.form;
        let textures = match &form.textures {
            Some(textures) => self.paint(textures, &source, id),
            None => source.textures.clone(),
        };
        let placement = match (&form.placement, &form.textures) {
            // A form drawn over a log stays one.
            (Placement::Fixed, None) => source.placement.clone(),
            (Placement::Door { .. }, Some(FormTextures::Halves { .. })) => Placement::Door {
                upper: named(id, UPPER),
            },
            (placement, _) => placement.clone(),
        };
        let changes = &form.changes;
        // A file of the pack may use the form's textures without drawing them again.
        let shared = form.shared_icon.clone();
        let icon = shared.or_else(|| self.icon(form, &source, id));
        self.add_block(
            id.clone(),
            BlockDef {
                textures,
                placement,
                icon,
                hardness: changes.hardness.unwrap_or(source.hardness),
                render: changes.render.unwrap_or(source.render),
                max_stack: changes.max_stack.unwrap_or(source.max_stack),
                overhang: source.overhang.filter(|_| !changes.rigid),
                climbable: changes.climbable || source.climbable,
                category: form.category.clone().or(source.category.clone()),
                loot: None,
                has_item: true,
                worked: Default::default(),
                ..source
            },
        );
    }

    fn icon(
        &mut self,
        form: &BlockFormDef,
        source: &BlockDef,
        id: &Identifier,
    ) -> Option<Identifier> {
        let icon = named(id, "{}_icon")?;
        let base = source.textures.face(Face::North)?.clone();
        self.add_texture(icon.clone(), painted(form.icon.as_ref()?, base));
        Some(icon)
    }

    /// The form's textures over that of the source's sides, named after the block.
    fn paint(
        &mut self,
        textures: &FormTextures,
        source: &BlockDef,
        id: &Identifier,
    ) -> BlockTextures {
        let Some(base) = source.textures.face(Face::North).cloned() else {
            return source.textures.clone();
        };
        match textures {
            FormTextures::All(paint) | FormTextures::Halves { lower: paint, .. } => {
                if let (FormTextures::Halves { upper, .. }, Some(id)) = (textures, named(id, UPPER))
                {
                    self.add_texture(id, painted(upper, base.clone()));
                }
                self.add_texture(id.clone(), painted(paint, base));
                BlockTextures::All(id.clone())
            }
            FormTextures::Use(id) => BlockTextures::All(id.clone()),
            FormTextures::Column { end, side } => {
                let top = named(id, "{}_top").unwrap_or_else(|| id.clone());
                self.add_texture(top.clone(), painted(end, base.clone()));
                self.add_texture(id.clone(), painted(side, base));
                BlockTextures::Column {
                    end: top,
                    side: id.clone(),
                }
            }
        }
    }

    fn add_recipes(&mut self, making: &Making<'_>, block: &Identifier) {
        let (form, from) = (making.form, &making.from.block);
        if let Some(recipe) = &form.recipe {
            self.add_recipe(making, block.clone(), recipe, (from, block));
        }
        if let (Some(recipe), Some(id)) = (
            &form.back,
            named(block, &format!("{}_from_{{}}", from.name())),
        ) {
            self.add_recipe(making, id, recipe, (block, from));
        }
        let source = self.source.to_owned();
        if let (true, Some(id)) = (form.cooking, named(from, "cracked_{}")) {
            let value = CookingDef {
                ingredient: IngredientDef::Item(from.clone()),
                result: result(block, 1),
                time: DEFAULT_COOK_TIME,
                experience: COOKING_XP,
                kind: Identifier::builtin("strata", "misc"),
            };
            let source = source.clone();
            (self.generated.cookings).insert(id, Sourced { value, source });
        }
        if form.cutting == 0 || !self.family.cutting {
            return;
        }
        // From what it is made of, and at once from the material.
        let mut inputs = vec![from];
        if making.from.cuttable && making.material != from {
            inputs.push(making.material);
        }
        for input in inputs {
            let Some(id) = named(block, &format!("{{}}_from_{}", input.name())) else {
                continue;
            };
            let value = CuttingDef {
                ingredient: IngredientDef::Item(input.clone()),
                result: result(block, form.cutting),
            };
            let source = source.clone();
            (self.generated.cuttings).insert(id, Sourced { value, source });
        }
    }

    fn add_recipe(
        &mut self,
        making: &Making<'_>,
        id: Identifier,
        recipe: &FormRecipe,
        (from, into): (&Identifier, &Identifier),
    ) {
        let source = (SOURCE, IngredientDef::Item(from.clone()));
        self.add_grid_recipe(making.form_id, id, recipe, source, into);
    }

    /// Dyeing into `block` with `dye`.
    pub(super) fn add_dyeing(
        &mut self,
        group: &Identifier,
        block: &Identifier,
        recipe: &FormRecipe,
        dye: &Identifier,
    ) {
        if let Some(id) = named(block, "dyed_{}") {
            let dye = (DYE, IngredientDef::Item(dye.clone()));
            self.add_grid_recipe(group, id, recipe, dye, block);
        }
    }

    fn add_grid_recipe(
        &mut self,
        group: &Identifier,
        id: Identifier,
        recipe: &FormRecipe,
        (symbol, ingredient): (char, IngredientDef),
        into: &Identifier,
    ) {
        let mut key = recipe.key.clone();
        key.insert(symbol, ingredient);
        let value = RecipeDef::Shaped {
            pattern: recipe.pattern.clone(),
            key,
            result: result(into, recipe.count),
            starting: false,
            group: None,
        };
        let source = self.source.to_owned();
        let recipe = GeneratedRecipe {
            recipe: Sourced { value, source },
            group: group.clone(),
        };
        self.generated.recipes.insert(id, recipe);
    }

    pub(super) fn add_tag(&mut self, tag: &Identifier, block: &Identifier) {
        let items = self.generated.tags.entry(tag.clone()).or_default();
        items.push(block.clone());
    }

    fn add_tags(&mut self, making: &Making<'_>, block: &Identifier) {
        let of_family = self.family.tags.get(making.form_id);
        for tag in making
            .form
            .tags
            .iter()
            .chain(of_family.into_iter().flatten())
        {
            self.add_tag(tag, block);
        }
        for tag in &making.form.inherited_tags {
            let heirs = self.generated.heirs.entry(tag.clone()).or_default();
            heirs.push((making.material.clone(), block.clone()));
        }
    }
}

fn result(item: &Identifier, count: u16) -> ResultDef {
    ResultDef {
        item: item.clone(),
        count,
        copy: false,
    }
}

fn painted(paint: &FormPaint, base: Identifier) -> TextureRecipe {
    match paint {
        FormPaint::Relief {
            smooth,
            colors,
            rows,
        } => TextureRecipe::Relief {
            base,
            smooth: *smooth,
            colors: colors.clone(),
            rows: rows.clone(),
        },
        FormPaint::Overlay { ramp, pattern } => TextureRecipe::Overlay {
            base,
            ramp: ramp.clone(),
            pattern: pattern.clone(),
        },
    }
}

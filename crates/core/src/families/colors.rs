//! A material in the colour of every dye: copies of its block, painted when drawn.

use super::FamilyMember;
use super::defs::ColorsDef;
use super::expand::Expansion;
use crate::content::BlockTextures;
use crate::id::Identifier;

impl Expansion<'_> {
    pub(super) fn colors(&mut self, material: &Identifier) {
        let (family, dyes) = (self.family, self.dyes);
        let Some(colors) = &family.colors else {
            return;
        };
        let end = material.name().strip_prefix(colors.own.name());
        let Some(end) = end.filter(|end| end.starts_with('_')) else {
            self.error(format!(
                "colors: the name of `{material}` does not start with `{}`",
                colors.own.name()
            ));
            return;
        };
        for dye in dyes.iter() {
            let copy = if dye.id == colors.own {
                Some(material.clone())
            } else {
                self.colored(material, colors, (&dye.id, end))
            };
            let Some(copy) = copy else {
                continue;
            };
            if let Some(recipe) = &colors.recipe {
                self.add_dyeing(self.id, &copy, recipe, &dye.item);
            }
            for tag in &colors.tags {
                self.add_tag(tag, &copy);
            }
        }
    }

    /// The block of one colour and its forms; a file of that name in a pack is used as it
    /// is.
    fn colored(
        &mut self,
        material: &Identifier,
        colors: &ColorsDef,
        (dye, end): (&Identifier, &str),
    ) -> Option<Identifier> {
        let rename = |id: &Identifier| {
            let end = id.name().strip_prefix(colors.own.name())?;
            Identifier::new(id.namespace(), &format!("{}{end}", dye.name())).ok()
        };
        let copy = Identifier::new(material.namespace(), &format!("{}{end}", dye.name())).ok()?;
        if self.is_removed(&copy) {
            return None;
        }
        let mut def = self.blocks.get(material)?.value.clone();
        let paint = colors.paint.clone().or(def.paint.take());
        let Some(mut paint) = paint else {
            self.error(format!("colors: `{material}` has no paint to follow"));
            return None;
        };
        paint.dye = dye.clone();
        def.paint = Some(paint);
        // What the material turns into has the same colours (concrete powder).
        def.hardens = def.hardens.map(|into| rename(&into).unwrap_or(into));
        if let Some(texture) = &colors.texture {
            def.textures = BlockTextures::All(texture.clone());
        }
        self.add_block(copy.clone(), def);
        self.dye = Some(dye.clone());
        self.generated.families.add(FamilyMember {
            block: copy.clone(),
            form: self.id.clone(),
            source: material.clone(),
            material: material.clone(),
            dye: Some(dye.clone()),
        });
        self.expand(&copy, material);
        Some(copy)
    }
}

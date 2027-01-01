//! Names of heads, one phrase per language: `mob-head` given `$name` (« Loup »), `$of`
//! (« de loup », the attribute `.of` of the species' name) and `$has_of` (`yes` or `no`).

use super::Heads;
use crate::content::{EntityType, EntityTypeId, Item, ItemId, Registry};
use crate::lang::{LANGUAGES, Translations};

pub const NAME_KEY: &str = "mob-head";

impl Heads {
    /// Adds the names no pack wrote.
    pub(crate) fn name_blocks(
        &self,
        entities: &Registry<EntityTypeId, EntityType>,
        items: &Registry<ItemId, Item>,
        translations: &mut Translations,
    ) {
        for language in LANGUAGES {
            let names = self.iter().filter_map(|head| {
                let key = items.identifier(head.item)?.translation_key("block");
                let species = entities.identifier(head.species)?.translation_key("entity");
                let of = translations.attribute(language, &species, "of", &[]);
                let args = [
                    ("name", translations.text(language, &species)),
                    ("has_of", if of.is_some() { "yes" } else { "no" }.to_owned()),
                    ("of", of.unwrap_or_default()),
                ];
                (!translations.has(language, &key))
                    .then(|| (key, translations.text_with(language, NAME_KEY, &args)))
            });
            let names: Vec<_> = names.collect();
            translations.add_plain(language, &names);
        }
    }
}

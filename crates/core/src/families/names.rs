//! Names of generated blocks, put together by Fluent: `block-form-<ns>-<form>` says how a
//! form is called from its source, given `$name`, `$of` (« en chêne », the attribute
//! `.of` of the source's name) and `$gender` (its attribute `.gender`, for agreements).

use super::Families;
use crate::id::Identifier;
use crate::lang::{LANGUAGES, Translations};
use std::collections::BTreeMap;

/// What the name of a block gives to those made from it.
#[derive(Clone)]
struct NameParts {
    name: String,
    of: String,
    gender: String,
}

const OF: &str = "of";
const GENDER: &str = "gender";

impl Families {
    /// Adds the names no pack wrote.
    pub(crate) fn name_blocks(&self, translations: &mut Translations) {
        for language in LANGUAGES {
            let mut parts: BTreeMap<&Identifier, NameParts> = BTreeMap::new();
            let mut composed = Vec::new();
            for member in &self.members {
                let key = member.block.translation_key("block");
                let written = translations.has(language, &key);
                let source = (parts.get(&member.source).cloned())
                    .unwrap_or_else(|| read(translations, language, &member.source));
                let own = if written {
                    read(translations, language, &member.block)
                } else {
                    compose(translations, language, &member.form, &source)
                };
                if !written {
                    composed.push((key, own.name.clone()));
                }
                parts.insert(&member.source, source);
                parts.insert(&member.block, own);
            }
            translations.add_plain(language, &composed);
        }
    }

    /// Keys every language must define to name the blocks of the families.
    pub(crate) fn translation_keys(&self) -> impl Iterator<Item = String> + '_ {
        (self.members.iter()).map(|member| member.form.translation_key("block-form"))
    }
}

/// The parts written with a block's name.
fn read(translations: &Translations, language: &str, block: &Identifier) -> NameParts {
    let key = block.translation_key("block");
    let name = translations.text(language, &key);
    let attribute = |name| translations.attribute(language, &key, name, &[]);
    NameParts {
        of: attribute(OF).unwrap_or_else(|| name.clone()),
        gender: attribute(GENDER).unwrap_or_default(),
        name,
    }
}

fn compose(
    translations: &Translations,
    language: &str,
    form: &Identifier,
    source: &NameParts,
) -> NameParts {
    let key = form.translation_key("block-form");
    let args = [
        ("name", source.name.clone()),
        ("of", source.of.clone()),
        ("gender", source.gender.clone()),
    ];
    let name = translations.text_with(language, &key, &args);
    let attribute = |name| translations.attribute(language, &key, name, &args);
    NameParts {
        of: attribute(OF).unwrap_or_else(|| name.clone()),
        gender: attribute(GENDER).unwrap_or_else(|| source.gender.clone()),
        name,
    }
}

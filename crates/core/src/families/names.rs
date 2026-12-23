//! Names of generated blocks, put together by Fluent: `block-form-<ns>-<form>` says how a
//! form is called from its source, given `$name`, `$of` (« en chêne », the attribute
//! `.of` of the source's name) and `$gender` (its attribute `.gender`, for agreements).
//! What comes in a colour also gets `$color` (and `$dyed`, `yes` or `no`): the name of its dye (`dye-<ns>-<dye>`), or the
//! attribute of that name for the gender the form gives itself (« Laine blanche »).

use super::{Families, FamilyMember};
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
                    compose(translations, language, member, &source)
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

/// How a dye is called, agreeing with `gender` where its name says how.
fn color_name(
    translations: &Translations,
    language: &str,
    dye: &Identifier,
    gender: Option<&str>,
) -> String {
    let key = dye.translation_key("dye");
    (gender.and_then(|gender| translations.attribute(language, &key, gender, &[])))
        .unwrap_or_else(|| translations.text(language, &key))
}

fn compose(
    translations: &Translations,
    language: &str,
    member: &FamilyMember,
    source: &NameParts,
) -> NameParts {
    let key = member.form.translation_key("block-form");
    let color = (member.dye.as_ref()).map(|dye| {
        let gender = translations.attribute(language, &key, GENDER, &[]);
        color_name(translations, language, dye, gender.as_deref())
    });
    let args = [
        (
            "dyed",
            if color.is_some() { "yes" } else { "no" }.to_owned(),
        ),
        ("color", color.unwrap_or_default()),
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

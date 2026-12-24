//! The colour of a dyed piece of equipment: one dye or two mixed, kept in the data of its
//! stack by name, so it follows the piece wherever the stack goes.

use crate::content::{Content, Dyes, SeenItem};
use crate::id::Identifier;
use crate::inventory::{DataValue, ItemData, ItemStack};
use crate::texture::Rgba;
use std::sync::LazyLock;

pub const MAX_MIXED: usize = 2;

/// Under which the dyes are kept.
static KEY: LazyLock<Option<Identifier>> = LazyLock::new(|| Identifier::new("strata", "dye").ok());

/// Always in the same order, without repeats: a mix is the same whichever came first.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DyeMix(Vec<Identifier>);

impl DyeMix {
    pub fn new(dyes: impl IntoIterator<Item = Identifier>) -> Self {
        Self(in_order(dyes.into_iter().collect()))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn dyes(&self) -> &[Identifier] {
        &self.0
    }

    /// The dyes kept in some data; what is no dye is left out.
    pub fn read_from(data: &ItemData) -> Self {
        Self(kept_in(data).into_iter().cloned().collect())
    }

    pub fn write_to(&self, data: &mut ItemData) {
        let Some(key) = KEY.as_ref() else {
            return;
        };
        if self.is_empty() {
            data.0.remove(key);
            return;
        }
        let dyes = self.0.iter().cloned().map(DataValue::Id).collect();
        data.set(key.clone(), DataValue::List(dyes));
    }

    /// Whether `data` holds no dye, or some written as this does and that `known` knows: a
    /// client may send anything.
    pub fn is_sound(data: &ItemData, known: impl Fn(&Identifier) -> bool) -> bool {
        let Some(kept) = KEY.as_ref().and_then(|key| data.get(key)) else {
            return true;
        };
        let mix = Self::read_from(data);
        let mut written = ItemData::default();
        mix.write_to(&mut written);
        let same = KEY.as_ref().and_then(|key| written.get(key)) == Some(kept);
        same && mix.0.iter().all(known)
    }
}

fn in_order<T: Ord>(mut dyes: Vec<T>) -> Vec<T> {
    dyes.sort();
    dyes.dedup();
    dyes.truncate(MAX_MIXED);
    dyes
}

/// The dyes of `DyeMix::read_from`, not copied: colours are read at every frame.
fn kept_in(data: &ItemData) -> Vec<&Identifier> {
    let Some(DataValue::List(list)) = KEY.as_ref().and_then(|key| data.get(key)) else {
        return Vec::new();
    };
    let dyes = list.iter().filter_map(|value| match value {
        DataValue::Id(dye) => Some(dye),
        _ => None,
    });
    in_order(dyes.collect())
}

/// Between the dyes, as light as they are; none if the packs know none of them.
fn mixed_color(mix: &[&Identifier], dyes: &Dyes) -> Option<Rgba> {
    let found: Vec<_> = (mix.iter())
        .filter_map(|id| Some(dyes.get(id)?.color.0))
        .collect();
    let square = |c: u8| f32::from(c) * f32::from(c);
    let mean = |i: usize| {
        let sum: f32 = found.iter().map(|color| square(color[i])).sum();
        (sum / found.len() as f32).sqrt().round() as u8
    };
    (!found.is_empty()).then(|| Rgba::rgb(mean(0), mean(1), mean(2)))
}

impl Content {
    /// The colour a piece of equipment was dyed.
    pub fn dyed_color(&self, stack: &ItemStack) -> Option<Rgba> {
        if stack.data.is_empty() || !self.banners.is_gear(stack.item) {
            return None;
        }
        mixed_color(&kept_in(&stack.data), &self.dyes)
    }

    /// A stack as it is seen when worn.
    pub fn seen_item(&self, stack: &ItemStack) -> SeenItem {
        let color = self.dyed_color(stack);
        SeenItem {
            item: stack.item,
            tint: color.map(|Rgba([r, g, b, _])| [r, g, b]),
        }
    }

    /// « Dyed red and blue ».
    pub fn dye_stack_line(&self, stack: &ItemStack, language: &str) -> Option<String> {
        self.dyed_color(stack)?;
        let tr = &self.translations;
        let mix = DyeMix::read_from(&stack.data);
        let known = (mix.0.iter()).filter(|id| self.dyes.get(id).is_some());
        let mut names = known.map(|id| tr.text(language, &id.translation_key("dye")));
        let first = ("first", names.next()?);
        Some(match names.next() {
            Some(second) => tr.text_with(language, "dyed-two-line", &[first, ("second", second)]),
            None => tr.text_with(language, "dyed-line", &[first]),
        })
    }
}

#[cfg(test)]
#[path = "dye_mix_tests.rs"]
#[allow(clippy::unwrap_used)]
mod tests;

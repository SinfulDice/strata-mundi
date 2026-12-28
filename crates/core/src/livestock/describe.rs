//! What the tooltip of an item says it does to creatures.

use super::Livestock;
use crate::content::{Content, Item, ItemId};

impl Content {
    /// « Shears: Sheep », and so on for what is dyed, milked or led with it.
    pub(crate) fn tending_lines(&self, item: ItemId, entry: &Item, language: &str) -> Vec<String> {
        let shears = |raised: &Livestock| {
            let tool = entry.tool.as_ref();
            (raised.coat.as_ref()).is_some_and(|coat| tool.is_some_and(|tool| tool.is(&coat.tool)))
        };
        let dyes = |raised: &Livestock| {
            (raised.coat.as_ref()).is_some_and(|coat| coat.dyed_by(item).is_some())
        };
        let milks = |raised: &Livestock| raised.milk.is_some_and(|milk| milk.takes == item);
        let tames = |raised: &Livestock| {
            (raised.taming.as_ref()).is_some_and(|taming| taming.eats.contains(&item))
        };
        let leads = |raised: &Livestock| raised.leashable && self.leashes.contains_key(&item);
        [
            ("tending-shears-line", self.those(shears, language)),
            ("tending-dyes-line", self.those(dyes, language)),
            ("tending-milks-line", self.those(milks, language)),
            ("tending-leads-line", self.those(leads, language)),
            ("tending-tames-line", self.those(tames, language)),
            ("tending-harness-line", self.harnessed_by(item, language)),
        ]
        .into_iter()
        .filter(|(_, species)| !species.is_empty())
        .map(|(key, species)| {
            let args = [("species", species.join(", "))];
            self.translations.text_with(language, key, &args)
        })
        .collect()
    }

    /// The mounts that wear this item.
    fn harnessed_by(&self, item: ItemId, language: &str) -> Vec<String> {
        let place = self.harnesses.get(&item).map(|harness| &harness.place);
        (self.entities.iter())
            .filter(|(_, _, kind)| {
                let mount = kind.mount.as_ref().zip(place);
                mount.is_some_and(|(mount, place)| mount.places.contains(place))
            })
            .map(|(_, id, _)| (self.translations).text(language, &id.translation_key("entity")))
            .collect()
    }

    fn those(&self, wanted: impl Fn(&Livestock) -> bool, language: &str) -> Vec<String> {
        (self.livestock.iter())
            .filter(|(_, raised)| wanted(raised))
            .filter_map(|(kind, _)| self.entities.identifier(*kind))
            .map(|id| (self.translations).text(language, &id.translation_key("entity")))
            .collect()
    }
}

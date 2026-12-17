//! The protection line of the inventory: the total only when every piece worn is
//! understood (otherwise the difference would tell an unknown piece's numbers); else the
//! known pieces' own protection and « ? ».

use super::SlotsModel;
use strata_core::inventory::worn_slots;

impl SlotsModel<'_> {
    pub(super) fn protection_text(&self) -> String {
        let content = self.content;
        let hidden = |slot: usize| {
            let stack = self.inventory.stack(slot)?;
            let item = content.items.get(stack.item)?;
            let hides = item.has_hidden_stats() && !self.knowledge.stats_known(stack.item);
            Some(hides)
        };
        let unknown = worn_slots().any(|slot| hidden(slot) == Some(true));
        let points = if unknown {
            let known: u16 = worn_slots()
                .filter(|&slot| hidden(slot) == Some(false))
                .filter(|&slot| self.inventory.stack(slot).is_some_and(|s| !s.is_broken()))
                .filter_map(|slot| {
                    let stats = self.inventory.slot_stats(slot, content)?;
                    stats.armor.as_ref().map(|armor| armor.protection)
                })
                .sum();
            self.tr_with_points(known)
        } else {
            self.inventory
                .equipment(content)
                .stats
                .protection
                .to_string()
        };
        (content.translations).text_with(
            self.language,
            "ui-inventory-protection",
            &[("points", points)],
        )
    }

    fn tr_with_points(&self, known: u16) -> String {
        let args = [("known", known.to_string())];
        (self.content.translations).text_with(
            self.language,
            "ui-inventory-protection-partial",
            &args,
        )
    }
}

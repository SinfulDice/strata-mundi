//! What the tooltip of an item, and of a stack, says.

use super::SlotsModel;
use strata_core::content::ItemId;
use strata_core::inventory::ItemStack;
use strata_core::upgrade::max_durability;

impl SlotsModel<'_> {
    /// The item's tooltip, its statistics if they are known.
    pub(in crate::screens) fn item_tip(&self, item: ItemId) -> String {
        let known = self.knowledge.stats_known(item);
        self.content.item_tooltip(item, self.language, known)
    }

    /// The item's tooltip, with the uses left of this one (or that it is broken).
    pub(super) fn stack_tooltip(&self, stack: &ItemStack) -> String {
        let known = self.knowledge.stats_known(stack.item);
        let mut text = self.item_tip(stack.item);
        let full = max_durability(stack, &self.content.items, &self.content.upgrades);
        if let (Some(left), Some(full)) = (stack.durability, full) {
            // An unknown item keeps its wear bar but not its numbers (D119).
            if known {
                let args = [("left", left.to_string()), ("full", full.to_string())];
                let tr = &self.content.translations;
                text.push('\n');
                text.push_str(&tr.text_with(self.language, "gear-uses-line", &args));
            }
            if stack.is_broken() {
                text.push('\n');
                text.push_str(&self.tr("gear-broken-line"));
            }
        }
        if let Some(line) = self.content.bag_stack_line(stack, self.language) {
            text.push('\n');
            text.push_str(&line);
        }
        let banner = self.content.banner_stack_lines(stack, self.language);
        let dye = self.content.dye_stack_line(stack, self.language);
        for line in (self
            .content
            .book_stack_lines(stack, self.language)
            .into_iter())
        .chain(banner)
        .chain(dye)
        {
            text.push('\n');
            text.push_str(&line);
        }
        let equipment = self.inventory.equipment(self.content);
        let sets = (self.content).set_lines(stack.item, &equipment.stats, self.language, known);
        for line in self
            .content
            .stack_upgrade_lines(stack, self.language, known)
            .into_iter()
            .chain(sets)
        {
            text.push('\n');
            text.push_str(&line);
        }
        text
    }
}

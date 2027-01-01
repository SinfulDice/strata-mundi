//! What a bow shoots, found on the player: in their ammunition pouches first, then in
//! their inventory. A backpack is no quiver.

use super::{BagContents, Bags, bag_slots};
use crate::content::ItemId;
use crate::inventory::{Container, HOTBAR, ItemStack, MAIN, OFFHAND, clear_empty};

/// A slot of the player, and a place in the pouch lying there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AmmoPlace {
    slot: usize,
    inner: Option<usize>,
}

/// The next piece of ammunition among `wanted`.
pub fn find_ammo(
    slots: &Container,
    wanted: &[ItemId],
    bags: &Bags,
) -> Option<(AmmoPlace, ItemStack)> {
    let is_wanted = |stack: &ItemStack| wanted.contains(&stack.item) && stack.count > 0;
    let in_pouch = |slot: usize| {
        let pouch = slots.get(slot)?;
        let rules = (bags.get(pouch.item))
            .filter(|rules| (rules.accepts.iter().flatten()).any(|item| wanted.contains(item)))?;
        let (contents, cut) = BagContents::read(&pouch.data, &rules.layout);
        // `take_ammo` leaves such a pouch as it is.
        if !cut.is_empty() {
            return None;
        }
        let places = contents.storage.slots.into_iter().enumerate();
        places
            .filter_map(|(inner, stack)| Some((inner, stack.filter(is_wanted)?)))
            .map(|(inner, stack)| (Some(inner), slot, stack))
            .next()
    };
    let loose = || {
        std::iter::once(OFFHAND)
            .chain(HOTBAR)
            .chain(MAIN)
            .find_map(|slot| {
                Some((
                    None,
                    slot,
                    slots.get(slot).filter(|s| is_wanted(s))?.clone(),
                ))
            })
    };
    let (inner, slot, stack) = bag_slots().find_map(in_pouch).or_else(loose)?;
    Some((AmmoPlace { slot, inner }, ItemStack { count: 1, ..stack }))
}

/// Takes one out of `place`, as `find_ammo` just gave it.
pub fn take_ammo(slots: &mut Container, place: AmmoPlace, bags: &Bags) -> Option<ItemStack> {
    let held = slots.slots.get_mut(place.slot)?;
    let Some(inner) = place.inner else {
        return take_one(held);
    };
    let pouch = held.as_mut()?;
    let (mut contents, cut) = BagContents::read(&pouch.data, &bags.get(pouch.item)?.layout);
    // Slots a pack took away: nothing is written over what they hold.
    if !cut.is_empty() {
        return None;
    }
    let taken = take_one(contents.storage.slots.get_mut(inner)?)?;
    contents.write(&mut pouch.data);
    Some(taken)
}

fn take_one(place: &mut Option<ItemStack>) -> Option<ItemStack> {
    let stack = place.as_mut().filter(|stack| stack.count > 0)?;
    let taken = ItemStack {
        count: 1,
        ..stack.clone()
    };
    stack.count -= 1;
    clear_empty(place);
    Some(taken)
}

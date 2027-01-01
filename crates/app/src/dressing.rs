//! The player of a capture, dressed as the command line says.

use crate::cli::{Args, Borne, Piece, SlotsMenu};
use strata_client::avatar::PlayerShot;
use strata_client::screenshot::ShownMenu;
use strata_client::settings::InterfaceSettings;
use strata_core::content::{Content, ItemId};
use strata_core::dye_mix::DyeMix;
use strata_core::id::Identifier;
use strata_core::inventory::{ARMOR, ItemStack, LOOKS, OFFHAND, PLAYER_SLOTS, PlayerInventory};
use strata_protocol::EffectView;

/// The player `--view` shows.
pub fn player_shot(content: &Content, args: &Args) -> Option<PlayerShot> {
    let item = |id: &Option<Identifier>| find(content, id.as_ref()?);
    let inventory = inventory(content, args);
    Some(PlayerShot {
        mode: args.view?,
        pose: args.pose,
        held: [item(&args.hold), item(&args.hold_off)],
        worn: (inventory.seen()).map(|stack| stack.map(|stack| content.seen_item(stack))),
        distance: (args.away)
            .unwrap_or_else(|| f64::from(InterfaceSettings::default().camera_distance)),
    })
}

/// The screen drawn over the capture, and what the player has.
pub fn shown(content: &Content, args: &Args) -> (Option<ShownMenu>, PlayerInventory) {
    let slots = args.slots_menu.map(|menu| match menu {
        SlotsMenu::Inventory => ShownMenu::Inventory { looks: false },
        SlotsMenu::Looks => ShownMenu::Inventory { looks: true },
        SlotsMenu::Companions => ShownMenu::Companions { wheel: false },
        SlotsMenu::Orders => ShownMenu::Companions { wheel: true },
        SlotsMenu::Mount => {
            let laid = args.lay.iter().filter_map(|piece| stack(content, piece));
            ShownMenu::Mount(laid.collect())
        }
        SlotsMenu::Heads => {
            let found = args.lay.iter();
            ShownMenu::Heads(
                found
                    .filter_map(|piece| find(content, &piece.item))
                    .collect(),
            )
        }
        SlotsMenu::Loom => {
            let laid = args.lay.iter().filter_map(|piece| stack(content, piece));
            ShownMenu::Loom(laid.collect())
        }
    });
    let menu = slots.or(args.skin_menu.map(ShownMenu::Skins));
    (menu, inventory(content, args))
}

/// What is on the player.
pub fn borne(content: &Content, args: &Args) -> Vec<EffectView> {
    let effects = &content.survival.effects;
    let of = |borne: &Borne| {
        let def = effects.get(&borne.effect);
        if def.is_none() {
            tracing::warn!(effect = %borne.effect, "unknown effect");
        }
        Some(EffectView {
            effect: borne.effect.clone(),
            harmful: def?.harmful,
            seconds_left: borne.seconds,
        })
    };
    args.bear.iter().filter_map(of).collect()
}

fn inventory(content: &Content, args: &Args) -> PlayerInventory {
    let mut inventory = PlayerInventory::default();
    let mut put = |piece: &Piece, slots: std::ops::Range<usize>| {
        let Some(stack) = stack(content, piece) else {
            return;
        };
        let mut fits = slots.filter(|&slot| {
            slot != OFFHAND
                && PlayerInventory::accepts(slot, &stack, &content.items)
                && inventory.slots.get(slot).is_none()
        });
        match fits.next() {
            Some(slot) => inventory.slots.slots[slot] = Some(stack),
            None => tracing::warn!(item = %piece.item, "nowhere to wear it"),
        }
    };
    args.wear
        .iter()
        .for_each(|piece| put(piece, ARMOR.start..LOOKS.start));
    (args.appear.iter()).for_each(|piece| put(piece, LOOKS.start..PLAYER_SLOTS));
    inventory
}

fn stack(content: &Content, piece: &Piece) -> Option<ItemStack> {
    let mut stack = ItemStack::new(find(content, &piece.item)?, 1, &content.items);
    DyeMix::new(piece.dyes.iter().cloned()).write_to(&mut stack.data);
    Some(stack)
}

fn find(content: &Content, id: &Identifier) -> Option<ItemId> {
    let item = content.items.key(id);
    if item.is_none() {
        tracing::warn!(%id, "unknown item");
    }
    item
}

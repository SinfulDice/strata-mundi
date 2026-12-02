#![allow(clippy::unwrap_used)]

use super::storage_tests::{click, item, put, request, survival};
use super::tests::World;
use strata_core::book::Book;
use strata_core::inventory::{Area, Click, ItemStack, SlotRef};
use strata_protocol::InventoryRequest;

fn write(w: &mut World, pages: &[&str], sign: Option<&str>) {
    let sign = sign.map(str::to_owned);
    request(
        w,
        InventoryRequest::WriteBook {
            slot: 0,
            pages: pages.iter().map(|p| (*p).to_owned()).collect(),
            sign,
        },
    );
}

fn held(w: &World) -> ItemStack {
    w.game.inventory().slots.slots[0].clone().unwrap()
}

#[test]
fn a_book_is_written_then_signed_and_no_longer_changed() {
    let mut w = survival();
    w.game.set_player_name("  Moi\n");
    put(&mut w, 0, "strata:writable_book", 1);
    write(&mut w, &["Il était une fois", "la fin"], None);
    assert_eq!(held(&w).item, item(&w, "strata:writable_book"));
    assert_eq!(
        Book::read(&held(&w).data).pages,
        ["Il était une fois", "la fin"]
    );
    write(
        &mut w,
        &["Il était une fois", "la vraie fin"],
        Some("Conte"),
    );
    let signed = held(&w);
    assert_eq!(signed.item, item(&w, "strata:written_book"));
    let book = Book::read(&signed.data);
    assert_eq!(book.title.as_deref(), Some("Conte"));
    assert_eq!(book.author.as_deref(), Some("Moi"));
    write(&mut w, &["changed"], None);
    write(&mut w, &["changed"], Some("Other"));
    assert_eq!(held(&w), signed, "a signed book is read only");
}

#[test]
fn a_blank_title_does_not_sign_and_long_text_is_bounded() {
    let mut w = survival();
    put(&mut w, 0, "strata:writable_book", 1);
    write(&mut w, &["x"], Some("   "));
    assert_eq!(held(&w).item, item(&w, "strata:writable_book"));
    let long = "y".repeat(10_000);
    let pages: Vec<&str> = std::iter::repeat_n(long.as_str(), 200).collect();
    write(&mut w, &pages, None);
    let book = Book::read(&held(&w).data);
    assert_eq!(book.pages.len(), strata_core::book::MAX_PAGES);
    assert!(
        book.pages
            .iter()
            .all(|p| p.chars().count() == strata_core::book::MAX_PAGE_CHARS)
    );
}

/// Lays `stacks` in the inventory's 2×2 grid, then takes the result.
fn craft(w: &mut World, stacks: [ItemStack; 2]) -> Option<ItemStack> {
    for (cell, stack) in stacks.into_iter().enumerate() {
        w.game
            .with_inventory(|inventory, _| inventory.slots.slots[9] = Some(stack));
        click(w, SlotRef::player(9), Click::Primary);
        click(w, SlotRef::craft(cell), Click::Primary);
    }
    let result = SlotRef {
        area: Area::CraftResult,
        index: 0,
    };
    click(w, result, Click::Primary);
    w.game.inventory().cursor
}

#[test]
fn copying_a_signed_book_keeps_the_original_and_stops_at_a_copy_of_a_copy() {
    let mut w = survival();
    let mut original = ItemStack::new(item(&w, "strata:written_book"), 1, &w.game.rules);
    let text = Book {
        pages: vec!["Recette".into()],
        title: Some("Notes".into()),
        author: Some("Moi".into()),
        generation: 0,
    };
    text.write(&mut original.data);
    let blank = ItemStack::new(item(&w, "strata:writable_book"), 1, &w.game.rules);
    let copy = craft(&mut w, [original.clone(), blank.clone()]).unwrap();
    let copied = Book::read(&copy.data);
    assert_eq!(
        (copied.pages, copied.title, copied.generation),
        (text.pages.clone(), text.title.clone(), 1)
    );
    let grid = w.game.ecs.crafts.get(w.game.player).cloned().unwrap().grid;
    let kept = grid
        .slots
        .slots
        .iter()
        .flatten()
        .find(|s| s.item == original.item);
    assert_eq!(kept, Some(&original), "the original stays in the grid");

    let mut w = survival();
    let mut twice = original.clone();
    Book {
        generation: 2,
        ..text
    }
    .write(&mut twice.data);
    assert_eq!(
        craft(&mut w, [twice, blank]),
        None,
        "a copy of a copy is not copied"
    );
}

#[test]
fn a_book_is_signed_by_the_server_with_a_name_never_blank() {
    let mut w = survival();
    w.game.set_player_name("   ");
    assert_eq!(w.game.player_name(), "Player");
    put(&mut w, 0, "strata:writable_book", 1);
    write(&mut w, &["x"], Some("T"));
    assert_eq!(Book::read(&held(&w).data).author.as_deref(), Some("Player"));
}

#[test]
fn several_books_in_one_slot_are_not_written() {
    let mut w = survival();
    put(&mut w, 0, "strata:writable_book", 1);
    w.game.with_inventory(|inventory, _| {
        if let Some(stack) = inventory.slots.slots[0].as_mut() {
            stack.count = 2;
        }
    });
    write(&mut w, &["x"], Some("T"));
    assert_eq!(held(&w).item, item(&w, "strata:writable_book"));
    assert!(held(&w).data.is_empty());
}

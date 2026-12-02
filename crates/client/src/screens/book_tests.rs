use super::*;

fn writable() -> BookState {
    BookState {
        slot: 2,
        book: Book {
            pages: vec![String::new()],
            ..Book::default()
        },
        ..BookState::default()
    }
}

#[test]
fn typing_fills_the_page_within_its_bounds_and_erases() {
    let mut state = writable();
    state.type_page("Bonjour");
    state.type_page("\u{8}\u{8}");
    assert_eq!(state.page_text(), "Bonjo");
    state.type_page(&"x".repeat(1000));
    assert_eq!(state.page_text().chars().count(), MAX_PAGE_CHARS);
}

#[test]
fn turning_past_the_end_adds_a_page_only_to_a_writable_book() {
    let mut state = writable();
    state.turn(true);
    assert_eq!((state.page, state.book.pages.len()), (1, 2));
    state.turn(false);
    state.turn(false);
    assert_eq!(state.page, 0);
    let mut read_only = BookState {
        read_only: true,
        ..writable()
    };
    read_only.turn(true);
    assert_eq!((read_only.page, read_only.book.pages.len()), (0, 1));
    read_only.type_page("no");
    assert_eq!(read_only.page_text(), "", "a written book is not changed");
}

#[test]
fn the_pages_go_to_the_server_only_when_changed_or_signed() {
    let mut state = writable();
    assert_eq!(state.request(None, "me".into()), None);
    state.type_page("Hi");
    let sent = state.request(None, "me".into());
    assert!(matches!(
        sent,
        Some(InventoryRequest::WriteBook { slot: 2, ref pages, sign: None }) if pages == &["Hi"]
    ));
    let signed = state.request(Some("Diary".into()), "me".into());
    let Some(InventoryRequest::WriteBook {
        sign: Some(sign), ..
    }) = signed
    else {
        panic!("signed: {signed:?}");
    };
    assert_eq!((sign.title.as_str(), sign.author.as_str()), ("Diary", "me"));
}

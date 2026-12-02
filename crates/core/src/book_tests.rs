use super::*;

#[test]
fn a_book_is_kept_in_the_stack_data_and_read_back() {
    let book = Book {
        pages: vec!["Il était une fois…".into(), "Fin.".into()],
        title: Some("Carnet".into()),
        author: Some("Moi".into()),
        generation: 1,
    };
    let mut data = ItemData::default();
    book.write(&mut data);
    assert_eq!(Book::read(&data), book);
}

#[test]
fn a_book_is_bounded_in_pages_characters_lines_and_title() {
    let book = Book {
        pages: vec!["x".repeat(1000); 80],
        title: Some(format!("  {}  ", "t".repeat(100))),
        author: Some("a\u{7}b".into()),
        generation: 9,
    }
    .bounded();
    assert_eq!(book.pages.len(), MAX_PAGES);
    assert!(
        book.pages
            .iter()
            .all(|p| p.chars().count() == MAX_PAGE_CHARS)
    );
    assert_eq!(book.title.as_deref().map(str::len), Some(MAX_TITLE_CHARS));
    assert_eq!(book.author.as_deref(), Some("ab"), "no control character");
    assert_eq!(book.generation, MAX_COPY_GENERATION);
    assert!(!book.copyable());
    let lines = Book {
        pages: vec!["a\n".repeat(40), String::new(), String::new()],
        ..Book::default()
    }
    .bounded();
    assert_eq!(lines.pages.len(), 1, "empty pages at the end dropped");
    assert_eq!(lines.pages[0].split('\n').count(), MAX_PAGE_LINES);
}

#[test]
fn a_compass_remembers_its_target() {
    let mut data = ItemData::default();
    assert_eq!(compass_target(&data), None);
    let bed: Identifier = "strata:bed".parse().unwrap_or_else(|_| unreachable!());
    set_compass_target(&mut data, bed.clone());
    assert_eq!(compass_target(&data), Some(bed));
}

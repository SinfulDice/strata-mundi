//! Books written by players and the compass's target, kept in the data of their stack.
//! Text is bounded (pages, characters, title) so a book never grows a save or a message
//! without limit; a signed book is read only and copied by a recipe.

use crate::id::Identifier;
use crate::inventory::{DataValue, ItemData};

pub const MAX_PAGES: usize = 50;
pub const MAX_PAGE_CHARS: usize = 256;
pub const MAX_TITLE_CHARS: usize = 32;
pub const MAX_AUTHOR_CHARS: usize = 32;
/// Lines of one page (the page is also cut at `MAX_PAGE_CHARS`).
pub const MAX_PAGE_LINES: usize = 14;

const PAGES: (&str, &str) = ("strata", "pages");
const TITLE: (&str, &str) = ("strata", "title");
const AUTHOR: (&str, &str) = ("strata", "author");
/// 0 for the original, 1 for a copy, 2 for a copy of a copy (no longer copied).
const GENERATION: (&str, &str) = ("strata", "generation");
const TARGET: (&str, &str) = ("strata", "compass_target");

/// Copies of copies are not copied again (as in Minecraft).
pub const MAX_COPY_GENERATION: i64 = 2;

fn key((space, name): (&str, &str)) -> Option<Identifier> {
    Identifier::new(space, name).ok()
}

/// A book as its stack's data holds it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Book {
    pub pages: Vec<String>,
    pub title: Option<String>,
    pub author: Option<String>,
    pub generation: i64,
}

impl Book {
    pub fn read(data: &ItemData) -> Self {
        let text = |name| match key(name).and_then(|k| data.get(&k).cloned()) {
            Some(DataValue::Text(text)) => Some(text),
            _ => None,
        };
        let pages = match key(PAGES).and_then(|k| data.get(&k).cloned()) {
            Some(DataValue::List(pages)) => pages
                .into_iter()
                .filter_map(|page| match page {
                    DataValue::Text(text) => Some(text),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        };
        let generation = match key(GENERATION).and_then(|k| data.get(&k).cloned()) {
            Some(DataValue::Int(generation)) => generation,
            _ => 0,
        };
        Self {
            pages,
            title: text(TITLE),
            author: text(AUTHOR),
            generation,
        }
        .bounded()
    }

    /// Writes the book into `data` (bounded first).
    pub fn write(&self, data: &mut ItemData) {
        let book = self.clone().bounded();
        let pages = book.pages.into_iter().map(DataValue::Text).collect();
        let mut set = |name, value| {
            if let Some(k) = key(name) {
                data.set(k, value);
            }
        };
        set(PAGES, DataValue::List(pages));
        if let Some(title) = book.title {
            set(TITLE, DataValue::Text(title));
        }
        if let Some(author) = book.author {
            set(AUTHOR, DataValue::Text(author));
        }
        if book.generation > 0 {
            set(GENERATION, DataValue::Int(book.generation));
        }
    }

    /// Within the limits: at most `MAX_PAGES` pages of `MAX_PAGE_CHARS` characters and
    /// `MAX_PAGE_LINES` lines, no control character but line breaks, short title and
    /// author; empty pages at the end dropped.
    pub fn bounded(mut self) -> Self {
        self.pages.truncate(MAX_PAGES);
        for page in &mut self.pages {
            *page = bound_page(page);
        }
        while self.pages.last().is_some_and(String::is_empty) {
            self.pages.pop();
        }
        self.title = self.title.map(|t| bound_line(&t, MAX_TITLE_CHARS));
        self.author = self.author.map(|a| bound_line(&a, MAX_AUTHOR_CHARS));
        self.generation = self.generation.clamp(0, MAX_COPY_GENERATION);
        self
    }

    /// May be copied by the copying recipe.
    pub fn copyable(&self) -> bool {
        self.generation < MAX_COPY_GENERATION
    }
}

fn bound_page(page: &str) -> String {
    let kept: String = page
        .chars()
        .filter(|&c| c == '\n' || !c.is_control())
        .take(MAX_PAGE_CHARS)
        .collect();
    let lines: Vec<&str> = kept.split('\n').take(MAX_PAGE_LINES).collect();
    lines.join("\n")
}

fn bound_line(text: &str, max: usize) -> String {
    let line: String = text.chars().filter(|c| !c.is_control()).collect();
    line.trim().chars().take(max).collect()
}

/// The landmark kind a compass points to (`None`: the default, the spawn point).
pub fn compass_target(data: &ItemData) -> Option<Identifier> {
    match key(TARGET).and_then(|k| data.get(&k).cloned()) {
        Some(DataValue::Id(target)) => Some(target),
        _ => None,
    }
}

pub fn set_compass_target(data: &mut ItemData, target: Identifier) {
    if let Some(k) = key(TARGET) {
        data.set(k, DataValue::Id(target));
    }
}

impl crate::content::Content {
    /// Tooltip lines of a book stack: title, author and copy for a written one, the
    /// pages written for the others.
    pub fn book_stack_lines(
        &self,
        stack: &crate::inventory::ItemStack,
        language: &str,
    ) -> Vec<String> {
        let Some(kind) = self.items.get(stack.item).and_then(|i| i.utility.book) else {
            return Vec::new();
        };
        let book = Book::read(&stack.data);
        let tr =
            |key: &str, args: &[(&str, String)]| self.translations.text_with(language, key, args);
        let mut lines = Vec::new();
        if kind == crate::content::BookKind::Written {
            lines.extend(
                book.title
                    .map(|title| tr("book-title-line", &[("title", title)])),
            );
            lines.extend(
                book.author
                    .map(|author| tr("book-author-line", &[("author", author)])),
            );
            lines.push(tr(&format!("book-generation-{}", book.generation), &[]));
        }
        let written = book.pages.iter().filter(|page| !page.is_empty()).count();
        if written > 0 {
            lines.push(tr(
                "book-pages-line",
                &[("pages", book.pages.len().to_string())],
            ));
        }
        lines
    }
}

#[cfg(test)]
#[path = "book_tests.rs"]
mod tests;

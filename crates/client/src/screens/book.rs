//! A book open in hand: a writable one is written page by page (keyboard or on-screen
//! keyboard) and signed with a title; a written one is only read. The pages go to the
//! server when the book closes (it keeps them bounded and decides).

use super::menu::{Effect, Shared};
use crate::ui::ScreenModel;
use strata_core::book::{Book, MAX_PAGE_CHARS, MAX_PAGES, MAX_TITLE_CHARS};
use strata_core::content::{BookKind, Content};
use strata_core::inventory::ItemStack;
use strata_protocol::{BookSignature, InventoryRequest};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BookState {
    /// The player slot holding the book.
    pub slot: usize,
    pub book: Book,
    pub page: usize,
    /// A written book: read only.
    pub read_only: bool,
    /// The title asked before signing.
    pub signing: Option<String>,
    changed: bool,
}

impl BookState {
    /// The book in `stack`, if it is one.
    pub fn open(slot: usize, stack: &ItemStack, content: &Content) -> Option<Self> {
        let kind = content.items.get(stack.item)?.utility.book?;
        let mut book = Book::read(&stack.data);
        if book.pages.is_empty() {
            book.pages.push(String::new());
        }
        Some(Self {
            slot,
            book,
            page: 0,
            read_only: kind == BookKind::Written,
            signing: None,
            changed: false,
        })
    }

    fn page_text(&self) -> &str {
        self.book.pages.get(self.page).map_or("", String::as_str)
    }

    /// Next page; a writable book gets a new blank one at its end (up to `MAX_PAGES`).
    fn turn(&mut self, forward: bool) {
        if !forward {
            self.page = self.page.saturating_sub(1);
            return;
        }
        let last = self.page + 1 >= self.book.pages.len();
        if last && !self.read_only && self.book.pages.len() < MAX_PAGES {
            self.book.pages.push(String::new());
        }
        self.page = (self.page + 1).min(self.book.pages.len().saturating_sub(1));
    }

    /// Characters typed on the page (`\u{8}` erases one).
    fn type_page(&mut self, text: &str) {
        if self.read_only {
            return;
        }
        if let Some(page) = self.book.pages.get_mut(self.page) {
            self.changed |= edit(page, text, MAX_PAGE_CHARS);
        }
    }

    /// The request that saves the pages (and signs with `title`), if any is due.
    fn request(&self, title: Option<String>, author: String) -> Option<InventoryRequest> {
        if self.read_only || (!self.changed && title.is_none()) {
            return None;
        }
        Some(InventoryRequest::WriteBook {
            slot: u16::try_from(self.slot).ok()?,
            pages: self.book.pages.clone(),
            sign: title.map(|title| BookSignature { title, author }),
        })
    }
}

/// Appends `text` to `line` (`\u{8}` erases), at most `max` characters; whether it changed.
fn edit(line: &mut String, text: &str, max: usize) -> bool {
    let before = line.clone();
    for ch in text.chars() {
        if ch == '\u{8}' {
            line.pop();
        } else if !ch.is_control() && line.chars().count() < max {
            line.push(ch);
        }
    }
    *line != before
}

/// The signature's author: the name of the session on this computer (the multiplayer
/// accounts of v1.0 will replace it), or « Anonymous ».
fn author_name(shared: &Shared<'_>) -> String {
    ["USER", "USERNAME"]
        .into_iter()
        .find_map(|name| std::env::var(name).ok().filter(|v| !v.trim().is_empty()))
        .unwrap_or_else(|| shared.tr("book-anonymous"))
}

impl super::Screens {
    /// A book right-clicked in hand opens its screen.
    pub(super) fn follow_book(&mut self, game: &mut crate::gameplay::Gameplay, content: &Content) {
        let Some(slot) = game.interaction.open_book.take() else {
            return;
        };
        let state =
            (game.inventory.stack(slot)).and_then(|stack| BookState::open(slot, stack, content));
        if let Some(state) = state {
            self.stack.push(super::menu::Menu::Book(state));
            self.reset_focus();
        }
    }
}

pub struct BookModel<'a> {
    pub state: &'a mut BookState,
    pub shared: Shared<'a>,
}

impl BookModel<'_> {
    fn send(&mut self, title: Option<String>) {
        let request = self.state.request(title, author_name(&self.shared));
        if let (Some(request), Some(inventory)) = (request, self.shared.inventory.as_mut()) {
            inventory.request(request);
        }
        self.state.changed = false;
    }
}

impl ScreenModel for BookModel<'_> {
    fn text(&self, id: &str) -> Option<String> {
        let state = &*self.state;
        match id {
            "heading" => Some(match &state.book.title {
                Some(title) if state.read_only => title.clone(),
                _ => self.shared.tr("ui-book-heading"),
            }),
            "author" => (state.book.author.clone())
                .filter(|_| state.read_only)
                .map(|author| self.shared.tr_with("ui-book-author", &[("author", author)])),
            "page_text" => Some(state.page_text().to_owned()),
            "page_number" => Some(self.shared.tr_with(
                "ui-book-page",
                &[
                    ("page", (state.page + 1).to_string()),
                    ("pages", state.book.pages.len().to_string()),
                ],
            )),
            "page" => Some(state.page_text().to_owned()),
            "title" => state.signing.clone(),
            _ => None,
        }
    }

    fn shown(&self, id: &str) -> bool {
        let state = &*self.state;
        match id {
            "writing" => !state.read_only && state.signing.is_none(),
            "signing" => state.signing.is_some(),
            "reading" => state.read_only,
            _ => true,
        }
    }

    fn type_text(&mut self, id: &str, text: &str) {
        match id {
            "page" => self.state.type_page(text),
            "title" => {
                if let Some(title) = self.state.signing.as_mut() {
                    edit(title, text, MAX_TITLE_CHARS);
                }
            }
            _ => {}
        }
    }

    fn activate(&mut self, id: &str, _: usize) {
        match id {
            "previous" => self.state.turn(false),
            "next" => self.state.turn(true),
            "sign" => {
                self.state.signing = Some(String::new());
                self.shared.effects.push(Effect::ClearFocus);
            }
            "cancel" => {
                self.state.signing = None;
                self.shared.effects.push(Effect::ClearFocus);
            }
            "confirm" => {
                let title = self.state.signing.clone().filter(|t| !t.trim().is_empty());
                if title.is_some() {
                    self.send(title);
                    self.shared.effects.push(Effect::Pop);
                }
            }
            "done" | "close" => {
                self.send(None);
                self.shared.effects.push(Effect::Pop);
            }
            _ => {}
        }
    }

    fn back(&mut self) -> bool {
        if self.state.signing.take().is_some() {
            self.shared.effects.push(Effect::ClearFocus);
            return true;
        }
        self.send(None);
        false
    }
}

#[cfg(test)]
#[path = "book_tests.rs"]
mod tests;

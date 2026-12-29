//! Light markup inside translated texts (Fluent leaves `<` alone):
//! - `<key:Inventory>`: the key or button bound to an action, drawn as a key cap and
//!   following the last device used (keyboard or gamepad);
//! - `<c:accent>…</c>`: text in the accent color; `<c:good>`, `<c:bad>`: in the theme's
//!   colors for what can or cannot be done (a price one can or cannot pay).
//!
//! Anything else is shown as written.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Span<'a> {
    Text { text: &'a str, ink: Ink },
    Key(&'a str),
}

/// The colour of a run of text.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Ink {
    #[default]
    Plain,
    Accent,
    Good,
    Bad,
}

pub fn parse(text: &str) -> Vec<Span<'_>> {
    let mut spans = Vec::new();
    let mut ink = Ink::Plain;
    let mut rest = text;
    while !rest.is_empty() {
        let (tag, before, after) = match next_tag(rest) {
            Some(found) => found,
            None => {
                spans.push(Span::Text { text: rest, ink });
                break;
            }
        };
        if !before.is_empty() {
            spans.push(Span::Text { text: before, ink });
        }
        match tag {
            Tag::Key(action) => spans.push(Span::Key(action)),
            Tag::Ink(chosen) => ink = chosen,
            Tag::End => ink = Ink::Plain,
        }
        rest = after;
    }
    spans
}

/// `text` without markup, its keys named by `key`, for where nothing is drawn richly.
pub fn plain(text: &str, key: impl Fn(&str) -> String) -> String {
    let spans = parse(text).into_iter();
    spans
        .map(|span| match span {
            Span::Text { text, .. } => text.to_owned(),
            Span::Key(action) => key(action),
        })
        .collect()
}

enum Tag<'a> {
    Key(&'a str),
    Ink(Ink),
    End,
}

/// The first well-formed tag: (tag, text before it, text after it).
fn next_tag(text: &str) -> Option<(Tag<'_>, &str, &str)> {
    let mut search = 0;
    while let Some(start) = text[search..].find('<').map(|i| i + search) {
        let end = text[start..].find('>').map(|i| i + start)?;
        let inner = &text[start + 1..end];
        let tag = match inner {
            "c:accent" => Some(Tag::Ink(Ink::Accent)),
            "c:good" => Some(Tag::Ink(Ink::Good)),
            "c:bad" => Some(Tag::Ink(Ink::Bad)),
            "/c" => Some(Tag::End),
            _ => inner
                .strip_prefix("key:")
                .filter(|a| !a.is_empty())
                .map(Tag::Key),
        };
        if let Some(tag) = tag {
            return Some((tag, &text[..start], &text[end + 1..]));
        }
        search = start + 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_accents_are_recognised() {
        let spans = parse("Press <key:Jump> to <c:accent>fly</c>!");
        assert_eq!(
            spans,
            [
                Span::Text {
                    text: "Press ",
                    ink: Ink::Plain
                },
                Span::Key("Jump"),
                Span::Text {
                    text: " to ",
                    ink: Ink::Plain
                },
                Span::Text {
                    text: "fly",
                    ink: Ink::Accent
                },
                Span::Text {
                    text: "!",
                    ink: Ink::Plain
                },
            ]
        );
    }

    #[test]
    fn good_and_bad_inks_are_recognised() {
        let spans = parse("<c:good>3</c> <c:bad>9</c>");
        let inks: Vec<Ink> = spans
            .iter()
            .filter_map(|span| match span {
                Span::Text { ink, .. } => Some(*ink),
                Span::Key(_) => None,
            })
            .collect();
        assert_eq!(inks, [Ink::Good, Ink::Plain, Ink::Bad]);
    }

    #[test]
    fn unknown_or_broken_tags_stay_text() {
        assert_eq!(
            parse("a < b <x> c"),
            [Span::Text {
                text: "a < b <x> c",
                ink: Ink::Plain
            }]
        );
        assert_eq!(
            parse("<key:>"),
            [Span::Text {
                text: "<key:>",
                ink: Ink::Plain
            }]
        );
    }
}

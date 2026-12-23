//! What a player writes on a sign: plain characters, never markup nor a translation key.
//! Whoever reads it draws it as it is; the server alone cleans and stores it.

use crate::id::Identifier;
use crate::inventory::{DataValue, ItemData};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

pub const SIGN_LINES: usize = 4;
/// Characters of one line.
pub const SIGN_LINE_LENGTH: usize = 18;

/// Under which the text is kept in the block's data.
static KEY: LazyLock<Option<Identifier>> =
    LazyLock::new(|| Identifier::new("strata", "sign_text").ok());

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SignText(pub [String; SIGN_LINES]);

impl SignText {
    /// The text as it may be written: lines cut to length, invisible and control
    /// characters (line breaks, reading direction…) taken out.
    pub fn cleaned(&self) -> Self {
        Self(std::array::from_fn(|line| {
            let kept = self.0[line].chars().filter(|&c| is_writable(c));
            let cut: String = kept.take(SIGN_LINE_LENGTH).collect();
            cut.trim_end().to_owned()
        }))
    }

    pub fn is_blank(&self) -> bool {
        self.0.iter().all(String::is_empty)
    }

    pub fn write_to(&self, data: &mut ItemData) {
        if let Some(key) = KEY.as_ref() {
            data.set(key.clone(), DataValue::Text(self.0.join("\n")));
        }
    }

    /// The text kept in a block's data, cleaned again: a save may have been edited.
    pub fn read_from(data: &ItemData) -> Option<Self> {
        let DataValue::Text(text) = data.get(KEY.as_ref()?)? else {
            return None;
        };
        let mut lines = text.split('\n');
        let text = Self(std::array::from_fn(|_| {
            lines.next().unwrap_or_default().to_owned()
        }));
        Some(text.cleaned())
    }
}

/// Neither a control character nor one that changes how its neighbours are drawn.
pub fn is_writable(c: char) -> bool {
    !c.is_control()
        && !matches!(c,
            '\u{00AD}' | '\u{061C}' | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}' | '\u{FEFF}' | '\u{FFF0}'..='\u{FFFB}')
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn text(lines: [&str; SIGN_LINES]) -> SignText {
        SignText(lines.map(String::from))
    }

    #[test]
    fn hostile_text_is_cut_and_stripped_never_read() {
        let long = "é".repeat(5000);
        let raw = text([
            &long,
            "a\nb\r\tc\0",
            "\u{202E}gauche\u{200B}  ",
            "<c:red>{ $x }",
        ]);
        let clean = raw.cleaned();
        assert_eq!(clean.0[0].chars().count(), SIGN_LINE_LENGTH);
        assert_eq!(clean.0[1], "abc");
        assert_eq!(clean.0[2], "gauche");
        assert_eq!(clean.0[3], "<c:red>{ $x }", "kept as the plain text it is");
        assert_eq!(clean.cleaned(), clean);
    }

    #[test]
    fn it_comes_back_from_the_block_data() {
        let written = text(["Auberge", "", "du Chat", ""]);
        let mut data = ItemData::default();
        assert_eq!(SignText::read_from(&data), None);
        written.write_to(&mut data);
        assert_eq!(SignText::read_from(&data), Some(written));
    }

    #[test]
    fn a_save_edited_by_hand_stays_within_bounds() {
        let mut data = ItemData::default();
        let forged = format!("{}\n1\n2\n3\n4\n5", "x".repeat(300));
        data.set("strata:sign_text".parse().unwrap(), DataValue::Text(forged));
        let read = SignText::read_from(&data).unwrap();
        assert_eq!(read.0[0].len(), SIGN_LINE_LENGTH);
        assert_eq!(read.0[3], "3");
    }
}

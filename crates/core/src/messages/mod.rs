//! Messages the player finds: notes read in the world and lines of their own journal.
//! A message may be signed with the symbol of a signer (`signers/`): the signer's seal
//! is the note item that carries their messages, drawn beside them in the journal.
//! A note keeps its message, and the place it may mark, in its stack's data.

mod load;

pub(crate) use load::load_messages;

use crate::content::ItemId;
use crate::id::Identifier;
use crate::inventory::{DataValue, ItemData};
use std::collections::BTreeMap;

const MESSAGE: (&str, &str) = ("strata", "message");
const MARK: (&str, &str) = ("strata", "mark");

/// `signers/<name>.ron`, resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signer {
    /// The note item bearing the signer's symbol.
    pub seal: ItemId,
}

/// `messages/<name>.ron`, resolved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub signer: Option<Identifier>,
    /// Drawn beside an unsigned message in the journal (the map it came from).
    pub icon: Option<ItemId>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Messages {
    pub signers: BTreeMap<Identifier, Signer>,
    pub messages: BTreeMap<Identifier, Message>,
}

impl Messages {
    pub fn get(&self, id: &Identifier) -> Option<&Message> {
        self.messages.get(id)
    }

    /// The seal of the message's signer (none for an unsigned line).
    pub fn seal(&self, id: &Identifier) -> Option<ItemId> {
        let signer = self.get(id)?.signer.as_ref()?;
        self.signers.get(signer).map(|s| s.seal)
    }

    /// The item drawn beside a message: its signer's seal, or its own icon.
    pub fn icon(&self, id: &Identifier) -> Option<ItemId> {
        self.seal(id).or_else(|| self.get(id)?.icon)
    }

    /// Fluent keys of every message text and signature.
    pub fn translation_keys(&self) -> impl Iterator<Item = String> + '_ {
        let texts = self.messages.keys().map(text_key);
        let signers = self.signers.keys().map(signature_key);
        texts.chain(signers)
    }
}

/// Fluent key of a message's text.
pub fn text_key(id: &Identifier) -> String {
    id.translation_key("message")
}

/// Fluent key of the signature under a signer's messages (their symbol, described).
pub fn signature_key(signer: &Identifier) -> String {
    signer.translation_key("signer")
}

fn key((space, name): (&str, &str)) -> Option<Identifier> {
    Identifier::new(space, name).ok()
}

/// The message a note carries.
pub fn note_message(data: &ItemData) -> Option<Identifier> {
    match data.get(&key(MESSAGE)?)? {
        DataValue::Id(id) => Some(id.clone()),
        _ => None,
    }
}

/// The place a note marks (a scribbled map): its dimension (unknown in notes written
/// before it was kept: the reader's) and block. Kept as `[Id, Int, Int, Int]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteMark {
    pub dimension: Option<Identifier>,
    pub pos: [i32; 3],
}

/// The place a note marks, if any.
pub fn note_mark(data: &ItemData) -> Option<NoteMark> {
    let DataValue::List(values) = data.get(&key(MARK)?)? else {
        return None;
    };
    let dimension = match values.first() {
        Some(DataValue::Id(id)) => Some(id.clone()),
        _ => None,
    };
    let coords: Vec<i32> = values
        .iter()
        .filter_map(|value| match value {
            DataValue::Int(v) => i32::try_from(*v).ok(),
            _ => None,
        })
        .collect();
    let pos = coords.try_into().ok()?;
    Some(NoteMark { dimension, pos })
}

/// Writes a message (and the place it marks) into a note's data.
pub fn write_note(data: &mut ItemData, message: &Identifier, mark: Option<&NoteMark>) {
    if let Some(k) = key(MESSAGE) {
        data.set(k, DataValue::Id(message.clone()));
    }
    if let (Some(k), Some(mark)) = (key(MARK), mark) {
        let dimension = mark.dimension.clone().map(DataValue::Id);
        let coords = mark.pos.iter().map(|&v| DataValue::Int(i64::from(v)));
        data.set(
            k,
            DataValue::List(dimension.into_iter().chain(coords).collect()),
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;

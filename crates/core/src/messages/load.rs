//! Reading `signers/<name>.ron` (the note item bearing each symbol) and
//! `messages/<name>.ron` (who signs each message; the text is in the translations).

use super::{Message, Messages, Signer};
use crate::content::{Item, ItemId, Registry};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Signer", deny_unknown_fields)]
struct SignerDef {
    seal: Identifier,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename = "Message", deny_unknown_fields)]
struct MessageDef {
    #[serde(default)]
    signer: Option<Identifier>,
    /// An item drawn beside an unsigned message (the map it came from).
    #[serde(default)]
    icon: Option<Identifier>,
}

pub(crate) fn load_messages(
    packs: &PackSet,
    items: &Registry<ItemId, Item>,
    errors: &mut Vec<PackError>,
) -> Messages {
    let mut messages = Messages::default();
    for (id, Sourced { value, source }) in packs.layered::<SignerDef>("signers", errors) {
        let seal = items.key(&value.seal);
        let note = seal
            .and_then(|seal| items.get(seal))
            .is_some_and(|i| i.utility.note);
        match seal.filter(|_| note) {
            Some(seal) => {
                messages.signers.insert(id, Signer { seal });
            }
            None => errors.push(PackError::invalid(
                &source,
                format!("seal `{}` is no note item", value.seal),
            )),
        }
    }
    for (id, Sourced { value, source }) in packs.layered::<MessageDef>("messages", errors) {
        if let Some(signer) = value.signer.as_ref()
            && !messages.signers.contains_key(signer)
        {
            errors.push(PackError::invalid(
                &source,
                format!("unknown signer `{signer}`"),
            ));
            continue;
        }
        let icon = value.icon.as_ref().and_then(|icon| {
            let found = items.key(icon);
            if found.is_none() {
                errors.push(PackError::invalid(
                    &source,
                    format!("unknown item `{icon}`"),
                ));
            }
            found
        });
        let signer = value.signer;
        messages.messages.insert(id, Message { signer, icon });
    }
    messages
}

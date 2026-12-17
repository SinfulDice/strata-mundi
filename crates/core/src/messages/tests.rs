use super::*;
use crate::content::Content;
use crate::pack::PackSet;
use std::path::Path;

fn content() -> Content {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
    let packs = PackSet::discover(&dir, &mut Vec::new());
    let (content, errors) = Content::load(&packs, &PackSet::default());
    let ours: Vec<_> = errors
        .iter()
        .filter(|e| e.to_string().contains("signers") || e.to_string().contains("messages"))
        .collect();
    assert!(ours.is_empty(), "{ours:#?}");
    content
}

fn id(text: &str) -> Identifier {
    text.parse().unwrap()
}

#[test]
fn signed_messages_name_their_seal_and_lines_of_the_journal_none() {
    let content = content();
    let messages = &content.messages;
    let leaf = content.items.key(&id("strata:leaf_note")).unwrap();
    assert_eq!(messages.seal(&id("strata:camp_note")), Some(leaf));
    assert_eq!(messages.seal(&id("strata:camp_arrival")), None);
    let moon = content.items.key(&id("strata:moon_note")).unwrap();
    assert_eq!(messages.icon(&id("strata:camp_dream")), Some(moon));
    let map = content.items.key(&id("strata:scribbled_map")).unwrap();
    assert_eq!(messages.icon(&id("strata:camp_map")), Some(map));
    assert_eq!(messages.icon(&id("strata:camp_arrival")), None);
    assert!(content.items.get(leaf).unwrap().utility.note);
}

#[test]
fn every_message_and_signature_is_translated() {
    let content = content();
    let keys: Vec<String> = content.messages.translation_keys().collect();
    assert!(keys.contains(&"message-strata-camp_note".to_owned()));
    assert!(keys.contains(&"signer-strata-somnifer".to_owned()));
    assert!(content.translations.missing(&keys).is_empty());
}

#[test]
fn a_note_keeps_its_message_and_mark_in_its_data() {
    let mut data = ItemData::default();
    assert_eq!(note_message(&data), None);
    let mark = NoteMark {
        dimension: Some(id("strata:terra")),
        pos: [120, 70, -340],
    };
    write_note(&mut data, &id("strata:camp_map"), Some(&mark));
    assert_eq!(note_message(&data), Some(id("strata:camp_map")));
    assert_eq!(note_mark(&data), Some(mark));
    let older = NoteMark {
        dimension: None,
        pos: [1, 2, 3],
    };
    write_note(&mut data, &id("strata:camp_map"), Some(&older));
    assert_eq!(
        note_mark(&data),
        Some(older),
        "a mark without its dimension"
    );
    let mut plain = ItemData::default();
    write_note(&mut plain, &id("strata:camp_note"), None);
    assert_eq!(note_mark(&plain), None);
}

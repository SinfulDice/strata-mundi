#![allow(clippy::unwrap_used)]
//! Every interface text has its translations.

/// Interface texts chosen in code rather than in screen files.
const CODE_KEYS: &[&str] = &[
    "ui-inventory-protection-partial",
    "knowledge-unknown-number",
    "ui-study-empty",
    "ui-study-reveals",
    "ui-study-recipe",
    "ui-study-stats",
    "ui-study-nothing",
    "ui-study-destroys",
    "ui-study-keeps",
    "ui-journal-studied",
    "ui-journal-bestiary",
    "ui-journal-places",
    "ui-journal-studied-empty",
    "ui-journal-studied-all",
    "ui-journal-studied-detail",
    "ui-journal-places-empty",
    "ui-journal-messages",
    "ui-journal-messages-empty",
    "ui-journal-message-own",
    "note-read",
    "note-blank",
    "note-marked",
    "landmark-strata-camp",
    "landmark-strata-marked",
    "camp-woke",
    "sunburnt-noted",
    "camp-tent-missing",
    "ui-new-world-start-camp",
    "note-line",
    "whistle-line",
    "gear-companion-line",
    "ui-companion-gear",
    "ui-companion-protection",
    "ui-companion-strikes",
    "ui-companion-heals",
    "ui-companion-taunts",
    "ui-companion-fetches",
    "ui-companion-shines",
    "grill-line",
    "ui-journal-place-here",
    "ui-journal-place-distance",
    "knowledge-studied",
    "names-more",
    "knowledge-page-learned",
    "knowledge-page-known",
    "knowledge-study-done",
    "knowledge-study-destroyed",
    "ui-bench-choose",
    super::inventory::TAB_ALL_KEY,
    "ui-editor-sample",
    "ui-error-incompatible",
    "ui-error-unavailable",
    "ui-error-broken",
    "ui-reload-failed",
    "ui-reload-blocks-changed",
    "ui-update-available",
    "ui-version",
    "ui-scale-times",
    "ui-world-detail",
    "ui-world-too-old",
    "ui-world-too-new",
    "ui-world-broken",
    "ui-worlds-empty",
    "ui-mode-creative",
    "ui-mode-survival",
    "ui-mode-adventure",
    "ui-mode-spectator",
    "ui-new-world-commands",
    "ui-advancements-reward-recipes",
    "ui-new-world-fall-damage",
    "ui-new-world-items-default",
    "ui-new-world-items-forever",
    "ui-new-world-items-minutes",
    "ui-new-world-stats",
    "ui-new-world-lore",
    "ui-new-world-mode",
    "ui-new-world-default-name",
    "ui-delete-question",
    "ui-play-time-hours",
    "ui-play-time-minutes",
    "ui-on",
    "ui-off",
    "ui-scale-auto",
    "ui-key-erase",
    "ui-key-shift",
    "ui-key-space",
    "ui-key-done",
    "ui-gen-type",
    "ui-gen-tab-general",
    "ui-gen-tab-layers",
    "ui-gen-tab-biome",
    "ui-gen-tab-code",
    "ui-gen-biome-size",
    "ui-gen-sea-level",
    "ui-gen-caves",
    "ui-gen-ores",
    "ui-gen-percent",
    "ui-gen-default",
    "ui-gen-thickness",
    "ui-gen-block",
    "ui-gen-layer-thickness",
    "ui-gen-code-applied",
    "ui-gen-preview-off",
    "ui-gen-preview-busy",
    "ui-gen-preview-legend",
    "ui-gen-preview-failed",
    "ui-gen-copied",
    "ui-gen-no-clipboard",
    "ui-new-world-hunger",
    "ui-new-world-thirst",
    "ui-new-world-stamina",
    "ui-new-world-survival-rate",
    "hud-effect",
    "hud-effects-sample",
    "hud-effect-separator",
    "ui-percent",
    "survival-food-line",
    "survival-thirst-line",
    "survival-salty-line",
    "survival-effect-line",
    "survival-cure-line",
    "survival-sips-line",
    "survival-fill-line",
    "ui-new-world-on-death",
    "ui-new-world-hardcore",
    "death-title",
    "death-hardcore-title",
    "death-score",
    "death-tomb",
    "death-dropped",
    "death-kept",
    "death-nothing",
    "hud-dummy-blow",
    "hud-dummy-critical",
    "bed-set",
    "bed-too-early",
    "bed-danger",
    "bed-too-far",
    "bed-missing",
    "bed-leave",
    "tomb-not-yours",
    "tomb-recovered",
    "ui-statistics-general",
    "ui-statistics-blocks",
    "ui-statistics-items",
    "ui-statistics-empty",
    "ui-statistics-title",
    "stat-value-blocks",
    "stat-value-km",
    "stat-value-time",
    "stat-value-hearts",
    "stat-value-mined-placed",
    "stat-per-item",
];

mod tests {
    use crate::input::translation_keys as key_translation_keys;
    use crate::ui::UiAssets;
    use std::path::Path;
    use strata_core::content::Content;
    use strata_core::pack::PackSet;

    #[test]
    fn every_interface_text_is_translated() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let mut errors = Vec::new();
        let packs = PackSet::discover(&assets.join("packs"), &mut errors);
        let ui = UiAssets::load(&assets.join("ui"), &packs, &mut errors).unwrap();
        assert!(errors.is_empty(), "{errors:#?}");
        let (content, _) = Content::load(&packs, &PackSet::default());
        let mut keys = ui.translation_keys();
        keys.extend(super::CODE_KEYS.iter().map(|k| (*k).to_owned()));
        keys.extend(key_translation_keys());
        keys.extend(super::super::options::translation_keys());
        keys.extend(super::super::skin::translation_keys(&content));
        keys.extend(super::super::slots::translation_keys().map(str::to_owned));
        keys.extend(crate::debug_overlay::translation_keys());
        keys.extend(super::super::console::translation_keys());
        keys.extend(content.survival.death_message_keys());
        let stats = content.statistics.list.iter();
        keys.extend(stats.map(|(id, _)| id.translation_key("stat")));
        let missing = content.translations.missing(&keys);
        assert!(missing.is_empty(), "missing translations: {missing:#?}");
    }

    #[test]
    fn every_kind_of_harm_has_several_death_messages() {
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let packs = PackSet::discover(&assets.join("packs"), &mut Vec::new());
        let (content, _) = Content::load(&packs, &PackSet::default());
        let survival = &content.survival;
        assert!(survival.damage.len() >= 13);
        for (kind, def) in &survival.damage {
            assert!(def.death_messages >= 2, "{kind}: {}", def.death_messages);
            let (cause, count) = survival.death_messages(Some(kind));
            assert_eq!((cause.as_ref(), count), (Some(kind), def.death_messages));
        }
        assert_eq!(survival.death_messages(None).0, None);
    }
}

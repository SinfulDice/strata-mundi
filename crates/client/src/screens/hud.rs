use crate::audio::{Direction, LIFETIME, Subtitle};
use crate::gameplay::Gameplay;
use crate::inventory::{ClientInventory, SLOTS};
use crate::ui::{LogLine, PartyRow, ScreenModel, SlotMark, Tone};
use strata_core::content::{Content, ItemId, ItemKind};

/// Data shown by the in-game overlay (sample values in the HUD editor).
pub struct HudModel<'a> {
    pub hotbar: &'a ClientInventory,
    pub content: &'a Content,
    /// The hammer area chosen, while a hammer is held.
    pub area: Option<String>,
    /// Translated name of the aimed block, if shown.
    pub target: Option<String>,
    /// How to get off the boat, while riding.
    pub mount: Option<String>,
    /// How far the block about to be placed may still reach out.
    pub reach: Option<String>,
    /// Sounds heard lately, oldest first.
    pub subtitles: Vec<LogLine>,
    /// The survival bars (none in creative); sample values in the editor.
    pub bars: Bars<'a>,
    /// Status effects, translated, with their time left.
    pub effects: Option<String>,
    /// A line from the server for a few seconds (a bed, a gravestone).
    pub notice: Option<String>,
    /// The temperature away from comfort, and the hint after it got worse.
    pub temperature: Option<String>,
    pub temperature_hint: Option<String>,
    /// How the level over the experience bar is written (`hud-level`).
    pub level_text: &'a dyn Fn(u32) -> String,
    /// Spectator: only the subtitles and messages stay.
    pub spectator: bool,
    /// Off when the player is seen from the front: the crosshair would point elsewhere.
    pub aims_ahead: bool,
    /// The heading strip's marks (none when turned off).
    pub heading: Option<Vec<crate::ui::HeadingMark>>,
    /// Where the player stands (option).
    pub coordinates: Option<String>,
    /// The line of a compass or a clock in hand.
    pub instrument: Option<String>,
    /// The advancement just made: its icon and translated title (option).
    pub toast: Option<(ItemId, String)>,
    /// The companions that go along (option).
    pub companions: Vec<PartyRow>,
}

/// How full each bar of the HUD is.
#[derive(Debug, Clone, Copy, Default)]
pub struct Bars<'a> {
    pub vitals: Option<&'a strata_protocol::VitalsView>,
    /// The bite or sip going on.
    pub using: Option<f32>,
    /// The recharge of the next blow, while it is not full.
    pub attack: Option<f32>,
    /// How charged the jump of their mount is, while it is held.
    pub jump: Option<f32>,
    /// Show the mana bar, empty, before magic exists (option).
    pub empty_mana: bool,
    /// Where the temperature sits on its scale (none when off).
    pub temperature: Option<f32>,
    /// HUD editor: every bar half full.
    pub sample: bool,
}

impl Bars<'_> {
    fn gauge(&self, id: &str) -> Option<f32> {
        if self.sample {
            return (id != "use").then_some(0.7);
        }
        if id == "use" {
            return self.using;
        }
        if id == "attack" {
            return self.attack;
        }
        if id == "jump" {
            return self.jump;
        }
        let vitals = self.vitals?;
        let fraction = |value: f32, max: f32| value / max.max(1.0);
        match id {
            "health" => Some(fraction(vitals.health, vitals.max_health)),
            "stamina" => vitals.stamina.map(|s| fraction(s, vitals.max_stamina)),
            "mana" => self.empty_mana.then_some(0.0),
            "food" => vitals.food.map(|f| fraction(f, vitals.max_food)),
            "thirst" => vitals.thirst.map(|t| fraction(t, vitals.max_thirst)),
            "breath" => (vitals.breath < vitals.max_breath)
                .then(|| fraction(f32::from(vitals.breath), f32::from(vitals.max_breath))),
            "temperature" => self.temperature,
            "experience" => Some(vitals.experience.progress),
            "mount_health" => vitals.mount,
            _ => None,
        }
    }

    /// The experience level over the bar (none at level 0).
    fn level(&self) -> Option<u32> {
        if self.sample {
            return Some(7);
        }
        let level = self.vitals?.experience.level;
        (level > 0).then_some(level)
    }
}

/// What a spectator still sees of the HUD.
const SPECTATOR_HUD: [&str; 2] = ["subtitles", "notice"];

impl ScreenModel for HudModel<'_> {
    fn hidden(&self, id: &str) -> bool {
        (self.spectator && !SPECTATOR_HUD.contains(&id)) || (id == "crosshair" && !self.aims_ahead)
    }

    fn shown(&self, id: &str) -> bool {
        id != "toast" || self.toast.is_some()
    }

    fn text(&self, id: &str) -> Option<String> {
        match id {
            "target" => self.target.clone(),
            "mount" => self.mount.clone(),
            "area" => self.area.clone(),
            "reach" => self.reach.clone(),
            "effects" => self.effects.clone(),
            "notice" => self.notice.clone(),
            "temperature" => self.temperature.clone(),
            "temperature_hint" => self.temperature_hint.clone(),
            "level" => self.bars.level().map(|level| (self.level_text)(level)),
            "coordinates" => self.coordinates.clone(),
            "instrument" => self.instrument.clone(),
            "toast_name" => self.toast.as_ref().map(|(_, name)| name.clone()),
            _ => None,
        }
    }

    fn gauge(&self, id: &str) -> Option<f32> {
        self.bars.gauge(id)
    }

    fn party(&self, _: &str) -> Vec<PartyRow> {
        self.companions.clone()
    }

    fn heading(&self, id: &str) -> Option<Vec<crate::ui::HeadingMark>> {
        (id == "heading").then(|| self.heading.clone()).flatten()
    }

    fn items(&self, id: &str) -> Vec<Option<ItemId>> {
        match id {
            "hotbar" => (0..SLOTS).map(|i| self.hotbar.slot(i)).collect(),
            "toast_icon" => vec![self.toast.as_ref().map(|&(item, _)| item)],
            _ => Vec::new(),
        }
    }

    fn selected(&self, id: &str) -> Option<usize> {
        (id == "hotbar").then(|| self.hotbar.selected_index())
    }

    fn marks(&self, id: &str) -> Vec<SlotMark> {
        match id {
            "hotbar" => self.hotbar.marks(SLOTS, self.content),
            _ => Vec::new(),
        }
    }

    fn log_lines(&self, id: &str) -> Vec<LogLine> {
        match id {
            "subtitles" => self.subtitles.clone(),
            _ => Vec::new(),
        }
    }
}

/// The toast of the advancement just made, unless turned off.
pub fn advancement_toast(
    game: &Gameplay,
    content: &Content,
    language: &str,
    on: bool,
) -> Option<(ItemId, String)> {
    let id = game.toasts.current().filter(|_| on)?;
    let advancements = &content.advancements;
    let entry = advancements.key(id).and_then(|a| advancements.get(a))?;
    Some((
        entry.icon,
        content.translations.text(language, &entry.title_key()),
    ))
}

/// Translated subtitles with their arrow; fading ones are dimmed.
pub fn subtitle_lines(subtitles: &[Subtitle], content: &Content, language: &str) -> Vec<LogLine> {
    let translations = &content.translations;
    subtitles
        .iter()
        .map(|line| {
            let sound = translations.text(language, &line.key);
            let text = translations.text_with(language, line.direction.key(), &[("sound", sound)]);
            let tone = if line.age > LIFETIME * 0.6 {
                Tone::Dim
            } else {
                Tone::Normal
            };
            LogLine { text, tone }
        })
        .collect()
}

/// What the HUD editor shows in place of real subtitles.
pub fn sample_subtitles() -> Vec<Subtitle> {
    vec![Subtitle {
        key: "subtitle-footsteps".to_owned(),
        direction: Direction::Left,
        age: 0.0,
    }]
}

/// Translated name of the block the player aims at, unless hidden in the options; for a
/// training dummy, its name and the damage of the last blows.
pub fn aimed_block_name(game: &Gameplay, content: &Content, language: &str) -> Option<String> {
    if !game.controls.show_block_name {
        return None;
    }
    if let Some(entity) = game.interaction.entity {
        return super::hud_combat::dummy_line(game, entity, content, language)
            .or_else(|| super::hud_creature::creature_line(game, entity, content, language));
    }
    let block = game.view.world.block_at(game.interaction.target?.block);
    let id = content.block_name(block)?;
    let item = content
        .items
        .key(id)
        .and_then(|item| content.items.get(item))?;
    matches!(item.kind, ItemKind::Block(_)).then(|| {
        content
            .translations
            .text(language, &id.translation_key("block"))
    })
}

/// The effects on the player, translated: « Saignement 12 s · Soin 4 s ».
/// Made again only when the gauges change.
pub fn effect_line(game: &Gameplay, content: &Content, language: &str) -> Option<String> {
    let view = (game.vitals.view.as_ref()).filter(|_| !game.mode().invulnerable())?;
    game.vitals
        .effects_line(language, || effects_text(view, content, language))
}

fn effects_text(
    view: &strata_protocol::VitalsView,
    content: &Content,
    language: &str,
) -> Option<String> {
    let translations = &content.translations;
    let parts: Vec<String> = view
        .effects
        .iter()
        .map(|effect| {
            let name = translations.text(language, &effect.effect.translation_key("effect"));
            let seconds = effect.seconds_left.to_string();
            translations.text_with(
                language,
                "hud-effect",
                &[("effect", name), ("seconds", seconds)],
            )
        })
        .collect();
    let separator = translations.text(language, "hud-effect-separator");
    (!parts.is_empty()).then(|| parts.join(&separator))
}

/// The survival bars of the player (none in creative or spectator).
pub fn player_bars<'a>(game: &'a Gameplay, content: &Content, empty_mana: bool) -> Bars<'a> {
    let survival = !game.mode().invulnerable();
    Bars {
        vitals: game.vitals.view.as_ref().filter(|_| survival),
        using: (game.tension(content))
            .or_else(|| game.vitals.use_progress(content).filter(|_| survival)),
        attack: Some(game.interaction.blow_charge(&game.inventory, content))
            .filter(|&charge| charge < 1.0 && game.controls.attack_indicator),
        jump: game.jump_charge(),
        empty_mana: empty_mana && survival,
        temperature: super::hud_temperature::temperature_gauge(game, content),
        sample: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_protocol::VitalsView;

    fn vitals() -> VitalsView {
        VitalsView {
            health: 10.0,
            max_health: 20.0,
            food: Some(15.0),
            max_food: 20.0,
            thirst: None,
            max_thirst: 20.0,
            stamina: Some(50.0),
            max_stamina: 100.0,
            breath: 300,
            max_breath: 300,
            can_sprint: true,
            ..VitalsView::default()
        }
    }

    #[test]
    fn bars_follow_the_gauges_and_hide_what_is_off() {
        let full = vitals();
        let mut bars = Bars {
            vitals: Some(&full),
            ..Bars::default()
        };
        assert_eq!(bars.gauge("health"), Some(0.5));
        assert_eq!(bars.gauge("food"), Some(0.75));
        assert_eq!(bars.gauge("thirst"), None, "thirst off");
        assert_eq!(bars.gauge("breath"), None, "full breath");
        assert_eq!(bars.gauge("mana"), None);
        assert_eq!(bars.gauge("temperature"), None, "temperature off");
        bars.temperature = Some(0.25);
        assert_eq!(bars.gauge("temperature"), Some(0.25));
        bars.empty_mana = true;
        assert_eq!(bars.gauge("mana"), Some(0.0));
        let mut diving = vitals();
        diving.breath = 150;
        bars.vitals = Some(&diving);
        assert_eq!(bars.gauge("breath"), Some(0.5));
        bars.vitals = None;
        assert_eq!(bars.gauge("health"), None, "creative");
        let sample = Bars {
            sample: true,
            ..Bars::default()
        };
        assert!(sample.gauge("experience").is_some());
        assert_eq!(sample.level(), Some(7));
        let mut learned = vitals();
        learned.experience.progress = 0.25;
        bars.vitals = Some(&learned);
        assert_eq!(bars.gauge("experience"), Some(0.25));
        assert_eq!(bars.level(), None, "level 0 is not written");
        let mut levelled = vitals();
        levelled.experience.level = 3;
        bars.vitals = Some(&levelled);
        assert_eq!(bars.level(), Some(3));
    }
}

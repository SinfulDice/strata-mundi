use super::Action;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

/// Gamepad buttons, laid out like a New 3DS (ABXY named by position).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PadButton {
    South,
    East,
    North,
    West,
    L1,
    R1,
    L2,
    R2,
    Select,
    Start,
    LeftStick,
    RightStick,
    DPadUp,
    DPadDown,
    DPadLeft,
    DPadRight,
}

/// A physical input. Keys are physical codes: `KeyW` is the key labelled Z on AZERTY.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Binding {
    Key(KeyCode),
    Mouse(MouseButton),
    Pad(PadButton),
}

/// Which inputs trigger which action; remappable in the options.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(from = "ByAction", into = "ByAction")]
pub struct Bindings {
    entries: Vec<(Binding, Action)>,
}

/// File form: each action with its inputs, easier to read and edit by hand.
type ByAction = BTreeMap<Action, Vec<Binding>>;

/// Order does not matter, only which input triggers which action.
impl PartialEq for Bindings {
    fn eq(&self, other: &Self) -> bool {
        ByAction::from(self.clone()) == ByAction::from(other.clone())
    }
}

/// Actions missing from the file (added by a newer version, or a deleted line) keep
/// their default inputs; an action written with `[]` stays unbound.
impl From<ByAction> for Bindings {
    fn from(map: ByAction) -> Self {
        let before = |action| !map.is_empty() && !map.contains_key(&action);
        let (before_backpack, before_views) =
            (before(Action::Backpack), before(Action::ChangeView));
        let before_orders = before(Action::Orders);
        let mut all = ByAction::from(Bindings::default());
        all.extend(map);
        if before_backpack {
            hand_over(&mut all, up_from_walking());
        }
        if before_views {
            give_room_to_the_views(&mut all);
        }
        if before_orders {
            keep_free_ones(&mut all, Action::Orders);
        }
        let entries = all
            .into_iter()
            .flat_map(|(action, inputs)| inputs.into_iter().map(move |b| (b, action)))
            .collect();
        Self { entries }
    }
}

/// An input that a new action takes from an older one, in files from before it.
struct HandOver {
    binding: Binding,
    from: Action,
    to: Action,
}

/// The d-pad up moved forward: it now opens the backpack.
fn up_from_walking() -> HandOver {
    HandOver {
        binding: Binding::Pad(PadButton::DPadUp),
        from: Action::MoveForward,
        to: Action::Backpack,
    }
}

/// To reload resources, the first that is free.
const RELOAD_KEYS: [KeyCode; 5] = [
    KeyCode::F6,
    KeyCode::F9,
    KeyCode::F10,
    KeyCode::F4,
    KeyCode::F12,
];

/// F5 and the d-pad right now change the view; resources are read again with F6, and the
/// d-pad left no longer walks sideways alone.
fn give_room_to_the_views(all: &mut ByAction) {
    let f5 = Binding::Key(KeyCode::F5);
    let reloaded_with_f5 = (all.get(&Action::ReloadResources)).is_some_and(|b| b.contains(&f5));
    for (binding, from) in [
        (f5, Action::ReloadResources),
        (Binding::Pad(PadButton::DPadRight), Action::MoveRight),
    ] {
        let to = Action::ChangeView;
        hand_over(all, HandOver { binding, from, to });
    }
    if reloaded_with_f5 {
        let free = |key: &Binding| !is_taken(all, *key, Action::ReloadResources);
        let key = RELOAD_KEYS.map(Binding::Key).into_iter().find(free);
        match (key, all.get_mut(&Action::ReloadResources)) {
            (Some(key), Some(reload)) if !reload.contains(&key) => reload.push(key),
            (None, _) => tracing::warn!("no key left to reload resources: pick one in the options"),
            _ => {}
        }
    }
    if let Some(left) = all.get_mut(&Action::MoveLeft) {
        left.retain(|binding| *binding != Binding::Pad(PadButton::DPadLeft));
    }
}

/// Unless the player gave the input to yet another action.
fn hand_over(all: &mut ByAction, change: HandOver) {
    if let Some(from) = all.get_mut(&change.from) {
        from.retain(|binding| *binding != change.binding);
    }
    if is_taken(all, change.binding, change.to)
        && let Some(to) = all.get_mut(&change.to)
    {
        to.retain(|binding| *binding != change.binding);
    }
}

/// A new action leaves the inputs the player gave to others.
fn keep_free_ones(all: &mut ByAction, action: Action) {
    let taken: Vec<Binding> = (all.get(&action).into_iter().flatten().copied())
        .filter(|&input| is_taken(all, input, action))
        .collect();
    if let Some(inputs) = all.get_mut(&action) {
        inputs.retain(|input| !taken.contains(input));
    }
}

fn is_taken(all: &ByAction, input: Binding, but: Action) -> bool {
    let in_game = |action: &Action| !format!("{action:?}").starts_with("Menu");
    (all.iter())
        .any(|(action, inputs)| *action != but && in_game(action) && inputs.contains(&input))
}

impl From<Bindings> for ByAction {
    fn from(bindings: Bindings) -> Self {
        let mut map: ByAction = Action::ALL.iter().map(|&a| (a, Vec::new())).collect();
        for (binding, action) in bindings.entries {
            map.entry(action).or_default().push(binding);
        }
        map
    }
}

impl Bindings {
    pub fn actions_for(&self, binding: Binding) -> impl Iterator<Item = Action> + '_ {
        self.entries
            .iter()
            .filter(move |(b, _)| *b == binding)
            .map(|(_, action)| *action)
    }

    /// Binds `binding` to `action`, replacing the action's previous binding of the same
    /// kind (keyboard and mouse, or gamepad).
    pub fn rebind(&mut self, action: Action, binding: Binding) {
        let pad = matches!(binding, Binding::Pad(_));
        self.entries
            .retain(|(b, a)| *a != action || matches!(b, Binding::Pad(_)) != pad);
        self.entries.push((binding, action));
    }

    /// Takes `binding` away from every action in `actions` but `keep`, so one key does not
    /// end up moving forward and backward at once.
    pub fn release(&mut self, binding: Binding, actions: &[Action], keep: Action) {
        self.entries
            .retain(|(b, a)| *b != binding || *a == keep || !actions.contains(a));
    }

    pub fn bindings_for(&self, action: Action) -> impl Iterator<Item = Binding> + '_ {
        self.entries
            .iter()
            .filter(move |(_, a)| *a == action)
            .map(|(binding, _)| *binding)
    }
}

impl Default for Bindings {
    fn default() -> Self {
        use Action::*;
        use Binding::{Key, Pad};
        Self {
            entries: vec![
                (Key(KeyCode::KeyW), MoveForward),
                (Key(KeyCode::KeyS), MoveBackward),
                (Key(KeyCode::KeyA), MoveLeft),
                (Key(KeyCode::KeyD), MoveRight),
                (Key(KeyCode::Space), Jump),
                (Key(KeyCode::ShiftLeft), Sneak),
                (Key(KeyCode::ControlLeft), Sprint),
                (Key(KeyCode::Escape), Pause),
                (Binding::Mouse(MouseButton::Left), Attack),
                (Binding::Mouse(MouseButton::Right), Use),
                (Binding::Mouse(MouseButton::Middle), PickBlock),
                (Key(KeyCode::KeyE), Inventory),
                (Key(KeyCode::KeyJ), Journal),
                (Key(KeyCode::KeyR), HammerArea),
                (Key(KeyCode::KeyF), Dash),
                (Key(KeyCode::KeyB), Backpack),
                (Key(KeyCode::KeyL), Advancements),
                (Key(KeyCode::KeyG), Orders),
                (Key(KeyCode::Digit1), Hotbar1),
                (Key(KeyCode::Digit2), Hotbar2),
                (Key(KeyCode::Digit3), Hotbar3),
                (Key(KeyCode::Digit4), Hotbar4),
                (Key(KeyCode::Digit5), Hotbar5),
                (Key(KeyCode::Digit6), Hotbar6),
                (Key(KeyCode::Digit7), Hotbar7),
                (Key(KeyCode::Digit8), Hotbar8),
                (Key(KeyCode::Digit9), Hotbar9),
                (Key(KeyCode::F7), RenderDistanceDown),
                (Key(KeyCode::F8), RenderDistanceUp),
                (Key(KeyCode::F3), ToggleDebug),
                (Key(KeyCode::KeyI), WatchCreatures),
                (Key(KeyCode::F5), ChangeView),
                (Key(KeyCode::F6), ReloadResources),
                (Key(KeyCode::KeyT), OpenConsole),
                (Key(KeyCode::Slash), OpenConsole),
                (Pad(PadButton::Select), Journal),
                (Pad(PadButton::DPadUp), Backpack),
                (Pad(PadButton::DPadDown), Dash),
                (Pad(PadButton::DPadRight), ChangeView),
                (Pad(PadButton::DPadLeft), Orders),
                (Pad(PadButton::South), Jump),
                (Pad(PadButton::RightStick), HammerArea),
                (Pad(PadButton::East), Sneak),
                (Pad(PadButton::LeftStick), Sprint),
                (Pad(PadButton::Start), Pause),
                (Pad(PadButton::R2), Attack),
                (Pad(PadButton::L2), Use),
                (Pad(PadButton::West), PickBlock),
                (Pad(PadButton::North), Inventory),
                (Pad(PadButton::R1), HotbarNext),
                (Key(KeyCode::ArrowUp), MenuUp),
                (Key(KeyCode::ArrowDown), MenuDown),
                (Key(KeyCode::ArrowLeft), MenuLeft),
                (Key(KeyCode::ArrowRight), MenuRight),
                (Key(KeyCode::Enter), MenuConfirm),
                (Key(KeyCode::Escape), MenuBack),
                (Key(KeyCode::Backspace), Erase),
                (Key(KeyCode::Tab), Complete),
                (Pad(PadButton::DPadUp), MenuUp),
                (Pad(PadButton::DPadDown), MenuDown),
                (Pad(PadButton::DPadLeft), MenuLeft),
                (Pad(PadButton::DPadRight), MenuRight),
                (Pad(PadButton::South), MenuConfirm),
                (Pad(PadButton::East), MenuBack),
                (Pad(PadButton::L1), HotbarPrevious),
                (Key(KeyCode::KeyQ), Drop),
                (Pad(PadButton::West), MenuSecondary),
                (Pad(PadButton::North), MenuTransfer),
                (Pad(PadButton::RightStick), MenuGather),
                (Pad(PadButton::LeftStick), MenuDrop),
                (Pad(PadButton::L1), MenuLock),
                (Binding::Mouse(MouseButton::Middle), MenuLock),
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_file_gives_the_dpad_up_to_the_backpack_if_free() {
        let up = Binding::Pad(PadButton::DPadUp);
        let mut old = ByAction::new();
        old.insert(Action::MoveForward, vec![Binding::Key(KeyCode::KeyW), up]);
        let bindings = Bindings::from(old.clone());
        assert_eq!(
            bindings
                .actions_for(up)
                .filter(|a| !format!("{a:?}").starts_with("Menu"))
                .collect::<Vec<_>>(),
            [Action::Backpack]
        );
        old.insert(Action::Jump, vec![up]);
        let bindings = Bindings::from(old);
        assert!(
            !bindings.bindings_for(Action::Backpack).any(|b| b == up),
            "taken by jump"
        );
    }

    #[test]
    fn an_older_file_gives_f5_to_the_views_and_reloads_with_f6() {
        let [f5, f6] = [KeyCode::F5, KeyCode::F6].map(Binding::Key);
        let right = Binding::Pad(PadButton::DPadRight);
        let mut old = ByAction::new();
        old.insert(Action::ReloadResources, vec![f5]);
        old.insert(Action::MoveRight, vec![Binding::Key(KeyCode::KeyD), right]);
        let of = |file: &ByAction, action| -> Vec<Binding> {
            Bindings::from(file.clone()).bindings_for(action).collect()
        };
        assert_eq!(of(&old, Action::ChangeView), [f5, right]);
        assert_eq!(of(&old, Action::ReloadResources), [f6]);
        assert_eq!(of(&old, Action::MoveRight), [Binding::Key(KeyCode::KeyD)]);
        // F6 taken as well: the next free key reloads.
        old.insert(Action::Dash, vec![f6]);
        assert_eq!(
            of(&old, Action::ReloadResources),
            [Binding::Key(KeyCode::F9)]
        );
        old.remove(&Action::Dash);
        // Already used for something else: left alone.
        old.insert(Action::Drop, vec![f5]);
        old.insert(Action::ReloadResources, vec![]);
        assert_eq!(of(&old, Action::ChangeView), [right]);
        assert!(of(&old, Action::ReloadResources).is_empty());
        // Saved since: nothing moves any more.
        let saved = ByAction::from(Bindings::default());
        assert_eq!(Bindings::from(saved), Bindings::default());
    }

    #[test]
    fn an_older_file_keeps_its_keys_from_the_wheel_of_orders() {
        let [g, left] = [
            Binding::Key(KeyCode::KeyG),
            Binding::Pad(PadButton::DPadLeft),
        ];
        let mut old = ByAction::from(Bindings::default());
        old.remove(&Action::Orders);
        let of = |file: &ByAction| -> Vec<Binding> {
            Bindings::from(file.clone())
                .bindings_for(Action::Orders)
                .collect()
        };
        assert_eq!(of(&old), [g, left]);
        old.insert(Action::Drop, vec![g]);
        assert_eq!(of(&old), [left]);
    }

    #[test]
    fn rebinding_replaces_only_the_same_kind_of_input() {
        let mut bindings = Bindings::default();
        bindings.rebind(Action::Jump, Binding::Key(KeyCode::KeyJ));
        let jump: Vec<_> = bindings.bindings_for(Action::Jump).collect();
        assert!(jump.contains(&Binding::Key(KeyCode::KeyJ)));
        assert!(!jump.contains(&Binding::Key(KeyCode::Space)));
        assert!(
            jump.contains(&Binding::Pad(PadButton::South)),
            "gamepad kept"
        );
    }

    #[test]
    fn a_key_given_to_one_action_leaves_the_others() {
        let mut bindings = Bindings::default();
        let w = Binding::Key(KeyCode::KeyW);
        let moves = [Action::MoveForward, Action::MoveBackward];
        bindings.release(w, &moves, Action::MoveBackward);
        bindings.rebind(Action::MoveBackward, w);
        assert_eq!(
            bindings.actions_for(w).collect::<Vec<_>>(),
            [Action::MoveBackward]
        );
    }

    #[test]
    fn missing_actions_keep_their_defaults() {
        let file: ByAction = [(Action::Jump, vec![Binding::Key(KeyCode::KeyJ)])].into();
        let bindings = Bindings::from(file);
        assert_eq!(bindings.bindings_for(Action::Jump).count(), 1);
        assert!(bindings.bindings_for(Action::Pause).count() > 0);
    }
}

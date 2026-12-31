/// What the player wants to do, independent of the device used.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Action {
    MoveForward,
    MoveBackward,
    MoveLeft,
    MoveRight,
    Jump,
    Sneak,
    Sprint,
    Attack,
    Use,
    PickBlock,
    Inventory,
    HotbarNext,
    HotbarPrevious,
    Hotbar1,
    Hotbar2,
    Hotbar3,
    Hotbar4,
    Hotbar5,
    Hotbar6,
    Hotbar7,
    Hotbar8,
    Hotbar9,
    Pause,
    RenderDistanceDown,
    RenderDistanceUp,
    ToggleDebug,
    ReloadResources,
    OpenConsole,
    MenuUp,
    MenuDown,
    MenuLeft,
    MenuRight,
    MenuConfirm,
    MenuBack,
    Erase,
    /// Tab in the console: complete the word being typed.
    Complete,
    /// Throw the held item (with sprint: the whole stack); in a screen, the pointed one.
    Drop,
    /// In an inventory: take half a stack, or put one item.
    MenuSecondary,
    /// In an inventory: send the stack to the other side (shift click).
    MenuTransfer,
    /// In an inventory: gather the same items onto the carried stack (double click).
    MenuGather,
    /// In an inventory, with a gamepad: throw one of the pointed stack.
    MenuDrop,
    /// In an inventory: lock or unlock the pointed slot.
    MenuLock,
    /// Opens the journal (recipe book first).
    Journal,
    /// With a miner's hammer in hand: the next area unlocked.
    HammerArea,
    /// With equipment that dashes: a short dash.
    Dash,
    /// Opens the backpack worn on the back.
    Backpack,
    /// Opens the progress tree.
    Advancements,
    /// The wheel of orders for the companions.
    Orders,
    /// First person, from behind, from the front.
    ChangeView,
    /// With `ToggleDebug` held: what the creatures nearby do and perceive.
    WatchCreatures,
}

impl Action {
    pub const COUNT: usize = 50;
    pub const ALL: [Action; Self::COUNT] = [
        Self::MoveForward,
        Self::MoveBackward,
        Self::MoveLeft,
        Self::MoveRight,
        Self::Jump,
        Self::Sneak,
        Self::Sprint,
        Self::Attack,
        Self::Use,
        Self::PickBlock,
        Self::Inventory,
        Self::HotbarNext,
        Self::HotbarPrevious,
        Self::Hotbar1,
        Self::Hotbar2,
        Self::Hotbar3,
        Self::Hotbar4,
        Self::Hotbar5,
        Self::Hotbar6,
        Self::Hotbar7,
        Self::Hotbar8,
        Self::Hotbar9,
        Self::Pause,
        Self::RenderDistanceDown,
        Self::RenderDistanceUp,
        Self::ToggleDebug,
        Self::ReloadResources,
        Self::OpenConsole,
        Self::MenuUp,
        Self::MenuDown,
        Self::MenuLeft,
        Self::MenuRight,
        Self::MenuConfirm,
        Self::MenuBack,
        Self::Erase,
        Self::Complete,
        Self::Drop,
        Self::MenuSecondary,
        Self::MenuTransfer,
        Self::MenuGather,
        Self::MenuDrop,
        Self::MenuLock,
        Self::Journal,
        Self::HammerArea,
        Self::Dash,
        Self::Backpack,
        Self::Advancements,
        Self::Orders,
        Self::ChangeView,
        Self::WatchCreatures,
    ];

    /// Names used in `<key:…>` markup, in the order of `ALL`.
    const NAMES: [&'static str; Self::COUNT] = [
        "MoveForward",
        "MoveBackward",
        "MoveLeft",
        "MoveRight",
        "Jump",
        "Sneak",
        "Sprint",
        "Attack",
        "Use",
        "PickBlock",
        "Inventory",
        "HotbarNext",
        "HotbarPrevious",
        "Hotbar1",
        "Hotbar2",
        "Hotbar3",
        "Hotbar4",
        "Hotbar5",
        "Hotbar6",
        "Hotbar7",
        "Hotbar8",
        "Hotbar9",
        "Pause",
        "RenderDistanceDown",
        "RenderDistanceUp",
        "ToggleDebug",
        "ReloadResources",
        "OpenConsole",
        "MenuUp",
        "MenuDown",
        "MenuLeft",
        "MenuRight",
        "MenuConfirm",
        "MenuBack",
        "Erase",
        "Complete",
        "Drop",
        "MenuSecondary",
        "MenuTransfer",
        "MenuGather",
        "MenuDrop",
        "MenuLock",
        "Journal",
        "HammerArea",
        "Dash",
        "Backpack",
        "Advancements",
        "Orders",
        "ChangeView",
        "WatchCreatures",
    ];

    /// By its name in the code (`Inventory`), as written in `<key:…>` markup.
    pub fn from_name(name: &str) -> Option<Self> {
        let index = Self::NAMES.iter().position(|n| *n == name)?;
        Some(Self::ALL[index])
    }
    pub const HOTBAR: [Action; 9] = [
        Self::Hotbar1,
        Self::Hotbar2,
        Self::Hotbar3,
        Self::Hotbar4,
        Self::Hotbar5,
        Self::Hotbar6,
        Self::Hotbar7,
        Self::Hotbar8,
        Self::Hotbar9,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn every_action_is_listed_once_in_order() {
        for (index, action) in Action::ALL.into_iter().enumerate() {
            assert_eq!(action.index(), index);
            assert_eq!(Action::from_name(&format!("{action:?}")), Some(action));
        }
    }

    #[test]
    fn texts_name_keys_that_exist_and_the_gear_hint_names_its_own() {
        for language in ["fr", "en", "lol"] {
            let lang = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../assets/packs/strata/lang")
                .join(language);
            for file in std::fs::read_dir(lang).unwrap() {
                let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
                for line in text.lines() {
                    let keys = line.split("<key:").skip(1);
                    let keys: Vec<_> = keys.map(|rest| rest.split('>').next().unwrap()).collect();
                    let known = keys.iter().all(|key| Action::from_name(key).is_some());
                    assert!(known, "{language}: {line}");
                    if line.starts_with("advancement-strata-companion_gear-hint") {
                        assert_eq!(keys, ["Sneak", "Use"], "{language}");
                    }
                }
            }
        }
    }
}

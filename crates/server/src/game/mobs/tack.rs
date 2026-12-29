//! What a mount wears and carries: put on by hand, seen in a screen of its own, saved with
//! it and dropped where it dies. What each piece does is in `harnesses/`.

use super::Game;
use crate::ecs::Entity;
use crate::game::OpenWindow;
use crate::loader::ColumnLoader;
use crate::save::{SavedData, SavedValue, load_slots, save_slots};
use strata_core::content::{BlockId, ItemId};
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::inventory::{Container, ItemStack};
use strata_core::physics::MountDef;
use strata_core::survival::engine;
use strata_protocol::{MountSheet, OpenedContainer, ServerMessage};

const WORN: &str = "worn";
const LOAD: &str = "load";

/// `worn` has a slot for each place of its species, `load` those its saddlebags give.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tack {
    pub worn: Container,
    pub load: Container,
}

impl Tack {
    fn shown(&self) -> Container {
        let slots = self.load.slots.iter().chain(&self.worn.slots);
        Container {
            slots: slots.cloned().collect(),
        }
    }

    fn drain(&mut self) -> Vec<ItemStack> {
        let mut all = self.worn.drain();
        all.extend(self.load.drain());
        all
    }

    pub(super) fn looks(&self) -> [Option<ItemId>; MountDef::PLACES] {
        std::array::from_fn(|place| self.worn.get(place).map(|stack| stack.item))
    }
}

impl Game {
    pub(in crate::game) fn mount_def_of(&self, entity: Entity) -> Option<&MountDef> {
        let kind = self.ecs.mobs.get(entity)?.kind;
        self.rules.entity(kind)?.mount.as_ref()
    }

    /// Grown up and one's own, if its species takes an owner.
    fn obeys(&self, entity: Entity) -> bool {
        let grown = self.rearing(entity).is_some_and(|r| !r.is_young());
        grown && !self.may_be_tamed(entity)
    }

    /// Whether something is where riding it needs it.
    pub(in crate::game) fn is_harnessed(&self, entity: Entity) -> bool {
        let (Some(mount), Some(mob)) = (self.mount_def_of(entity), self.ecs.mobs.get(entity))
        else {
            return false;
        };
        let place = |needed| mount.places.iter().position(|place| place == needed);
        let needed = mount.needs.as_ref().and_then(place);
        needed.is_none_or(|place| mob.tack.worn.get(place).is_some())
    }

    fn one_in_hand(&self) -> Option<ItemStack> {
        let stack = self.ecs.inventories.get(self.player)?.selected_stack()?;
        Some(ItemStack {
            count: 1,
            ..stack.clone()
        })
    }

    /// Puts the piece in hand where it goes, if nothing is there.
    pub(super) fn harness_up(&mut self, entity: Entity, item: ItemId) -> bool {
        let harnesses = &self.rules.husbandry.harnesses;
        let place = (self.mount_def_of(entity).zip(harnesses.get(&item)))
            .and_then(|(mount, piece)| mount.places.iter().position(|p| *p == piece.place));
        let free = place.filter(|&place| {
            let mob = self.ecs.mobs.get(entity);
            mob.is_some_and(|mob| mob.tack.worn.get(place).is_none())
        });
        let Some(place) = free.filter(|_| self.obeys(entity)) else {
            return false;
        };
        let Some(piece) = self.one_in_hand() else {
            return false;
        };
        self.fit_places(entity);
        if let Some(mob) = self.ecs.mobs.get_mut(entity)
            && let Some(slot) = mob.tack.worn.slots.get_mut(place)
        {
            *slot = Some(piece);
        }
        self.consume_held();
        self.fit_load(entity);
        self.keep(entity);
        true
    }

    fn fit_places(&mut self, entity: Entity) {
        let places = self.mount_def_of(entity).map_or(0, |def| def.places.len());
        if let Some(mob) = self.ecs.mobs.get_mut(entity) {
            let cut = mob.tack.worn.resize(places);
            self.hand_back(entity, cut);
        }
    }

    /// As many slots as its saddlebags give; what no longer has one goes to the player.
    fn fit_load(&mut self, entity: Entity) {
        let harnesses = &self.rules.husbandry.harnesses;
        let Some(mob) = self.ecs.mobs.get_mut(entity) else {
            return;
        };
        let pieces = mob.tack.worn.slots.iter().flatten();
        let slots = pieces.filter_map(|stack| harnesses.get(&stack.item));
        let slots: usize = slots.map(|piece| usize::from(piece.storage)).sum();
        let cut = mob.tack.load.resize(slots);
        self.hand_back(entity, cut);
    }

    /// To the player if near, or on the ground beside it.
    fn hand_back(&mut self, entity: Entity, stacks: Vec<ItemStack>) {
        let near = self.is_at_hand(entity);
        for stack in stacks {
            let left = match near {
                true => self.give(stack),
                false => Some(stack),
            };
            if let Some(at) = self.middle_of(entity) {
                self.spill(left, at);
            }
        }
    }

    pub(super) fn drop_tack(&mut self, entity: Entity) {
        let at = self.middle_of(entity);
        let tack = (self.ecs.mobs.get_mut(entity)).map(|mob| std::mem::take(&mut mob.tack));
        if let Some((mut tack, at)) = tack.zip(at) {
            self.spill(tack.drain(), at);
        }
    }

    pub(in crate::game) fn tack_protection(&self, entity: Entity) -> u16 {
        let harnesses = &self.rules.husbandry.harnesses;
        let worn = (self.ecs.mobs.get(entity)).map(|mob| mob.tack.worn.slots.iter().flatten());
        (worn.into_iter().flatten())
            .filter_map(|stack| harnesses.get(&stack.item))
            .fold(0, |sum, piece| sum.saturating_add(piece.protection))
    }

    fn is_at_hand(&self, entity: Entity) -> bool {
        let ridden = self.ecs.mounts.get(self.player) == Some(&entity);
        ridden
            || self.is_there(entity)
                && (self.aimed_boxes(entity).iter()).any(|space| self.reaches(space))
    }

    /// The screen of what a mount wears and carries.
    pub(in crate::game) fn open_mount(&mut self, loader: &ColumnLoader, entity: Entity) -> bool {
        let has_places = (self.mount_def_of(entity)).is_some_and(|def| !def.places.is_empty());
        if !(has_places && self.obeys(entity) && self.is_at_hand(entity)) {
            return false;
        }
        self.close_window(loader);
        self.fit_places(entity);
        self.fit_load(entity);
        let window = OpenWindow {
            block: BlockId::AIR,
            halves: Vec::new(),
            bag: None,
            carried: None,
            mount: Some(entity),
        };
        let opened = OpenedContainer {
            block: window.block,
            pos: BlockPos::new(0, 0, 0),
            contents: self.mount_contents(entity),
            upgrades_at: self.load_of(entity),
            furnace: None,
            bag: None,
            tank: None,
            mount: self.mount_sheet(entity),
        };
        self.ecs.windows.insert(self.player, window);
        self.furnace_view = None;
        (self.messages).push(ServerMessage::ContainerOpened(Box::new(opened)));
        true
    }

    /// The inventory key, in the saddle.
    pub(in crate::game) fn open_ridden(&mut self, loader: &ColumnLoader) {
        if let Some(mount) = self.ecs.mounts.get(self.player).copied() {
            self.open_mount(loader, mount);
        }
    }

    fn mount_sheet(&self, entity: Entity) -> Option<MountSheet> {
        let kind = self.ecs.mobs.get(entity)?.kind;
        let [speed, jump, health] = self.known_traits(entity);
        Some(MountSheet {
            kind,
            speed,
            jump,
            health,
        })
    }

    pub(in crate::game) fn mount_is_open(&self, entity: Entity) -> bool {
        self.obeys(entity) && self.is_at_hand(entity)
    }

    pub(in crate::game) fn mount_contents(&self, entity: Entity) -> Container {
        (self.ecs.mobs.get(entity)).map_or_else(Container::default, |mob| mob.tack.shown())
    }

    /// Slots of its load: its places come after them in the screen.
    pub(in crate::game) fn load_of(&self, entity: Entity) -> u16 {
        let load = (self.ecs.mobs.get(entity)).map_or(0, |mob| mob.tack.load.len());
        u16::try_from(load).unwrap_or(u16::MAX)
    }

    /// Puts back what was clicked: a piece taken off or put on changes the room there is.
    pub(in crate::game) fn put_back_mount(&mut self, entity: Entity, contents: Container) {
        let before = self.load_of(entity);
        let Some(mob) = self.ecs.mobs.get_mut(entity) else {
            self.throw_all(contents.slots.into_iter().flatten());
            return;
        };
        let mut slots = contents.slots;
        mob.tack.worn.slots = slots.split_off(usize::from(before).min(slots.len()));
        mob.tack.load.slots = slots;
        self.fit_load(entity);
        self.keep(entity);
        let upgrades_at = self.load_of(entity);
        if upgrades_at != before {
            self.messages.push(ServerMessage::ContainerUpgraded {
                block: BlockId::AIR,
                upgrades_at,
            });
        }
        let shown = self.mount_contents(entity);
        (self.messages).push(ServerMessage::ContainerContents(Box::new(shown)));
    }

    pub(in crate::game) fn places_of(&self, entity: Entity) -> Vec<Identifier> {
        (self.mount_def_of(entity)).map_or_else(Vec::new, |def| def.places.clone())
    }

    /// Only what is worn or carried now is written: a piece from a pack that is gone stays
    /// as it was as long as nothing takes its place.
    pub(super) fn save_tack(&self, tack: &Tack, data: &mut SavedData) {
        for (key, container) in [(WORN, &tack.worn), (LOAD, &tack.load)] {
            let mut slots = save_slots(&container.slots, self.rules.items());
            if let Some(SavedValue::Stacks(before)) = data.0.get(&engine(key)) {
                let lost =
                    |stack: &crate::save::SavedStack| self.rules.items().key(&stack.item).is_none();
                slots.resize(slots.len().max(before.len()), None);
                for (slot, before) in slots.iter_mut().zip(before) {
                    if slot.is_none() && before.as_ref().is_some_and(lost) {
                        slot.clone_from(before);
                    }
                }
            }
            match slots.iter().any(Option::is_some) {
                true => data.0.insert(engine(key), SavedValue::Stacks(slots)),
                false => data.0.remove(&engine(key)),
            };
        }
    }

    pub(super) fn tack_from(&self, data: &SavedData) -> Tack {
        let slots = |key| match data.0.get(&engine(key)) {
            Some(SavedValue::Stacks(slots)) => load_slots(slots, self.rules.items()),
            _ => Container::default(),
        };
        Tack {
            worn: slots(WORN),
            load: slots(LOAD),
        }
    }
}

//! Signs: the server opens one for writing (when placed, then on a right click), and
//! takes only the text of the sign it opened, cleaned. What blocks show of their
//! contents is told to the clients here too.

use super::Game;
use super::containers::BlockEntity;
use crate::loader::ColumnLoader;
use strata_core::content::BlockId;
use strata_core::coords::{BlockPos, ColumnPos};
use strata_core::sign_text::SignText;
use strata_protocol::{BlockDisplay, ServerMessage};

impl Game {
    /// Right click on a sign within reach. In adventure mode, only the signs one may
    /// break are written on.
    pub(super) fn open_sign(&mut self, loader: &ColumnLoader, pos: BlockPos) {
        let allowed = loader.block(pos).is_some_and(|block| self.may_break(block));
        if allowed && self.take_action() {
            self.write_on(pos);
        }
    }

    /// A sign just put down is written on at once.
    pub(super) fn write_new_sign(&mut self, pos: BlockPos, block: BlockId) {
        if self
            .rules
            .form(block)
            .is_some_and(|form| form.sign().is_some())
        {
            self.write_on(pos);
        }
    }

    fn write_on(&mut self, pos: BlockPos) {
        if let Some(control) = self.ecs.controls.get_mut(self.player) {
            control.writing = Some(pos);
        }
        let text = (self.block_entities.get(&pos))
            .and_then(|entity| SignText::read_from(&entity.data))
            .unwrap_or_default();
        self.messages.push(ServerMessage::SignOpened { pos, text });
    }

    /// The text a client sends: only for the sign opened for it, still there and within
    /// reach.
    pub fn write_sign(&mut self, loader: &ColumnLoader, pos: BlockPos, text: &SignText) {
        let opened = (self.ecs.controls.get_mut(self.player)).and_then(|c| c.writing.take());
        let sign = (loader.block(pos).and_then(|block| self.rules.form(block)))
            .is_some_and(|form| form.sign().is_some());
        let interacts = self.mode().interacts() && !self.is_dead();
        if opened != Some(pos) || !sign || !interacts || !self.in_reach(pos) {
            return;
        }
        let text = text.cleaned();
        if text.is_blank() {
            self.block_entities.remove(&pos);
        } else {
            text.write_to(&mut self.block_entities.entry(pos).or_default().data);
            self.progress(strata_core::advancement::Event::Furnished(
                strata_core::advancement::Furnishing::WriteSign,
            ));
        }
        self.show(loader, pos);
    }

    /// Tells the clients what the block at `pos` shows now.
    pub(super) fn show(&mut self, loader: &ColumnLoader, pos: BlockPos) {
        let display = self.display_at(loader, pos);
        self.messages
            .push(ServerMessage::BlockShows { pos, display });
    }

    fn display_at(&self, loader: &ColumnLoader, pos: BlockPos) -> Option<BlockDisplay> {
        let entity = self.block_entities.get(&pos)?;
        let form = self.rules.form(loader.block(pos)?)?;
        if form.sign().is_some() {
            return SignText::read_from(&entity.data).map(BlockDisplay::Sign);
        }
        (form.kind.places() > 0).then(|| {
            let slots = entity.container.slots.iter().take(form.kind.places());
            BlockDisplay::Items(slots.map(|s| s.as_ref().map(|s| s.item)).collect())
        })
    }

    /// What the blocks of a column just sent show.
    pub fn column_displays(&self, loader: &ColumnLoader, column: ColumnPos) -> Vec<ServerMessage> {
        (self.block_entities.keys())
            .filter(|pos| pos.column() == column)
            .filter_map(|&pos| {
                let display = Some(self.display_at(loader, pos)?);
                Some(ServerMessage::BlockShows { pos, display })
            })
            .collect()
    }

    /// Whether `block` still goes with `entity`, the text of a sign or the things on a
    /// shelf.
    pub(super) fn keeps_display(&self, entity: &BlockEntity, block: BlockId) -> bool {
        let Some(form) = self.rules.form(block) else {
            return false;
        };
        let places = form.kind.places();
        match form.sign() {
            Some(_) => SignText::read_from(&entity.data).is_some(),
            None => places > 0 && entity.container.len() == places,
        }
    }
}

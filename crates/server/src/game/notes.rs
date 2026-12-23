//! The player's journal of messages: notes read (right click) are copied into it, kept
//! in the order read; a note that marks a place (a scribbled map) adds it to the heading
//! strip. Lines may also be written straight into it (the starting camp's first pages).

use super::Game;
use crate::save::SavedPlace;
use strata_core::coords::BlockPos;
use strata_core::id::Identifier;
use strata_core::inventory::OFFHAND;
use strata_core::messages::{note_mark, note_message};
use strata_protocol::ServerMessage;

impl Game {
    /// The messages of the journal, in the order read.
    pub fn journal(&self) -> &[Identifier] {
        &self.journal
    }

    /// The journal as saved; its lines are sent to the client.
    pub fn restore_journal(&mut self, lines: Vec<Identifier>, marks: Vec<SavedPlace>) {
        self.journal = lines;
        self.marks = (marks.into_iter())
            .map(|place| {
                let [x, y, z] = place.pos;
                (Some(place.dimension), BlockPos::new(x, y, z))
            })
            .collect();
        self.landmarks_stale = true;
        self.send_journal(None);
    }

    /// The places marked by maps read, to save.
    pub fn saved_marks(&self) -> Vec<SavedPlace> {
        (self.marks.iter())
            .filter_map(|(dimension, pos)| {
                Some(SavedPlace {
                    dimension: dimension.clone()?,
                    pos: [pos.x, pos.y, pos.z],
                })
            })
            .collect()
    }

    /// The places marked in the player's dimension.
    pub(super) fn marks_here(&self) -> impl Iterator<Item = BlockPos> + '_ {
        (self.marks.iter())
            .filter(|(dimension, _)| *dimension == self.dimension)
            .map(|&(_, pos)| pos)
    }

    /// Writes lines into the journal (each once).
    pub fn write_journal(&mut self, lines: &[Identifier]) {
        let mut added = false;
        for line in lines {
            if !self.journal.contains(line) {
                self.journal.push(line.clone());
                added = true;
            }
        }
        if added {
            self.send_journal(None);
        }
    }

    /// The notes read, then the others when the world's history is all known (world
    /// option, creative); the save only keeps those read.
    pub(super) fn send_journal(&mut self, open: Option<Identifier>) {
        let mut lines = self.journal.clone();
        if !self.discovery().lore {
            let unread =
                (self.rules.messages.messages.keys()).filter(|id| !self.journal.contains(id));
            lines.extend(unread.cloned());
        }
        self.messages.push(ServerMessage::Journal { lines, open });
    }

    /// Reads the note in this player slot (the hand or the off hand).
    pub(super) fn read_note(&mut self, slot: u16) {
        let slot = usize::from(slot);
        if slot != self.selected() && slot != OFFHAND {
            return;
        }
        let Some(stack) = (self.ecs.inventories.get(self.player))
            .and_then(|inventory| inventory.slots.get(slot))
            .cloned()
        else {
            return;
        };
        let note = (self.rules.items().get(stack.item)).is_some_and(|item| item.utility.note);
        if !note {
            return;
        }
        let message = note_message(&stack.data).filter(|id| self.rules.messages.get(id).is_some());
        let Some(message) = message else {
            self.notice("note-blank");
            return;
        };
        if !self.journal.contains(&message) {
            self.journal.push(message.clone());
        }
        let marked = note_mark(&stack.data).is_some_and(|mark| {
            let [x, y, z] = mark.pos;
            let dimension = mark.dimension.or_else(|| self.dimension.clone());
            self.mark(dimension, BlockPos::new(x, y, z))
        });
        self.notice(if marked { "note-marked" } else { "note-read" });
        self.progress(strata_core::advancement::Event::ReadNote(&message));
        self.send_journal(Some(message));
    }

    /// Adds a place to the heading strip; `false` if it was already there.
    fn mark(&mut self, dimension: Option<Identifier>, pos: BlockPos) -> bool {
        let place = (dimension, pos);
        if self.marks.contains(&place) {
            return false;
        }
        self.marks.push(place);
        self.landmarks_stale = true;
        true
    }
}

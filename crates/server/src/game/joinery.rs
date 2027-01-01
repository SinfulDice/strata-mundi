//! Doors, trapdoors and gates: opened and closed by hand; the two halves of a door live
//! and go together, and two doors side by side open together.

use super::Game;
use crate::loader::{Bounded, ColumnLoader};
use glam::DVec3;
use strata_core::content::{BlockId, Face, Facing, Form, FormKind};
use strata_core::coords::BlockPos;
use strata_core::updates::BlockChange;

impl Game {
    /// Right click on a block whose form does something of its own; `None` for the
    /// others.
    pub(super) fn use_form(
        &mut self,
        loader: &mut ColumnLoader,
        pos: BlockPos,
        at: [u8; 3],
    ) -> Option<Vec<BlockChange>> {
        let form = self.rules.form(loader.block(pos)?)?;
        if !form.kind.is_used() {
            return None;
        }
        if !self.in_reach(pos) {
            return Some(Vec::new());
        }
        match form.kind {
            FormKind::Sign => self.open_sign(loader, pos),
            FormKind::Chair => self.sit_down(loader, pos),
            FormKind::Shelf | FormKind::Pot => self.use_shelf(loader, pos, form, at),
            FormKind::Painting(..) => return Some(self.change_painting(loader, pos, form)),
            _ => return Some(self.toggle(loader, pos, form)),
        }
        Some(Vec::new())
    }

    /// Opens or closes it, with its other half and the door it pairs with; nothing moves
    /// if a leaf would close on someone.
    fn toggle(&mut self, loader: &mut ColumnLoader, pos: BlockPos, form: Form) -> Vec<BlockChange> {
        let ahead = Facing::front_toward_viewer(self.look()[0]).opposite();
        let mut changes = Vec::new();
        let moves = self.leaves(loader, (pos, form), ahead);
        if moves.is_empty() || !self.take_action() {
            return changes;
        }
        for (at, block) in moves {
            self.set_block(loader, at, block, &mut changes);
        }
        self.block_noise(strata_core::mind::Noise::Door, pos);
        changes
    }

    /// A creature at `feet` opens the door or gate at `pos`, by the rules of a player.
    pub(super) fn mob_opens(
        &mut self,
        loader: &mut ColumnLoader,
        pos: BlockPos,
        feet: DVec3,
        changes: &mut Vec<BlockChange>,
    ) {
        let form = loader.block(pos).and_then(|block| self.rules.form(block));
        let Some(form) = form.filter(|form| !form.is_open()) else {
            return;
        };
        let way = DVec3::new(f64::from(pos.x) + 0.5, 0.0, f64::from(pos.z) + 0.5) - feet;
        let ahead = Facing::front_toward_viewer(way.x.atan2(-way.z) as f32).opposite();
        for (at, block) in self.leaves(loader, (pos, form), ahead) {
            self.set_block(loader, at, block, changes);
        }
    }

    /// The blocks that turn when the door at `pos` does; none if one would close on
    /// someone.
    fn leaves(
        &self,
        loader: &ColumnLoader,
        (pos, form): (BlockPos, Form),
        ahead: Face,
    ) -> Vec<(BlockPos, BlockId)> {
        let mut moves: Vec<(BlockPos, BlockId)> = Vec::new();
        for (leaf, form) in [(pos, form)]
            .into_iter()
            .chain(self.pair(loader, pos, form))
        {
            if form.is_open() != self.is_open_at(loader, pos) {
                continue;
            }
            for (at, form) in [(leaf, form)]
                .into_iter()
                .chain(self.half(loader, leaf, form))
            {
                moves.extend(form.toggled(ahead).map(|block| (at, block)));
            }
        }
        let caught = |&(at, block): &(BlockPos, BlockId)| {
            let before = loader.block(at);
            self.blocks_a_player(at, block) && !before.is_some_and(|b| self.blocks_a_player(at, b))
        };
        if moves.iter().any(caught) {
            moves.clear();
        }
        moves
    }

    fn is_open_at(&self, loader: &ColumnLoader, pos: BlockPos) -> bool {
        (loader.block(pos).and_then(|block| self.rules.form(block))).is_some_and(Form::is_open)
    }

    /// Where a door or a gate stands, told by any of its blocks.
    pub(super) fn foot_of(&self, loader: &ColumnLoader, pos: BlockPos) -> BlockPos {
        let form = loader.block(pos).and_then(|block| self.rules.form(block));
        match form.and_then(Form::other_half) {
            Some((Face::Down, _)) => pos.neighbour(Face::Down),
            _ => pos,
        }
    }

    /// The other half of the door at `pos`, if it is there.
    fn half(&self, loader: &ColumnLoader, pos: BlockPos, form: Form) -> Option<(BlockPos, Form)> {
        let (side, _) = form.other_half()?;
        let at = pos.neighbour(side);
        let other = self.rules.form(loader.block(at)?)?;
        is_whole(form, other).then_some((at, other))
    }

    /// The door beside `pos` that opens with it, like a shutter.
    fn pair(&self, loader: &ColumnLoader, pos: BlockPos, form: Form) -> Option<(BlockPos, Form)> {
        let door = form.door()?;
        let at = pos.neighbour(door.hinge().opposite());
        let other = self.rules.form(loader.block(at)?)?;
        (other.first == form.first && door.pairs_with(other.door()?)).then_some((at, other))
    }

    /// A door half gone takes the other with it, without loot: the half broken (or the
    /// one that lost the floor) gives the door back.
    pub(super) fn settle_doors(
        &mut self,
        loader: &mut ColumnLoader,
        from: usize,
        changes: &mut Vec<BlockChange>,
    ) {
        let mut orphans = Vec::new();
        for &(pos, _) in &changes[from..] {
            let there = loader.block(pos).and_then(|block| self.rules.form(block));
            for side in [Face::Up, Face::Down] {
                let near = pos.neighbour(side);
                let form = loader.block(near).and_then(|block| self.rules.form(block));
                let toward = form.and_then(Form::other_half).map(|(side, _)| side);
                let paired = form.zip(there).is_some_and(|(a, b)| is_whole(a, b));
                if toward == Some(side.opposite()) && !paired {
                    orphans.push(near);
                }
            }
        }
        let border = self.border;
        for pos in orphans {
            let mut world = Bounded { loader, border };
            self.updates
                .set_block(&mut world, pos, BlockId::AIR, changes);
        }
    }
}

/// Two halves of one door, one above the other.
pub(super) fn is_whole(form: Form, other: Form) -> bool {
    form.first == other.first
        && (form.door().zip(other.door())).is_some_and(|(a, b)| a.upper != b.upper)
}

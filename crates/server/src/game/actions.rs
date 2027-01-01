//! Clicks in the world: run at once when the rate limit allows, otherwise queued and run
//! one per allowed tick, so no click is lost. A click also waits for the inputs the
//! client sent before it: the world changes at the same point of the movement on both
//! sides, so breaking the block underfoot falls the same way. Every click is answered
//! with `ActionDone`, in the order of the clicks; a refused one first gets the actual
//! state of the cells it aimed at (those the player sees), so the client can undo its
//! prediction.

use super::{ACTION_TICKS, Game};
use crate::ecs::Queued;
use crate::loader::ColumnLoader;
use strata_core::content::Face;
use strata_core::coords::BlockPos;
use strata_core::raycast::RayHit;
use strata_core::survival::Act;
use strata_core::updates::BlockChange;
use strata_protocol::{ActionId, MAX_PENDING_ACTIONS, ServerMessage, WorldAction, in_view_disc};

/// Refused clicks wait too (to keep the answers in order), up to this many entries.
const MAX_QUEUE: usize = 2 * MAX_PENDING_ACTIONS;

impl Game {
    /// Runs the click now if nothing waits (no click, no input received before it) and
    /// the rate limit allows, queues it otherwise. The answer (`ActionDone`) goes with the
    /// game messages.
    pub fn request_action(
        &mut self,
        loader: &mut ColumnLoader,
        id: ActionId,
        action: WorldAction,
    ) -> Vec<BlockChange> {
        let ready = self.action_ready() || !rate_limited(action);
        let Some(control) = self.ecs.controls.get_mut(self.player) else {
            return Vec::new();
        };
        let after_input = control.pending.back().map(|&(sequence, _)| sequence);
        if ready && control.actions.is_empty() && after_input.is_none() {
            return self.run_action(loader, id, action);
        }
        let queue = &mut control.actions;
        let waiting = queue.iter().filter(|q| !q.refused).count();
        if queue.len() < MAX_QUEUE {
            queue.push_back(Queued {
                id,
                action,
                refused: waiting >= MAX_PENDING_ACTIONS,
                after_input,
            });
        } else {
            // Only a client ignoring `MAX_PENDING_ACTIONS` gets here: answered out of turn.
            self.answer(loader, id, action, &[]);
        }
        Vec::new()
    }

    /// Answers the waiting clicks in order, each once the inputs before it are applied:
    /// refusals at once (they take no turn), runs while the rate limit allows.
    pub(super) fn run_queued_actions(&mut self, loader: &mut ColumnLoader) -> Vec<BlockChange> {
        let mut changes = Vec::new();
        loop {
            let ready = self.action_ready();
            let Some(control) = self.ecs.controls.get_mut(self.player) else {
                break;
            };
            let last_applied = control.last_sequence;
            let Some(next) = control.actions.front().copied() else {
                break;
            };
            let turn = next.refused || ready || !rate_limited(next.action);
            if !turn || !next.inputs_done(last_applied) {
                break;
            }
            control.actions.pop_front();
            if next.refused {
                self.answer(loader, next.id, next.action, &[]);
            } else {
                changes.extend(self.run_action(loader, next.id, next.action));
            }
        }
        changes
    }

    fn run_action(
        &mut self,
        loader: &mut ColumnLoader,
        id: ActionId,
        action: WorldAction,
    ) -> Vec<BlockChange> {
        if self.is_dead() || !self.mode_allows(action) || self.hands_fail(action) {
            self.answer(loader, id, action, &[]);
            return Vec::new();
        }
        if !matches!(
            action,
            WorldAction::UseBlock { .. }
                | WorldAction::StopBreak
                | WorldAction::StopUse
                | WorldAction::CancelUse
        ) {
            self.wake_up();
        }
        self.lower_bow_for(action);
        let changes = match action {
            WorldAction::StartBreak { pos, face } => {
                self.start_break(loader, pos, face);
                Vec::new()
            }
            WorldAction::StopBreak => {
                self.stop_break();
                Vec::new()
            }
            WorldAction::Break { pos } => self.break_block(loader, pos),
            WorldAction::Place {
                against,
                face,
                at,
                block,
            } => {
                let hit = RayHit {
                    block: against,
                    face,
                    at,
                };
                self.place_block(loader, hit, block)
            }
            WorldAction::Use {
                item,
                against,
                face,
            } => self.use_item(loader, item, against, face),
            WorldAction::UseBlock { pos, at } => self.use_block(loader, pos, at),
            WorldAction::StartUse { item, slot } => {
                self.start_use(item, slot);
                Vec::new()
            }
            WorldAction::StopUse => {
                self.release_use();
                Vec::new()
            }
            WorldAction::CancelUse => {
                self.stop_use();
                Vec::new()
            }
            WorldAction::Fill { item, pos } => {
                self.fill_held(loader, item, pos);
                Vec::new()
            }
            WorldAction::Drink { pos } => {
                self.drink_at(loader, pos);
                Vec::new()
            }
            WorldAction::Interact(entity) => {
                self.interact_entity(loader, entity);
                Vec::new()
            }
            WorldAction::Attack(entity) => {
                self.attack_entity(loader, entity);
                Vec::new()
            }
        };
        self.answer(loader, id, action, &changes);
        changes
    }

    /// An effect keeps the player from doing this; letting go is always possible.
    fn hands_fail(&self, action: WorldAction) -> bool {
        let act = match action {
            WorldAction::StopBreak | WorldAction::StopUse | WorldAction::CancelUse => return false,
            WorldAction::Attack(_) => Act::Strike,
            _ => Act::Use,
        };
        self.is_barred(self.player, act)
    }

    /// Whether the rate limit lets the player act this tick.
    fn action_ready(&self) -> bool {
        let tick = self.tick;
        self.ecs
            .controls
            .get(self.player)
            .is_some_and(|c| c.last_action.is_none_or(|last| tick >= last + ACTION_TICKS))
    }

    /// A refused action (nothing changed) sends the actual state of the aimed cells the
    /// player sees, which the client may have predicted otherwise; then the action is
    /// acknowledged.
    fn answer(
        &mut self,
        loader: &ColumnLoader,
        id: ActionId,
        action: WorldAction,
        changes: &[BlockChange],
    ) {
        if changes.is_empty() {
            for pos in aimed_cells(action) {
                if let (true, Some(block)) = (self.sees(pos), loader.block(pos)) {
                    self.messages
                        .push(ServerMessage::BlockChanged { pos, block });
                }
            }
        }
        self.messages.push(ServerMessage::ActionDone(id));
    }

    /// Whether the column of `pos` lies in the player's view disc (what their client has).
    fn sees(&self, pos: BlockPos) -> bool {
        self.player_body().is_some_and(|body| {
            let column = pos.column();
            let (x, z) = (
                body.position.x.floor() as i32,
                body.position.z.floor() as i32,
            );
            let player = BlockPos::new(x, 0, z).column();
            in_view_disc(column.x - player.x, column.z - player.z, self.view_distance)
        })
    }
}

/// Starting and stopping a break change nothing: they never wait for the rate limit
/// (but still for the clicks before them, to keep their order).
fn rate_limited(action: WorldAction) -> bool {
    !matches!(
        action,
        WorldAction::StartBreak { .. }
            | WorldAction::StopBreak
            | WorldAction::StartUse { .. }
            | WorldAction::StopUse
            | WorldAction::CancelUse
    )
}

/// Every cell the action may have changed, as the client could predict it.
fn aimed_cells(action: WorldAction) -> Vec<BlockPos> {
    let (against, face): (BlockPos, Option<Face>) = match action {
        WorldAction::Break { pos } | WorldAction::UseBlock { pos, .. } => (pos, None),
        WorldAction::Place { against, face, .. } | WorldAction::Use { against, face, .. } => {
            (against, Some(face))
        }
        WorldAction::Interact(_)
        | WorldAction::Attack(_)
        | WorldAction::StartBreak { .. }
        | WorldAction::StopBreak
        | WorldAction::StartUse { .. }
        | WorldAction::StopUse
        | WorldAction::CancelUse
        | WorldAction::Fill { .. }
        | WorldAction::Drink { .. } => {
            return Vec::new();
        }
    };
    let mut cells = vec![against];
    cells.extend(face.map(|face| against.neighbour(face)));
    cells
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests;

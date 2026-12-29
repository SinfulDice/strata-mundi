//! The wheel of orders for the companions: six around a middle that says to whom. Held
//! open and let go on an order, it gives it; tapped, it stays open until one is chosen.
//! The mouse and the sticks point from the middle, so the exact place does not matter.

use super::Screens;
use super::menu::{Effect, Menu, Shared, UiAction};
use crate::companions::{lines, names};
use crate::gameplay::Gameplay;
use crate::input::{Action, InputDevice, InputState};
use crate::ui::{Hit, Rect, ScreenModel};
use glam::Vec2;
use strata_core::companion::Order;
use strata_core::content::{Content, EntityTypeId};
use strata_protocol::commands::Feedback;
use strata_protocol::{
    CompanionKey, CompanionRequest, CompanionView, CompanionsView, NetEntity, Whereabouts,
};

/// The buttons, clockwise from the top; the last sends one home or calls it.
const SECTORS: [(&str, Option<Order>); 6] = [
    ("follow", Some(Order::Follow)),
    ("attack", Some(Order::Attack)),
    ("defend", Some(Order::Defend)),
    ("stay", Some(Order::Stay)),
    ("stand_back", Some(Order::StandBack)),
    ("home", None),
];
/// Interface pixels from the middle, and share of a stick, from which one points.
const POINTS_FROM: f32 = 24.0;
const STICK_FROM: f32 = 0.5;

#[derive(Debug, Default)]
pub struct OrdersState {
    view: CompanionsView,
    /// One of them, or all that go along.
    whom: Option<CompanionKey>,
    /// Who the player looked at, for `Attack`.
    target: Option<(NetEntity, EntityTypeId)>,
    /// The key that opened it is still down.
    held: bool,
    pointed: bool,
    /// With a gamepad in hand: its buttons are named.
    pad: bool,
}

impl OrdersState {
    fn new(view: CompanionsView, target: Option<(NetEntity, EntityTypeId)>) -> Self {
        Self {
            view,
            target,
            held: true,
            ..Self::default()
        }
    }

    fn chosen(&self) -> Option<&CompanionView> {
        let whom = self.whom?;
        self.view.list.iter().find(|one| one.key == whom)
    }

    /// The list changed: who is no longer there is no longer spoken to.
    fn follow(&mut self, view: &CompanionsView) {
        if self.view != *view {
            self.view = view.clone();
        }
        self.whom = self.chosen().map(|one| one.key);
    }

    /// The next to speak to: all, then each in turn.
    fn turn(&mut self, steps: i32) {
        let count = self.view.list.len() as i32 + 1;
        let place = |one: &CompanionView| Some(one.key) == self.whom;
        let now = (self.view.list.iter().position(place)).map_or(0, |index| index as i32 + 1);
        let next = (now + steps).rem_euclid(count) as usize;
        self.whom = (next.checked_sub(1)).and_then(|index| Some(self.view.list.get(index)?.key));
    }

    fn request(&self, sector: usize) -> Option<CompanionRequest> {
        let (_, order) = SECTORS.get(sector)?;
        let Some(order) = *order else {
            return Some(match self.chosen() {
                None => CompanionRequest::Whistle,
                Some(one) if one.whereabouts == Whereabouts::Here => {
                    CompanionRequest::PutAway(one.key)
                }
                Some(one) => CompanionRequest::Call(one.key),
            });
        };
        Some(CompanionRequest::Order {
            whom: self.whom,
            order,
            target: self.target.map(|(id, _)| id),
        })
    }
}

/// The sector pointed at from the middle, y up.
fn sector_of(way: Vec2) -> usize {
    let turn = way.x.atan2(way.y) / std::f32::consts::TAU;
    let sector = (turn * SECTORS.len() as f32).round() as i32;
    sector.rem_euclid(SECTORS.len() as i32) as usize
}

impl Screens {
    /// Opens the wheel, or says how one gets companions.
    pub(super) fn open_orders(&mut self, game: &mut Gameplay) {
        if game.companions.list.is_empty() {
            let notice = Feedback::ok("companion-none-yet", &[]);
            return game.vitals.notice(notice);
        }
        let state = OrdersState::new(game.companions.clone(), game.far_target());
        (self.effects).push(Effect::Push(Menu::Orders(state)));
    }

    /// Whether the wheel is open and dealt with this input.
    pub(super) fn handle_orders(
        &mut self,
        input: &InputState,
        game: Option<&mut Gameplay>,
        content: &Content,
    ) -> bool {
        let way = self.pointed_way(input);
        if way.is_none() {
            self.follow_mouse(input, self.cursor(input));
        }
        let pad = self.device == InputDevice::Gamepad;
        let Some(Menu::Orders(state)) = self.stack.last_mut() else {
            return false;
        };
        if let Some(game) = game {
            state.follow(&game.companions);
        }
        let turn = i32::from(input.just_pressed(Action::HotbarNext))
            - i32::from(input.just_pressed(Action::HotbarPrevious))
            - input.scroll_steps();
        state.turn(turn);
        let pointed = way.map(sector_of);
        state.pad = pad;
        state.pointed |= pointed.is_some();
        let let_go = state.held && !input.is_held(Action::Orders);
        state.held &= !let_go;
        let release = let_go && state.pointed;
        let again = input.just_pressed(Action::Orders) && !state.held && !pad;
        if let Some(sector) = pointed {
            self.focus = self.hit_of(SECTORS[sector].0);
        }
        if input.just_pressed(Action::MenuBack) || again {
            self.effects.push(Effect::Pop);
            return true;
        }
        self.navigate_or_scroll(input, None, content, true);
        let clicked = input.just_pressed(Action::Attack);
        let by_number = Action::HOTBAR
            .into_iter()
            .take(SECTORS.len())
            .position(|action| input.just_pressed(action));
        let hit = match by_number {
            Some(sector) => self.hit_of(SECTORS[sector].0),
            None => (self.focus.clone())
                .filter(|_| release || clicked || input.just_pressed(Action::MenuConfirm)),
        };
        if let Some(hit) = hit {
            self.with_model(None, content, |m| m.activate(&hit.id, hit.index));
        }
        true
    }

    fn hit_of(&self, id: &str) -> Option<Hit> {
        self.hits.iter().find(|hit| hit.id == id).cloned()
    }

    /// Where the mouse or a stick points from the middle of the screen, unless the mouse
    /// is over the middle itself.
    fn pointed_way(&self, input: &InputState) -> Option<Vec2> {
        let sticks = [input.look_stick(), input.move_stick()];
        if let Some(stick) = sticks.into_iter().find(|s| s.length() > STICK_FROM) {
            return Some(stick);
        }
        let (x, y) = self.cursor(input).filter(|_| input.cursor_moved())?;
        let over = self.hit_at(x, y);
        if over.is_some_and(|hit| matches!(hit.id.as_str(), "previous" | "next")) {
            return None;
        }
        let window: Rect = self.window?;
        let (cx, cy) = window.center();
        let way = Vec2::new((x - cx) as f32, (cy - y) as f32);
        (way.length() > POINTS_FROM).then_some(way)
    }

    /// For a capture: the HUD, under the wheel or not.
    pub(crate) fn show_companions(&mut self, game: &Gameplay, wheel: bool) {
        let mut state = OrdersState::new(game.companions.clone(), None);
        state.turn(1);
        self.stack = (wheel.then_some(Menu::Orders(state))).into_iter().collect();
        self.in_world = true;
    }
}

pub struct OrdersModel<'a> {
    pub state: &'a mut OrdersState,
    pub shared: Shared<'a>,
}

impl OrdersModel<'_> {
    fn whom(&self) -> String {
        let language = &self.shared.settings.interface.language;
        let place = |one: &CompanionView| Some(one.key) == self.state.whom;
        let one = self.state.view.list.iter().position(place);
        let name =
            one.and_then(|index| names(&self.state.view, self.shared.content, language).nth(index));
        name.unwrap_or_else(|| {
            let going = self.state.view.list.iter().filter(|one| one.is_active());
            let args = [
                ("count", going.count().to_string()),
                ("limit", self.state.view.limit.to_string()),
            ];
            self.shared.tr_with("orders-all", &args)
        })
    }

    fn detail(&self) -> String {
        let Some(one) = self.state.chosen() else {
            return String::new();
        };
        let args = [
            ("role", self.shared.tr(&format!("role-{}", one.role.name()))),
            ("doing", self.shared.tr(&lines::doing(one))),
            ("health", one.health.to_string()),
        ];
        self.shared.tr_with("orders-detail", &args)
    }
}

impl ScreenModel for OrdersModel<'_> {
    fn text(&self, id: &str) -> Option<String> {
        match id {
            "whom" => Some(self.whom()),
            "detail" => Some(self.detail()),
            "target" => {
                let (_, kind) = self.state.target?;
                let species = self.shared.content.entities.identifier(kind)?;
                let name = self.shared.tr(&species.translation_key("entity"));
                Some(self.shared.tr_with("orders-target", &[("species", name)]))
            }
            "help" if self.state.pad => Some(self.shared.tr("orders-help-pad")),
            "help" => Some(self.shared.tr("orders-help-keys")),
            "home" => Some(self.shared.tr(match self.state.chosen() {
                None => "orders-call-all",
                Some(one) if one.whereabouts == Whereabouts::Here => "orders-put-away",
                Some(_) => "orders-call",
            })),
            _ => None,
        }
    }

    fn activate(&mut self, id: &str, _: usize) {
        match id {
            "previous" => self.state.turn(-1),
            "next" => self.state.turn(1),
            _ => {
                let sector = SECTORS.iter().position(|(name, _)| *name == id);
                let Some(request) = sector.and_then(|sector| self.state.request(sector)) else {
                    return;
                };
                let ask = Effect::Action(UiAction::Companions(request));
                self.shared.effects.extend([ask, Effect::Pop]);
            }
        }
    }
}

#[cfg(test)]
#[path = "orders_tests.rs"]
mod tests;

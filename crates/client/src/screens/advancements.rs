//! The progress tree: one tab per tab of the packs that has advancements, the tree
//! drawn by generations from left to right, the selected advancement described below.
//! The view follows the focus (arrows, gamepad), the wheel pans it, three zoom levels.
//! In creative everything shows and nothing is made.

use super::menu::{Effect, Shared};
use crate::ui::{NodeState, ScreenModel, TreeNode, TreeView};
use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::rc::Rc;
use strata_core::advancement::{AdvancementId, Advancements, TreeLayout};
use strata_core::content::ItemId;
use strata_protocol::ProgressView;

/// Room kept around the focused node.
const MARGIN: i32 = 6;
/// Per zoom level: pixels between columns and rows, and the node size.
const ZOOMS: [((u32, u32), u32); 3] = [((14, 12), 8), ((28, 24), 20), ((36, 28), 20)];
const DEFAULT_ZOOM: usize = 1;

#[derive(Debug)]
pub struct AdvancementsState {
    pub tab: usize,
    pub zoom: usize,
    /// Chosen with a click or confirm; the focused node wins while there is one.
    pub selected: Option<AdvancementId>,
    /// The panning, moved by the wheel and to keep the focused node in sight.
    pan: Cell<(i32, i32)>,
    /// What is made and the layout, worked out once per tab and progress.
    cache: RefCell<Option<Rc<Shown>>>,
}

/// The progress as the screen shows it.
#[derive(Debug)]
struct Shown {
    /// Tab, creative, number made: what made gives only grows, so this tells a change.
    key: (usize, bool, usize),
    done: BTreeSet<AdvancementId>,
    layout: TreeLayout,
}

impl Default for AdvancementsState {
    fn default() -> Self {
        Self {
            tab: 0,
            zoom: DEFAULT_ZOOM,
            selected: None,
            pan: Cell::new((MARGIN, MARGIN)),
            cache: RefCell::default(),
        }
    }
}

pub struct AdvancementsModel<'a> {
    pub state: &'a mut AdvancementsState,
    /// The player's progress and whether they are in creative.
    pub progress: Option<(&'a ProgressView, bool)>,
    pub shared: Shared<'a>,
}

impl AdvancementsModel<'_> {
    fn advancements(&self) -> &Advancements {
        &self.shared.content.advancements
    }

    fn creative(&self) -> bool {
        self.progress.is_some_and(|(_, creative)| creative)
    }

    fn shown(&self) -> Rc<Shown> {
        let made = self.progress.map_or(0, |(view, _)| view.done.len());
        let key = (self.state.tab, self.creative(), made);
        let mut cache = self.state.cache.borrow_mut();
        if let Some(shown) = cache.as_ref().filter(|shown| shown.key == key) {
            return Rc::clone(shown);
        }
        let done = self.done();
        let shown = Rc::new(Shown {
            key,
            layout: self.layout(&done),
            done,
        });
        *cache = Some(Rc::clone(&shown));
        shown
    }

    fn done(&self) -> BTreeSet<AdvancementId> {
        let Some((view, false)) = self.progress else {
            return BTreeSet::new();
        };
        let advancements = self.advancements();
        view.done
            .iter()
            .filter_map(|id| advancements.key(id))
            .collect()
    }

    fn layout(&self, done: &BTreeSet<AdvancementId>) -> TreeLayout {
        let advancements = self.advancements();
        let Some(tab) = advancements.tabs.get(self.state.tab) else {
            return TreeLayout::default();
        };
        let all = self.creative();
        advancements.layout(&tab.id, |a| all || advancements.visible(a, done))
    }

    fn node_state(&self, advancement: AdvancementId, done: &BTreeSet<AdvancementId>) -> NodeState {
        let parent = self.advancements().get(advancement).and_then(|a| a.parent);
        if done.contains(&advancement) {
            NodeState::Done
        } else if parent.is_none_or(|p| done.contains(&p)) || self.creative() {
            NodeState::Open
        } else {
            NodeState::Locked
        }
    }

    fn zoom(&self) -> ((u32, u32), u32) {
        ZOOMS[self.state.zoom.min(ZOOMS.len() - 1)]
    }

    /// The node the focus is on, else the one chosen last.
    fn shown_advancement(&self) -> Option<AdvancementId> {
        let focused = self.shared.focus.as_ref().filter(|(id, _)| id == "tree");
        let from_focus = focused
            .and_then(|&(_, index)| self.shown().layout.nodes.get(index).map(|n| n.advancement));
        from_focus.or(self.state.selected)
    }

    /// Pans so that `index` is in sight in a window of `view` pixels, and never past the
    /// tree's edges.
    fn follow(&self, layout: &TreeLayout, index: Option<usize>, view: (u32, u32)) -> (i32, i32) {
        let view = (view.0 as i32, view.1 as i32);
        let ((step_x, step_y), size) = self.zoom();
        let (step_x, step_y, size) = (step_x as i32, step_y as i32, size as i32);
        let (mut x, mut y) = self.state.pan.get();
        if let Some(node) = index.and_then(|i| layout.nodes.get(i)) {
            let (nx, ny) = (
                i32::from(node.column) * step_x,
                i32::from(node.row) * step_y,
            );
            x = x.clamp(MARGIN - nx, view.0 - MARGIN - size - nx);
            y = y.clamp(MARGIN - ny, view.1 - MARGIN - size - ny);
        }
        let width = i32::from(layout.columns.max(1) - 1) * step_x + size;
        let height = i32::from(layout.rows.max(1) - 1) * step_y + size;
        let x = x.clamp((view.0 - MARGIN - width).min(MARGIN), MARGIN);
        let y = y.clamp((view.1 - MARGIN - height).min(MARGIN), MARGIN);
        self.state.pan.set((x, y));
        (x, y)
    }

    fn status(&self, advancement: AdvancementId) -> String {
        let done = &self.shown().done;
        let Some(entry) = self.advancements().get(advancement) else {
            return String::new();
        };
        let state = self.node_state(advancement, done);
        let met = (self.progress.into_iter())
            .flat_map(|(view, _)| view.met.iter())
            .find(|(id, _)| *id == entry.id)
            .map_or(0, |&(_, met)| met);
        match state {
            NodeState::Done => self.shared.tr("ui-advancements-done"),
            NodeState::Open if met > 0 && !entry.any => self.shared.tr_with(
                "ui-advancements-met",
                &[
                    ("met", met.to_string()),
                    ("total", entry.criteria.len().to_string()),
                ],
            ),
            NodeState::Open => self.shared.tr("ui-advancements-open"),
            NodeState::Locked => {
                let parent = (entry.parent)
                    .and_then(|p| self.advancements().get(p))
                    .map(|p| self.shared.tr(&p.title_key()))
                    .unwrap_or_default();
                self.shared
                    .tr_with("ui-advancements-locked", &[("parent", parent)])
            }
        }
    }

    fn reward_text(&self, advancement: AdvancementId) -> Option<String> {
        let reward = &self.advancements().get(advancement)?.reward;
        if reward.is_empty() {
            return None;
        }
        let content = self.shared.content;
        let language = &self.shared.settings.interface.language;
        let items = (reward.items.iter()).map(|&(item, count)| {
            let name = content.item_name(item, language);
            self.shared.tr_with(
                "ui-advancements-reward-item",
                &[("count", count.to_string()), ("item", name)],
            )
        });
        let experience = (reward.experience > 0).then(|| {
            self.shared.tr_with(
                "ui-advancements-reward-xp",
                &[("points", reward.experience.to_string())],
            )
        });
        // Several are only counted, the line is short: the notice of the reward and the
        // journal name them.
        let recipes = match reward.recipes.as_slice() {
            [] => None,
            [only] => (content.recipes.get(*only)).map(|r| content.item_name(r.result, language)),
            more => Some(self.shared.tr_with(
                "ui-advancements-reward-recipes",
                &[("count", more.len().to_string())],
            )),
        };
        let what = (items.chain(experience).chain(recipes)).reduce(|first, next| {
            self.shared
                .tr_with("ui-advancements-list", &[("first", first), ("next", next)])
        })?;
        Some(
            self.shared
                .tr_with("ui-advancements-reward", &[("what", what)]),
        )
    }

    fn note(&self) -> String {
        match self.progress {
            Some((_, true)) => self.shared.tr("ui-advancements-creative"),
            Some((view, false)) if !view.recording => self.shared.tr("ui-advancements-off"),
            Some((view, false)) => self.shared.tr_with(
                "ui-advancements-count",
                &[
                    ("done", view.done.len().to_string()),
                    ("total", self.advancements().list.len().to_string()),
                ],
            ),
            None => String::new(),
        }
    }
}

impl ScreenModel for AdvancementsModel<'_> {
    fn tabs(&self, _: &str) -> Vec<String> {
        (self.advancements().tabs.iter())
            .map(|tab| self.shared.tr(&tab.title_key()))
            .collect()
    }

    fn selected(&self, id: &str) -> Option<usize> {
        (id == "tabs").then_some(self.state.tab)
    }

    fn tree(&self, id: &str, view: (u32, u32)) -> Option<TreeView> {
        if id != "tree" {
            return None;
        }
        let shown = self.shown();
        let (done, layout) = (&shown.done, &shown.layout);
        let advancements = self.advancements();
        let nodes: Vec<TreeNode> = (layout.nodes.iter())
            .filter_map(|place| {
                Some(TreeNode {
                    column: place.column,
                    row: place.row,
                    item: advancements.get(place.advancement)?.icon,
                    state: self.node_state(place.advancement, done),
                })
            })
            .collect();
        let index_of = |a: AdvancementId| layout.nodes.iter().position(|n| n.advancement == a);
        let links = (layout.nodes.iter().enumerate())
            .filter_map(|(child, place)| {
                let parent = advancements.get(place.advancement)?.parent?;
                Some((index_of(parent)?, child))
            })
            .collect();
        let focused = (self.shared.focus.as_ref())
            .filter(|(id, _)| id == "tree")
            .map(|&(_, index)| index)
            .or_else(|| self.state.selected.and_then(index_of));
        let (step, size) = self.zoom();
        Some(TreeView {
            nodes,
            links,
            step,
            size,
            offset: self.follow(layout, focused, view),
        })
    }

    fn items(&self, id: &str) -> Vec<Option<ItemId>> {
        match id {
            "detail_icon" => {
                let shown = self.shown_advancement();
                vec![
                    shown
                        .and_then(|a| self.advancements().get(a))
                        .map(|a| a.icon),
                ]
            }
            _ => Vec::new(),
        }
    }

    fn text(&self, id: &str) -> Option<String> {
        let shown = self
            .shown_advancement()
            .and_then(|a| Some((a, self.advancements().get(a)?)));
        match (id, shown) {
            ("note", _) => Some(self.note()),
            ("detail_title", Some((_, entry))) => Some(self.shared.tr(&entry.title_key())),
            ("detail_hint", Some((_, entry))) => Some(self.shared.tr(&entry.hint_key())),
            ("detail_status", Some((advancement, _))) => Some(self.status(advancement)),
            ("detail_reward", Some((advancement, _))) => {
                Some(self.reward_text(advancement).unwrap_or_default())
            }
            ("detail_title", None) => Some(self.shared.tr("ui-advancements-pick")),
            ("detail_hint" | "detail_status" | "detail_reward", None) => Some(String::new()),
            _ => None,
        }
    }

    fn scroll(&mut self, _: &str, rows: i32) {
        let ((_, step_y), _) = self.zoom();
        let (x, y) = self.state.pan.get();
        self.state.pan.set((x, y - rows * step_y as i32));
    }

    fn activate(&mut self, id: &str, index: usize) {
        match id {
            "tabs" => {
                let count = self.advancements().tabs.len().max(1);
                *self.state = AdvancementsState {
                    tab: index.min(count - 1),
                    zoom: self.state.zoom,
                    ..AdvancementsState::default()
                };
                self.shared.effects.push(Effect::ClearFocus);
            }
            "tree" => {
                let chosen = self.shown().layout.nodes.get(index).map(|n| n.advancement);
                self.state.selected = chosen;
            }
            "zoom_in" => self.state.zoom = (self.state.zoom + 1).min(ZOOMS.len() - 1),
            "zoom_out" => self.state.zoom = self.state.zoom.saturating_sub(1),
            "back" => self.shared.effects.push(Effect::Pop),
            _ => {}
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
#[path = "advancements_tests.rs"]
mod tests;

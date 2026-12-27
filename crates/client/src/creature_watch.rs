//! Debug view of the creatures nearby: over their heads what they do, their health and how
//! far their target is; their ways as lines; and, for the one looked at, how wide and far
//! it sees and how far it hears.

use crate::camera::Camera;
use crate::entities::ClientEntities;
use crate::render::LineEnd;
use crate::ui::{Painter, Rect, Theme};
use glam::{DVec3, Vec3};
use std::collections::HashMap;
use strata_core::content::Content;
use strata_protocol::{MindView, NetEntity, PathView};

/// Blocks within which the names of behaviours show, and everything else.
const NAMED: f64 = 40.0;
const DETAILED: f64 = 16.0;
/// Over the head, in blocks.
const ABOVE: f64 = 0.3;
/// Cosine of how far from the middle of the view the creature looked at may be.
const LOOKED_AT: f32 = 0.97;
/// Segments of the arc of a cone and of the ring of what is heard.
const ARC: usize = 16;
const RING: usize = 48;

const WAY: [u8; 4] = [80, 255, 120, 255];
const BROKEN_WAY: [u8; 4] = [255, 90, 60, 255];
const TARGET: [u8; 4] = [255, 60, 200, 255];
const SIGHT: [u8; 4] = [255, 220, 60, 255];
const HEARING: [u8; 4] = [80, 180, 255, 255];

/// What the server tells while the view is shown.
#[derive(Default)]
pub struct CreatureWatch {
    minds: HashMap<NetEntity, MindView>,
    paths: HashMap<NetEntity, PathView>,
}

/// What to write in a frame, its bottom middle at `at` (0 to 1 across and down the screen).
pub struct Tag {
    pub at: [f32; 2],
    pub lines: Vec<String>,
}

pub struct Words<'a> {
    pub content: &'a Content,
    pub language: &'a str,
}

fn update<V>(known: &mut HashMap<NetEntity, V>, id: NetEntity, view: Option<V>) {
    match view {
        Some(view) => known.insert(id, view),
        None => known.remove(&id),
    };
}

impl CreatureWatch {
    pub fn mind(&mut self, id: NetEntity, mind: Option<Box<MindView>>) {
        update(&mut self.minds, id, mind.map(|mind| *mind));
    }

    pub fn path(&mut self, id: NetEntity, path: Option<PathView>) {
        update(&mut self.paths, id, path);
    }

    /// The nearest first.
    pub fn tags(
        &self,
        entities: &ClientEntities,
        camera: &Camera,
        aspect: f32,
        words: &Words<'_>,
    ) -> Vec<Tag> {
        let to_screen = camera.view_projection(aspect);
        let mut tags: Vec<(f64, NetEntity, Tag)> = (self.minds.iter())
            .filter_map(|(&id, mind)| {
                let feet = entities.pose(id)?.position;
                let tall = words.content.entities.get(entities.kind(id)?)?.size.height;
                let over = feet + DVec3::Y * (tall * f64::from(entities.scale(id)) + ABOVE);
                let away = camera.position.distance(over);
                let clip = to_screen * camera.relative(over).extend(1.0);
                (clip.w > 0.0 && away <= NAMED).then(|| {
                    let at = [(clip.x / clip.w + 1.0) / 2.0, (1.0 - clip.y / clip.w) / 2.0];
                    let lines = words.about(mind, away <= DETAILED);
                    (away, id, Tag { at, lines })
                })
            })
            .collect();
        tags.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.0.cmp(&b.1.0)));
        tags.into_iter().map(|(.., tag)| tag).collect()
    }

    /// Lines around `camera`: ways, targets, and the senses of the one looked at.
    pub fn lines(&self, entities: &ClientEntities, camera: &Camera) -> Vec<LineEnd> {
        let mut pen = Pen {
            camera,
            ends: Vec::new(),
        };
        if let Some((id, mind)) = self.looked_at(camera)
            && let Some(pose) = entities.pose(id)
        {
            pen.senses(mind, pose.position);
        }
        for (&id, path) in &self.paths {
            if let Some(pose) = entities.pose(id) {
                let color = if path.complete { WAY } else { BROKEN_WAY };
                let points = path.points.iter().copied().map(DVec3::from_array);
                pen.chain(std::iter::once(pose.position).chain(points), 0.1, color);
            }
        }
        for mind in self.minds.values() {
            if let Some(target) = mind.target {
                let ends = [mind.eyes, target].map(DVec3::from_array);
                pen.chain(ends.into_iter(), 0.0, TARGET);
            }
        }
        pen.ends
    }

    fn looked_at(&self, camera: &Camera) -> Option<(NetEntity, &MindView)> {
        let ahead = camera.forward();
        let middle = |mind: &MindView| {
            let offset = camera.relative(DVec3::from_array(mind.eyes));
            offset.normalize_or_zero().dot(ahead)
        };
        (self.minds.iter())
            .map(|(&id, mind)| (middle(mind), id, mind))
            .filter(|(middle, ..)| *middle >= LOOKED_AT)
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id, mind)| (id, mind))
    }
}

impl Words<'_> {
    /// Behaviours by their names in the pack, as whoever writes one looks for them there.
    fn about(&self, mind: &MindView, detailed: bool) -> Vec<String> {
        let doing: Vec<&str> = [&mind.moves, &mind.acts]
            .into_iter()
            .filter_map(|name| name.as_deref())
            .collect();
        let mut lines = vec![match doing.is_empty() {
            true => "-".to_owned(),
            false => doing.join(" + "),
        }];
        if !detailed {
            return lines;
        }
        let tr = |key: &str, args: &[(&str, String)]| {
            (self.content.translations).text_with(self.language, key, args)
        };
        let [now, max] = mind.health.map(|health| format!("{health:.0}"));
        lines.push(tr("debug-creature-life", &[("now", now), ("max", max)]));
        if let Some(target) = mind.target {
            let away = DVec3::from_array(target).distance(DVec3::from_array(mind.eyes));
            let distance = [("distance", format!("{away:.0}"))];
            lines.push(tr("debug-creature-target", &distance));
        }
        lines
    }
}

struct Pen<'a> {
    camera: &'a Camera,
    ends: Vec<LineEnd>,
}

impl Pen<'_> {
    /// Joins `points`, drawn `up` blocks higher.
    fn chain(&mut self, points: impl Iterator<Item = DVec3>, up: f32, color: [u8; 4]) {
        let mut last = None;
        for point in points {
            let end = LineEnd::new(self.camera.relative(point) + Vec3::Y * up, color);
            self.ends
                .extend(last.into_iter().flat_map(|last| [last, end]));
            last = Some(end);
        }
    }

    fn senses(&mut self, mind: &MindView, feet: DVec3) {
        let eyes = DVec3::from_array(mind.eyes);
        let along = |yaw: f32, pitch: f32, length: f32| {
            let camera = Camera::new(eyes, yaw.to_degrees(), pitch.to_degrees(), 70.0);
            eyes + (camera.forward() * length).as_dvec3()
        };
        let [yaw, pitch] = mind.look;
        let half = mind.cone.to_radians() / 2.0;
        let arc = (0..=ARC).map(|step| {
            let aside = half * (2.0 * step as f32 / ARC as f32 - 1.0);
            along(yaw + aside, pitch, mind.sight)
        });
        let around = [eyes].into_iter().chain(arc).chain([eyes]);
        self.chain(around, 0.0, SIGHT);
        let ring = (0..=RING).map(|step| {
            let turn = std::f64::consts::TAU * step as f64 / RING as f64;
            feet + DVec3::new(turn.sin(), 0.0, turn.cos()) * f64::from(mind.hearing)
        });
        self.chain(ring, 0.1, HEARING);
    }
}

/// Nearer tags that one may move above, to leave them readable; it is left out after that.
const RAISES: usize = 6;

pub fn paint(tags: &[Tag], painter: &mut Painter<'_>, screen: Rect, theme: &Theme) {
    let row = painter.line_height() + 1;
    let mut taken: Vec<Rect> = Vec::new();
    for tag in tags {
        let widths = tag.lines.iter().map(|line| painter.text_width(line) + 3);
        let (w, h) = (widths.max().unwrap_or(0), row * tag.lines.len() as u32);
        let across = (tag.at[0] * screen.w as f32) as i32 - w as i32 / 2;
        let down = (tag.at[1] * screen.h as f32) as i32 - h as i32;
        let free = above(Rect::new(across, down, w, h), &taken);
        let Some(rect) = free.filter(|rect| overlap(rect, &screen)) else {
            continue;
        };
        painter.fill(rect, theme.shade.0);
        for (index, line) in tag.lines.iter().enumerate() {
            let color = if index == 0 { theme.accent } else { theme.text };
            let y = rect.y + index as i32 * row as i32 + 1;
            painter.text(rect.x + 2, y, line, color.0, theme.text_shadow.0);
        }
        taken.push(rect);
    }
}

/// The first free place from `rect` up.
fn above(mut rect: Rect, taken: &[Rect]) -> Option<Rect> {
    for _ in 0..=RAISES {
        let Some(other) = taken.iter().find(|other| overlap(&rect, other)) else {
            return Some(rect);
        };
        rect.y = other.y - rect.h as i32;
    }
    None
}

fn overlap(a: &Rect, b: &Rect) -> bool {
    let apart = |at: i32, size: u32, other: i32| at + size as i32 <= other;
    !(apart(a.x, a.w, b.x) || apart(b.x, b.w, a.x) || apart(a.y, a.h, b.y) || apart(b.y, b.h, a.y))
}

#[cfg(test)]
mod tests {
    use super::*;
    use strata_core::pack::PackSet;
    use strata_protocol::{EntityState, TravelView};

    fn watched() -> (CreatureWatch, Camera, ClientEntities, Content) {
        let packs = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/packs");
        let packs = PackSet::discover(packs.as_ref(), &mut Vec::new());
        let content = Content::load(&packs, &PackSet::default()).0;
        let cow = content
            .entities
            .key(&"strata:cow".parse().unwrap())
            .unwrap();
        let mut entities = ClientEntities::default();
        let mut watch = CreatureWatch::default();
        let camera = Camera::new(DVec3::new(0.5, 65.0, 0.5), 0.0, 0.0, 70.0);
        for (id, z) in [(1, -8.0), (2, -30.0), (3, 8.0)] {
            let id = NetEntity(id);
            let cow = EntityState::new(id, cow, [0.5, 64.0, z], 0.0);
            entities.spawn_from(cow, &content);
            let mind = MindView {
                moves: Some("hunt".into()),
                acts: Some("strike".into()),
                target: Some([0.5, 65.0, z + 3.0]),
                health: [7.0, 10.0],
                eyes: [0.5, 65.0, z],
                look: [0.0, 0.0],
                sight: 16.0,
                cone: 90.0,
                hearing: 12.0,
            };
            watch.mind(id, Some(Box::new(mind)));
        }
        (watch, camera, entities, content)
    }

    #[test]
    fn tags_stand_over_heads_in_front_with_more_from_near() {
        let (watch, camera, entities, content) = watched();
        let words = Words {
            content: &content,
            language: "en",
        };
        let tags = watch.tags(&entities, &camera, 5.0 / 3.0, &words);
        assert_eq!(tags.len(), 2, "not the one behind");
        assert_eq!(tags[0].lines[0], "hunt + strike");
        assert_eq!((tags[0].lines.len(), tags[1].lines.len()), (3, 1));
        assert!((tags[0].at[0] - 0.5).abs() < 0.01 && tags[0].at[1] < 0.5);
    }

    #[test]
    fn a_tag_moves_above_the_nearer_ones() {
        let tag = Rect::new(0, 40, 20, 10);
        let taken = [Rect::new(5, 35, 20, 10), Rect::new(-5, 20, 20, 10)];
        assert_eq!(above(tag, &taken).unwrap().y, 10);
        assert_eq!(above(tag, &[]).unwrap().y, 40);
        let pile: Vec<Rect> = (0..12).map(|i| Rect::new(0, 40 - i * 10, 20, 10)).collect();
        assert!(above(tag, &pile).is_none());
    }

    #[test]
    fn ways_and_the_senses_of_the_one_looked_at_are_drawn() {
        let (mut watch, camera, entities, _) = watched();
        let count = |watch: &CreatureWatch, color| {
            let lines = watch.lines(&entities, &camera);
            lines.iter().filter(|end| end.color == color).count() / 2
        };
        let path = PathView {
            state: TravelView::Going,
            goal: None,
            points: vec![[1.5, 64.0, -8.0], [2.5, 64.0, -8.0]],
            complete: true,
        };
        watch.path(NetEntity(1), Some(path));
        assert_eq!(count(&watch, WAY), 2);
        assert_eq!(count(&watch, HEARING), RING, "of one of them");
        assert_eq!(count(&watch, SIGHT), ARC + 2);
        watch.path(NetEntity(1), None);
        watch.mind(NetEntity(1), None);
        watch.mind(NetEntity(2), None);
        assert_eq!((count(&watch, WAY), count(&watch, HEARING)), (0, 0));
    }
}

//! The player and what they wear as a still picture, drawn without the card: for the
//! inventory and the wiki.

use super::{BODY_RIG, head_of, rig_of};
use crate::creatures::{Outfit, Worn};
use glam::{Affine3A, Mat3A, Vec3, Vec3A};
use strata_core::content::{Content, EquipSlot, SeenItem};
use strata_core::heads::wear_head;
use strata_core::rig::{self, AnimationInput, AnimationState, Dressed};
use strata_core::texture::RgbaImage;

/// Blocks shown from top to bottom: the model and its tallest helmet, seen from above.
const HEIGHT: f32 = 2.3;
/// Height of the middle of the picture.
const MIDDLE: f32 = 0.99;
/// Left empty above what stands higher than that, in blocks.
const MARGIN: f32 = 0.05;
/// Seen from a little above.
const TILT: f32 = 12.0;

/// `skin`: instead of that of the packs. `yaw`: degrees the viewer has turned around them,
/// 0 in front of them. `None` if the packs have no model of the player.
pub fn portrait(
    content: &Content,
    skin: Option<&RgbaImage>,
    worn: &[(EquipSlot, SeenItem)],
    yaw: f32,
    size: (u32, u32),
) -> Option<RgbaImage> {
    let (id, body) = rig_of(content, BODY_RIG)?;
    let mut outfit = Outfit::default();
    let layers = content.worn_looks.over(worn, id).map(Worn::from).collect();
    outfit.wear(layers, 0.0, content, id);
    let mut state = AnimationState::new(0);
    state.advance(&body.motion, &AnimationInput::default(), 0.0);
    let (mut pose, mut on_head) = (Vec::new(), Vec::new());
    body.pose(&state, 1.0, &mut pose);
    let head = head_of(worn, content);
    if let Some((head, rig)) = head {
        wear_head(
            head,
            (rig, body),
            &mut pose,
            content.heads.rules.worn,
            &mut on_head,
        );
    }
    let skin = skin.or_else(|| content.skins.get(body.skin))?;
    let garments = outfit.layers().iter().filter_map(|worn| {
        Some(Dressed {
            rig: content.rigs.get(worn.rig)?,
            skin: content.skins.get(worn.skin)?,
            pose: &pose,
            tint: worn.tint,
        })
    });
    let mut models = vec![Dressed {
        rig: body,
        skin,
        pose: &pose,
        tint: [1.0; 3],
    }];
    models.extend(garments);
    models.extend(head.and_then(|(_, rig)| {
        Some(Dressed {
            rig,
            skin: content.skins.get(rig.skin)?,
            pose: &on_head,
            tint: [1.0; 3],
        })
    }));
    let view = view(yaw, size, top_of(&models, yaw));
    Some(rig::draw(&models, view, size))
}

/// The highest point drawn, from the middle of the picture, in blocks.
fn top_of(models: &[Dressed<'_>], yaw: f32) -> f32 {
    let turned = turned(yaw);
    let heights = models.iter().flat_map(|model| {
        model.rig.quads().filter_map(move |quad| {
            let bone = turned * *model.pose.get(quad.bone)?;
            let heights = quad.corners.map(|(at, _)| bone.transform_point3(at).y);
            heights.into_iter().reduce(f32::max)
        })
    });
    heights.fold(f32::MIN, f32::max)
}

/// The model faces -Z, the picture is seen from +Z.
fn turned(yaw: f32) -> Affine3A {
    let turn = Mat3A::from_rotation_x(TILT.to_radians())
        * Mat3A::from_rotation_y((180.0 - yaw).to_radians());
    let turn = Affine3A {
        matrix3: turn,
        translation: Vec3A::ZERO,
    };
    turn * Affine3A::from_translation(-Vec3::Y * MIDDLE)
}

/// Farther away when something reaches past the top: ears, horns.
fn view(yaw: f32, (width, height): (u32, u32), top: f32) -> Affine3A {
    let over = (top + MARGIN - HEIGHT / 2.0).max(0.0);
    let scale = height as f32 / (HEIGHT + over);
    let to_pixels = Affine3A {
        matrix3: Mat3A::from_diagonal(Vec3::new(scale, -scale, 1.0)),
        translation: Vec3A::new(
            width as f32 / 2.0,
            height as f32 / 2.0 + over * scale / 2.0,
            0.0,
        ),
    };
    to_pixels * turned(yaw)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use std::path::Path;
    use strata_core::pack::PackSet;

    fn dressed(content: &Content, names: &[&str], yaw: f32) -> RgbaImage {
        let worn: Vec<_> = (names.iter())
            .map(|name| {
                let id = content.items.key(&name.parse().unwrap()).unwrap();
                (content.items.get(id).unwrap().equip.unwrap(), id.into())
            })
            .collect();
        portrait(content, None, &worn, yaw, (96, 160)).unwrap()
    }

    /// Whether each pixel is painted.
    fn outline(image: &RgbaImage) -> Vec<bool> {
        image.as_bytes().chunks(4).map(|c| c[3] > 0).collect()
    }

    #[test]
    fn each_weight_has_its_outline_and_all_fit_in_the_picture() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = PackSet::discover(&dir, &mut Vec::new());
        let content = Content::load(&packs, &PackSet::default()).0;
        let sets: [&[&str]; 4] = [
            &[],
            &["strata:leather_cap", "strata:leather_tunic"],
            &["strata:iron_mail_coif", "strata:iron_mail_shirt"],
            &["strata:iron_plate_helmet", "strata:iron_plate_chestplate"],
        ];
        for yaw in [0.0, 25.0, 205.0] {
            let outlines = sets.map(|set| outline(&dressed(&content, set, yaw)));
            for (index, one) in outlines.iter().enumerate() {
                for other in &outlines[..index] {
                    let apart = one.iter().zip(other).filter(|(a, b)| a != b).count();
                    assert!(apart > 60, "{apart} pixels at {yaw}");
                }
                let edge = one.iter().enumerate().any(|(at, painted)| {
                    let (x, y) = (at % 96, at / 96);
                    *painted && (x == 0 || x == 95 || y == 0 || y == 159)
                });
                assert!(!edge, "cut at {yaw}");
            }
        }
        let sides = [25.0, 205.0].map(|yaw| dressed(&content, &["strata:iron_backpack"], yaw));
        assert_ne!(sides[0].as_bytes(), sides[1].as_bytes());
    }

    #[test]
    fn no_head_worn_is_cut() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = PackSet::discover(&dir, &mut Vec::new());
        let content = Content::load(&packs, &PackSet::default()).0;
        for head in content.heads.iter() {
            for yaw in [0.0, 25.0, 205.0] {
                let drawn = outline(&dressed(&content, &[&head.name.to_string()], yaw));
                let edge = (drawn.iter().enumerate()).find(|(at, painted)| {
                    let (x, y) = (at % 96, at / 96);
                    **painted && (x == 0 || x == 95 || y == 0 || y == 159)
                });
                assert_eq!(edge, None, "{} at {yaw}", head.name);
            }
        }
    }

    #[test]
    fn a_dye_shows_and_leaves_the_metal() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/packs");
        let packs = PackSet::discover(&dir, &mut Vec::new());
        let content = Content::load(&packs, &PackSet::default()).0;
        let drawn = |tint| {
            let name = "strata:iron_plate_chestplate".parse().unwrap();
            let item = content.items.key(&name).unwrap();
            let worn = [(EquipSlot::Chest, SeenItem { item, tint })];
            portrait(&content, None, &worn, 0.0, (96, 160)).unwrap()
        };
        let (plain, red) = (drawn(None), drawn(Some([177, 56, 44])));
        assert_eq!(outline(&plain), outline(&red));
        let pixels = |image: &RgbaImage| -> Vec<[u8; 3]> {
            let pixels = image.as_bytes().chunks(4);
            pixels.map(|c| [c[0], c[1], c[2]]).collect()
        };
        let changed = pixels(&red).into_iter().zip(pixels(&plain));
        let changed: Vec<_> = changed.filter(|(a, b)| a != b).map(|(a, _)| a).collect();
        assert!(
            changed.len() > 60 && changed.len() < 1500,
            "{}",
            changed.len()
        );
        assert!(changed.iter().all(|c| c[0] > c[1] && c[0] > c[2]));
    }
}

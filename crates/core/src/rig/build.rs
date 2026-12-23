//! From the pack's bones, in any order and in pixels, to a checked `Rig` in blocks.

use super::def::{BoneDef, CubeDef, RigDef};
use super::{Attachment, Bone, Cube, MAX_BONES, Motion, Rig};
use crate::content::SkinId;
use crate::texture::{check_size, unfolded_size};
use glam::{Affine3A, EulerRot, Quat, Vec3};

const MAX_CUBES: usize = 256;
/// Farthest a coordinate goes from the origin, in blocks.
const MAX_EXTENT: f32 = 16.0;
const MAX_INFLATE: f32 = 8.0;

/// Everything but the skin and the motion.
pub fn build(def: &RigDef) -> Result<Rig, String> {
    check_size(def.texture_size)?;
    if !(1.0..=128.0).contains(&def.density) {
        return Err("`density` must be between 1 and 128 pixels per block".into());
    }
    if !(0.05..=20.0).contains(&def.pace) {
        return Err("`pace` must be between 0.05 and 20".into());
    }
    let cube_count: usize = def.bones.iter().map(|bone| bone.cubes.len()).sum();
    if def.bones.is_empty() || def.bones.len() > MAX_BONES || cube_count > MAX_CUBES {
        return Err(format!(
            "a rig has 1 to {MAX_BONES} bones and at most {MAX_CUBES} cubes"
        ));
    }
    let ordered = parents_first(&def.bones)?;
    let scale = Scale(1.0 / def.density);
    let mut bones = Vec::with_capacity(ordered.len());
    let mut cubes = Vec::with_capacity(cube_count);
    for (index, &(bone, parent)) in ordered.iter().enumerate() {
        let inside = |message| format!("bone `{}`: {message}", bone.name);
        for cube in &bone.cubes {
            cubes.push(build_cube(cube, index, def, &scale).map_err(inside)?);
        }
        if ![bone.phase, bone.gain].iter().all(|v| v.abs() <= 100.0) {
            return Err(inside("`phase` and `gain` must be within ±100".into()));
        }
        bones.push(Bone {
            name: bone.name.clone(),
            parent,
            pivot: scale.point(bone.pivot).map_err(inside)?,
            rest: rotation(bone.rotation).map_err(inside)?,
        });
    }
    Ok(Rig {
        attachments: attachments(def, &bones, &scale)?,
        bones,
        cubes,
        skin: SkinId::MISSING,
        motion: Motion::default(),
        radius: 0.0,
        texture_size: def.texture_size,
    })
}

/// Turns by radians `(pitch, yaw, roll)`, see `def`.
pub fn turn(angles: Vec3) -> Quat {
    Quat::from_euler(EulerRot::YXZ, -angles.y, angles.x, -angles.z)
}

fn rotation((pitch, yaw, roll): (f32, f32, f32)) -> Result<Quat, String> {
    let angles = Vec3::new(pitch, yaw, roll);
    if angles.is_finite() && angles.abs().max_element() <= 360.0 {
        Ok(turn(angles * std::f32::consts::PI / 180.0))
    } else {
        Err("rotations go from -360 to 360 degrees".into())
    }
}

struct Scale(f32);

impl Scale {
    fn point(&self, (x, y, z): (f32, f32, f32)) -> Result<Vec3, String> {
        let point = Vec3::new(x, y, z) * self.0;
        if point.is_finite() && point.abs().max_element() <= MAX_EXTENT {
            Ok(point)
        } else {
            Err(format!("({x}, {y}, {z}) is over {MAX_EXTENT} blocks away"))
        }
    }
}

/// Each bone with the place of its parent in the result.
fn parents_first(bones: &[BoneDef]) -> Result<Vec<(&BoneDef, Option<usize>)>, String> {
    for (index, bone) in bones.iter().enumerate() {
        if bones[..index].iter().any(|b| b.name == bone.name) {
            return Err(format!("two bones are named `{}`", bone.name));
        }
        if let Some(parent) = &bone.parent
            && !bones.iter().any(|b| b.name == *parent)
        {
            let name = &bone.name;
            return Err(format!("bone `{name}` has an unknown parent `{parent}`"));
        }
    }
    let mut ordered: Vec<(&BoneDef, Option<usize>)> = Vec::with_capacity(bones.len());
    while ordered.len() < bones.len() {
        let before = ordered.len();
        for bone in bones {
            let place = |name: &str| ordered.iter().position(|(b, _)| b.name == name);
            let parent = bone.parent.as_deref().map(place);
            if place(&bone.name).is_none() && parent != Some(None) {
                ordered.push((bone, parent.flatten()));
            }
        }
        if ordered.len() == before {
            let stuck = (bones.iter())
                .filter(|bone| !ordered.iter().any(|(b, _)| b.name == bone.name))
                .map(|bone| format!("`{}`", bone.name));
            let names: Vec<_> = stuck.collect();
            return Err(format!("bones in a parent loop: {}", names.join(", ")));
        }
    }
    Ok(ordered)
}

fn build_cube(def: &CubeDef, bone: usize, rig: &RigDef, scale: &Scale) -> Result<Cube, String> {
    let (w, h, d) = def.size;
    let (width, height) = rig.texture_size;
    let sides = [w, h, d, def.uv.0, def.uv.1];
    let (right, bottom) = if sides.iter().all(|&side| side <= width.max(height)) {
        let (across, down) = unfolded_size(def.size);
        (def.uv.0 + across, def.uv.1 + down)
    } else {
        (u32::MAX, u32::MAX)
    };
    if right > width || bottom > height {
        return Err(format!(
            "the {w}×{h}×{d} cube at uv {:?} leaves the {width}×{height} texture",
            def.uv
        ));
    }
    if [w, h, d].iter().filter(|&&side| side == 0).count() > 1 {
        return Err("a cube may be flat on one side only".into());
    }
    if !(-MAX_INFLATE..=MAX_INFLATE).contains(&def.inflate) {
        return Err(format!("`inflate` must be within ±{MAX_INFLATE} pixels"));
    }
    let (x, y, z) = def.from;
    Ok(Cube {
        bone,
        min: scale.point(def.from)?,
        max: scale.point((x + w as f32, y + h as f32, z + d as f32))?,
        inflate: def.inflate * scale.0,
        uv: def.uv,
        size: def.size,
        mirror: def.mirror,
    })
}

fn attachments(def: &RigDef, bones: &[Bone], scale: &Scale) -> Result<Vec<Attachment>, String> {
    let mut built: Vec<Attachment> = Vec::with_capacity(def.attachments.len());
    for attachment in &def.attachments {
        let point = attachment.point;
        if built.iter().any(|a| a.point == point) {
            return Err(format!("two attachments for {point:?}"));
        }
        let bone = bones.iter().position(|b| b.name == attachment.bone);
        let bone = bone.ok_or_else(|| {
            let name = &attachment.bone;
            format!("attachment {point:?} is on an unknown bone `{name}`")
        })?;
        let inside = |message| format!("attachment {point:?}: {message}");
        built.push(Attachment {
            point,
            bone,
            local: Affine3A::from_rotation_translation(
                rotation(attachment.rotation).map_err(inside)?,
                scale.point(attachment.at).map_err(inside)?,
            ),
        });
    }
    Ok(built)
}

/// Bones only turn around their pivots and slide: lengths added along the chain bound
/// every pose.
pub fn radius(rig: &Rig) -> f32 {
    let mut reach = Vec::with_capacity(rig.bones.len());
    for (index, bone) in rig.bones.iter().enumerate() {
        let (start, from) = match bone.parent {
            Some(parent) => (reach[parent], rig.bones[parent].pivot),
            None => (0.0, Vec3::ZERO),
        };
        reach.push(start + bone.pivot.distance(from) + rig.motion.farthest_slide(index));
    }
    let farthest = rig.cubes.iter().map(|cube| {
        let pivot = rig.bones[cube.bone].pivot;
        let (min, max) = cube.bounds();
        reach[cube.bone] + (min - pivot).abs().max((max - pivot).abs()).length()
    });
    farthest.fold(0.0, f32::max)
}

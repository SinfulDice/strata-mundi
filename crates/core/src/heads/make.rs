//! From the species of the packs to the blocks, models and pictures of their heads.

use super::picture::{face, icon};
use super::{HeadDef, HeadRules, MadeHeads, Unresolved};
use crate::content::{
    BlockDef, BlockTextures, EntityDef, EquipSlot, ParticleTriggersDef, Placement, Registry,
    RenderKind, RigId, SkinId,
};
use crate::id::Identifier;
use crate::pack::{PackError, PackSet, Sourced};
use crate::rig::{AttachPoint, Rig};
use crate::texture::{RgbaImage, TextureRecipe};
use std::collections::BTreeMap;

/// What the heads add under the entries of the packs.
pub(crate) struct Made {
    pub heads: MadeHeads,
    pub blocks: BTreeMap<Identifier, Sourced<BlockDef>>,
    pub textures: Vec<(Identifier, Sourced<TextureRecipe>)>,
}

pub(crate) fn make_heads(
    packs: &PackSet,
    species: &BTreeMap<Identifier, Sourced<EntityDef>>,
    (rigs, skins): (&mut Registry<RigId, Rig>, &Registry<SkinId, RgbaImage>),
    errors: &mut Vec<PackError>,
) -> Made {
    let rules = HeadRules::load(packs, errors);
    let (mut blocks, mut textures, mut list) = (BTreeMap::new(), Vec::new(), Vec::new());
    for (id, Sourced { value, source }) in species.iter().filter(|(_, s)| s.value.mob.is_some()) {
        let named = |end: &str| Identifier::new(id.namespace(), &format!("{}_{end}", id.name()));
        let (Ok(name), Ok(picture)) = (named("head"), named("head_icon")) else {
            continue;
        };
        let mut def = value.head.clone().unwrap_or_default();
        if let Some(mistake) = def.mistake() {
            errors.push(PackError::invalid(source, mistake));
            def = HeadDef::default();
        }
        let rig = value.rig.as_ref().and_then(|rig| {
            let size = def.size.unwrap_or(rules.size);
            let made = head_rig((&name, rig), &def, size, rigs);
            made.map_err(|message| errors.push(PackError::invalid(source, message)))
                .ok()
        });
        if value.rig.is_none() {
            let mistake = "head: the species has no model to make it from";
            errors.push(PackError::invalid(source, mistake));
        }
        let model = rig.and_then(|rig| {
            let rig = rigs.get(rig)?;
            Some((rig, skins.get(rig.skin)?))
        });
        for (texture, drawn) in [(&name, model.map(face)), (&picture, model.map(icon))] {
            let missing = || crate::content::missing_texture(crate::texture::BASE_SIZE);
            let value = TextureRecipe::Drawn(drawn.unwrap_or_else(missing));
            let source = source.clone();
            textures.push((texture.clone(), Sourced { value, source }));
        }
        let mut value = block(&rules, name.clone(), picture);
        if rig.is_none() {
            // Seen as a cube of the missing texture rather than run into.
            value.render = RenderKind::Opaque;
        }
        let source = source.clone();
        blocks.insert(name.clone(), Sourced { value, source });
        list.push(Unresolved {
            species: id.clone(),
            name,
            rig,
            def,
        });
    }
    Made {
        heads: MadeHeads { rules, list },
        blocks,
        textures,
    }
}

/// The model of the head, unless a pack wrote one of that name.
fn head_rig(
    (name, whole): (&Identifier, &Identifier),
    def: &HeadDef,
    size: f32,
    rigs: &mut Registry<RigId, Rig>,
) -> Result<RigId, String> {
    if let Some(written) = rigs.key(name) {
        return Ok(written);
    }
    let whole = (rigs.key(whole).and_then(|rig| rigs.get(rig)))
        .ok_or_else(|| format!("head: no model `{whole}` to make it from"))?;
    let bone = match &def.bone {
        Some(bone) => whole.bone(bone),
        None => whole.attachment(AttachPoint::Head).map(|place| place.bone),
    };
    let bone = bone.ok_or("head: its model has neither a `Head` attachment nor that bone")?;
    let part = whole.part(bone, |head| size / head.x.max(head.y).max(f32::EPSILON));
    let part = part.ok_or("head: its bone has no cube")?;
    (rigs.insert(name.clone(), part)).ok_or_else(|| "too many rigs".to_owned())
}

fn block(rules: &HeadRules, name: Identifier, icon: Identifier) -> BlockDef {
    BlockDef {
        solid: true,
        stops_camera: false,
        see_through: true,
        render: RenderKind::Model,
        light_opacity: 0,
        light_emission: 0,
        hardness: rules.hardness,
        tool: None,
        loot: None,
        textures: BlockTextures::All(name),
        sound: rules.sound.clone(),
        category: rules.category.clone(),
        has_item: true,
        max_stack: 1,
        equip: Some(EquipSlot::Head),
        cull_same: true,
        placement: Placement::Head,
        replaceable: false,
        rooted: false,
        hanging: false,
        fluid: None,
        slipperiness: crate::physics::DEFAULT_SLIPPERINESS as f32,
        flammability: None,
        fire: None,
        tint: None,
        paint: None,
        hardens: None,
        particles: ParticleTriggersDef::default(),
        container: None,
        station: None,
        furnace: None,
        worked: BTreeMap::new(),
        overhang: None,
        anchor: false,
        climbable: false,
        unrolls: None,
        sleeping_spot: None,
        held_light: None,
        icon: Some(icon),
    }
}

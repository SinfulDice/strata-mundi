//! Reading `blocks/`: every block file becomes one block, or several variants (turned,
//! facing, attached, liquid levels).

use super::form::{form_look, insert_form};
use super::worked::WorkedRefs;
use super::*;
use crate::pack::{PackError, Sourced};
use crate::shape::Shape;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// What blocks may refer to that resource packs may restyle.
pub(super) struct Presented<'a> {
    pub(super) textures: &'a TextureLibrary,
    pub(super) particles: &'a Particles,
    pub(super) sounds: &'a Sounds,
    pub(super) dyes: &'a super::Dyes,
}

/// What blocks name and only later content resolves: loot tables, worked blocks.
#[derive(Default)]
pub(super) struct BlockRefs {
    pub(super) loot: Vec<(Identifier, PathBuf)>,
    pub(super) worked: WorkedRefs,
    /// A block, and what water sets it into.
    pub(super) hardens: Vec<(Identifier, Identifier, PathBuf)>,
    pub(super) unrolls: super::utility_block::UnrollRefs,
}

pub(super) fn load_blocks(
    defs: BTreeMap<Identifier, Sourced<BlockDef>>,
    presented: &Presented<'_>,
    refs: &mut BlockRefs,
    errors: &mut Vec<PackError>,
) -> (Registry<BlockId, Block>, BTreeMap<BlockId, Fluid>) {
    let Presented {
        textures,
        particles,
        sounds,
        dyes,
    } = *presented;
    let mut blocks = Registry::default();
    let mut fluids = Vec::new();
    blocks.insert(air_id(), Block::air());
    for (id, Sourced { value, source }) in defs {
        if id == air_id() {
            errors.push(PackError::invalid(
                &source,
                "`strata:air` is built into the engine",
            ));
            continue;
        }
        if value.light_opacity > 15 || value.light_emission > 15 {
            errors.push(PackError::invalid(
                &source,
                "light_opacity and light_emission must be between 0 and 15",
            ));
        }
        let texture = |name: &Identifier, source: &Path, errors: &mut Vec<PackError>| {
            let layer = textures.layer(name);
            if layer.is_none() {
                errors.push(PackError::invalid(
                    source,
                    format!("unknown texture `{name}`"),
                ));
            }
            layer
        };
        let faces = Face::ALL.map(|face| {
            (value.textures.face(face))
                .and_then(|name| texture(name, &source, errors))
                .unwrap_or(TextureId::MISSING)
        });
        if let Some(set) = value
            .sound
            .as_ref()
            .filter(|set| !sounds.sets.contains_key(*set))
        {
            errors.push(PackError::invalid(
                &source,
                format!("unknown sound set `{set}`"),
            ));
        }
        let placement = value.placement;
        let ceiling_texture = attached::ceiling_layer(&placement, textures, &source, errors);
        if value.rooted && value.hanging {
            errors.push(PackError::invalid(
                &source,
                "a block cannot be both rooted and hanging",
            ));
        }
        let keeps_contents =
            value.container.is_some() || value.station.is_some() || value.furnace.is_some();
        if value.overhang.is_some_and(|span| span > MAX_OVERHANG) {
            errors.push(PackError::invalid(
                &source,
                format!("overhang above {MAX_OVERHANG}: {MAX_OVERHANG} used"),
            ));
        }
        if value.overhang.is_some() && (keeps_contents || !value.solid || value.anchor) {
            errors.push(PackError::invalid(
                &source,
                "only solid blocks without contents nor anchor may have an overhang (they fall)",
            ));
        }
        let unrolls = value.unrolls.clone().filter(|unroll| {
            let valid = !(value.solid || value.rooted || value.hanging)
                && unroll.length.is_none_or(|n| n > 0);
            if !valid {
                errors.push(PackError::invalid(
                    &source,
                    "unrolls: neither solid, rooted nor hanging, and a length above 0",
                ));
            }
            valid
        });
        let block_particles =
            particle::block_particles(&value.particles, particles, &source, &mut *errors);
        let fluid_def = value.fluid;
        let block = Block {
            solid: value.solid,
            stops_camera: value.stops_camera,
            see_through: value.see_through,
            render: value.render,
            light_opacity: value.light_opacity.min(15),
            light_emission: value.light_emission.min(15),
            hardness: value.hardness,
            tool: value.tool,
            loot: value
                .loot
                .inspect(|table| refs.loot.push((table.clone(), source.clone()))),
            faces,
            sound: value.sound,
            category: value.category,
            has_item: value.has_item,
            max_stack: value.max_stack.max(1),
            equip: value.equip,
            cull_same: value.cull_same,
            orientation: None,
            attachment: None,
            replaceable: value.replaceable,
            rooted: value.rooted,
            hanging: value.hanging,
            fluid: None,
            slipperiness: value.slipperiness.clamp(0.0, 0.99),
            flammability: value.flammability,
            fire: value.fire.map(FireDef::clamped),
            tint: value.tint,
            paint: (value.paint).and_then(|paint| paint.resolve(dyes, &source, errors)),
            hardens: None,
            particles: block_particles,
            container: value.container.filter(|c| {
                let valid =
                    c.upgradable.is_some() || (1..=ContainerDef::MAX_ROWS).contains(&c.rows);
                if !valid {
                    errors.push(PackError::invalid(&source, "container: 1 to 6 rows"));
                }
                valid
            }),
            station: value
                .station
                .filter(|station| container::valid_station(station, &source, errors)),
            facing: None,
            furnace: value.furnace,
            worked: Vec::new(),
            overhang: value.overhang.map(|span| span.min(MAX_OVERHANG)),
            anchor: value.anchor,
            climbable: value.climbable,
            unrolls: None,
            sleeping_spot: value.sleeping_spot,
            held_light: value.held_light.map(|light| light.clamp(1, 15)),
            shape: Shape::Full,
            form: None,
            icon: value.icon.and_then(|icon| texture(&icon, &source, errors)),
        };
        refs.hardens
            .extend(value.hardens.map(|into| (id.clone(), into, source.clone())));
        refs.worked.push((id.clone(), value.worked, source.clone()));
        refs.unrolls
            .extend(unrolls.map(|unroll| (id.clone(), unroll, source.clone())));
        let lit = facing::lit_look(&placement, textures, &source, errors);
        let form = form_look((&id, &placement), textures, &source, errors);
        let inserted = match (fluid_def, &placement) {
            (Some(def), Placement::Fixed) => {
                let pending = fluid::insert_fluid(&mut blocks, &id, block, def, &source, errors);
                let inserted = pending.is_some();
                fluids.extend(pending);
                inserted
            }
            (Some(_), _) => false,
            (None, Placement::Fixed) => blocks.insert(id, block).is_some(),
            (None, Placement::Axis) => turned::insert_turned(&mut blocks, &id, block),
            (None, Placement::Facing { .. }) => facing::insert_facing(&mut blocks, &id, block, lit),
            (
                None,
                &Placement::Attached {
                    floor,
                    wall,
                    ceiling,
                    ..
                },
            ) => {
                let sides = AttachedSides {
                    floor,
                    wall,
                    ceiling,
                };
                attached::insert_attached(&mut blocks, &id, block, sides, ceiling_texture)
            }
            (None, _) => form.is_some_and(|form| insert_form(&mut blocks, &id, &block, &form)),
        };
        if !inserted {
            errors.push(PackError::invalid(
                &source,
                "too many blocks (65 536 at most), a variant name (`__x`, `__north`, `__1`…) \
                 is taken, a fluid is turned or attached, or an attached block allows no side",
            ));
        }
    }
    let fluids = fluid::resolve(&blocks, fluids, errors);
    (blocks, fluids)
}

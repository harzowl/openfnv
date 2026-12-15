//! Particle-system extraction into precipitation renderer data.

use crate::precipitation::{
    PrecipitationBillboard, PrecipitationEmitter, PrecipitationMesh, PrecipitationSystem,
    PrecipitationTemplate, PrecipitationTransform, PrecipitationVolume,
};
use crate::prelude::*;

use super::interpolator;
use super::mesh;
use super::modifier::{self, ParsedModifierKind, RawEmitter, RawShape};
use super::walk::Graph;
use super::{SystemCandidate, block_at, read_optional_refs};

/// Parses one candidate particle system if it yields renderable geometry.
pub(super) fn parse_system(
    nif: &Nif,
    graph: &Graph,
    candidate: SystemCandidate,
) -> Result<Option<PrecipitationSystem>> {
    let block = block_at(nif, candidate.block)?;
    let Some(type_name) = nif.block_type(block) else {
        return Ok(None);
    };
    let (object, mut cursor) = nif.read_object_prefix(block)?;
    let (world_space, modifier_refs) = read_system_tail(nif, &mut cursor)?;
    let modifiers = collect_modifiers(nif, &modifier_refs)?;
    let Some(controller) = interpolator::first_emitter_controller(nif, object.controller)? else {
        return Ok(None);
    };
    let Some(raw_emitter) =
        emitter_for_controller(modifiers.emitters, controller.modifier.as_deref())
    else {
        return Ok(None);
    };
    let world = if world_space {
        PrecipitationTransform::scaled(candidate.world.scale)
    } else {
        candidate.world
    };
    let Some(volume) = resolve_volume(nif, graph, world, raw_emitter.shape)? else {
        return Ok(None);
    };
    let Some(template) = resolve_template(type_name, modifiers.template) else {
        return Ok(None);
    };
    let texture = candidate
        .material
        .textures
        .as_ref()
        .and_then(|set| set.paths.iter().find(|path| !path.is_empty()).cloned());

    Ok(Some(PrecipitationSystem {
        billboard: billboard_for_parent(candidate.parent_billboard),
        texture,
        emitter: PrecipitationEmitter {
            speed: raw_emitter.speed,
            speed_variation: raw_emitter.speed_variation,
            declination: raw_emitter.declination,
            declination_variation: raw_emitter.declination_variation,
            planar_angle: raw_emitter.planar_angle,
            planar_angle_variation: raw_emitter.planar_angle_variation,
            initial_radius: raw_emitter.initial_radius,
            life_span: raw_emitter.life_span,
            birth_rate: controller.birth_rate,
            volume,
        },
        rotation_speed: modifiers.rotation_speed,
        world_space,
        template,
    }))
}

/// Reads the shape tail, world-space flag and modifier list.
fn read_system_tail(nif: &Nif, cursor: &mut Cursor<'_>) -> Result<(bool, Vec<u32>)> {
    let _data = optional_ref(cursor, nif)?;
    let _skin = optional_ref(cursor, nif)?;
    let material_count = cursor.u32()?;

    for _ in 0..material_count {
        let _name = cursor.u32()?;
        let _extra = cursor.u32()?;
    }

    let _active_material = cursor.u32()?;
    let _needs_update = cursor.u8()?;
    let world_space = cursor.u8()? != 0;
    let modifiers = read_optional_refs(nif, cursor)?;

    Ok((world_space, modifiers))
}

/// Modifier data gathered in one pass over the system's modifier list.
struct CollectedModifiers {
    /// Emitter modifiers in list order.
    emitters: Vec<(Option<String>, RawEmitter)>,

    /// Initial speed of the first rotation modifier.
    rotation_speed: f32,

    /// Geometry from the first mesh update modifier.
    template: Option<PrecipitationMesh>,
}

/// Collects the modifiers precipitation geometry uses.
fn collect_modifiers(nif: &Nif, refs: &[u32]) -> Result<CollectedModifiers> {
    let mut emitters = Vec::new();
    let mut rotation_speed = 0.0;
    let mut seen_rotation = false;
    let mut template = None;
    let mut seen_mesh_update = false;

    for index in refs {
        let Some(parsed) = modifier::parse_modifier(nif, *index)? else {
            continue;
        };

        match parsed.kind {
            ParsedModifierKind::Emitter { emitter } => emitters.push((parsed.name, emitter)),
            ParsedModifierKind::Rotation { speed } if !seen_rotation => {
                rotation_speed = speed;
                seen_rotation = true;
            }
            ParsedModifierKind::MeshUpdate { mesh_refs } if !seen_mesh_update => {
                seen_mesh_update = true;
                template = mesh_from_refs(nif, &mesh_refs)?;
            }
            ParsedModifierKind::Rotation { .. }
            | ParsedModifierKind::MeshUpdate { .. }
            | ParsedModifierKind::Other => {}
        }
    }

    Ok(CollectedModifiers {
        emitters,
        rotation_speed,
        template,
    })
}

/// Resolves the first referenced mesh for a mesh update modifier.
fn mesh_from_refs(nif: &Nif, refs: &[u32]) -> Result<Option<PrecipitationMesh>> {
    let Some(first) = refs.first() else {
        return Ok(None);
    };

    mesh::resolve_mesh(nif, *first, true)
}

/// Finds the emitter modifier named by the first emitter controller.
fn emitter_for_controller(
    emitters: Vec<(Option<String>, RawEmitter)>,
    modifier: Option<&str>,
) -> Option<RawEmitter> {
    emitters
        .into_iter()
        .find(|(name, _)| name.as_deref() == modifier)
        .map(|(_, emitter)| emitter)
}

/// Selects the template geometry for one system type.
fn resolve_template(
    type_name: &str,
    template: Option<PrecipitationMesh>,
) -> Option<PrecipitationTemplate> {
    if type_name != "NiMeshParticleSystem" {
        return Some(PrecipitationTemplate::Quad);
    }

    let geometry = template?;

    if geometry.positions.is_empty() || geometry.indices.is_empty() {
        return None;
    }

    Some(PrecipitationTemplate::Mesh { geometry })
}

/// Maps the exact parent billboard mode to a billboard basis.
fn billboard_for_parent(parent_mode: Option<u16>) -> PrecipitationBillboard {
    match parent_mode {
        Some(0) => PrecipitationBillboard::CameraFacing,
        _ => PrecipitationBillboard::CameraUp,
    }
}

/// Resolves the emitter volume's transform relative to particle-system space.
fn resolve_volume(
    nif: &Nif,
    graph: &Graph,
    system_world: PrecipitationTransform,
    shape: RawShape,
) -> Result<Option<PrecipitationVolume>> {
    match shape {
        RawShape::Box {
            object,
            width,
            height,
            depth,
        } => Ok(
            relative_transform(graph, system_world, object)?.map(|transform| {
                PrecipitationVolume::Box {
                    transform,
                    width,
                    height,
                    depth,
                }
            }),
        ),
        RawShape::Sphere { object, radius } => Ok(relative_transform(graph, system_world, object)?
            .map(|transform| PrecipitationVolume::Sphere { transform, radius })),
        RawShape::Cylinder {
            object,
            radius,
            height,
        } => Ok(
            relative_transform(graph, system_world, object)?.map(|transform| {
                PrecipitationVolume::Cylinder {
                    transform,
                    radius,
                    height,
                }
            }),
        ),
        RawShape::Mesh {
            mesh_refs,
            emission_type,
        } => resolve_mesh_volume(nif, graph, system_world, &mesh_refs, emission_type),
    }
}

/// Resolves the first mesh emitter object and its geometry.
fn resolve_mesh_volume(
    nif: &Nif,
    graph: &Graph,
    system_world: PrecipitationTransform,
    mesh_refs: &[u32],
    emission_type: u32,
) -> Result<Option<PrecipitationVolume>> {
    let Some(first) = mesh_refs.first() else {
        return Ok(None);
    };
    let Some(transform) = relative_transform(graph, system_world, Some(*first))? else {
        return Ok(None);
    };
    let Some(geometry) = mesh::resolve_mesh(nif, *first, false)? else {
        return Ok(None);
    };

    Ok(Some(PrecipitationVolume::Mesh {
        transform,
        mesh: geometry,
        emission_type,
    }))
}

/// Computes `inverse(system_world) * object_world`.
fn relative_transform(
    graph: &Graph,
    system_world: PrecipitationTransform,
    object: Option<u32>,
) -> Result<Option<PrecipitationTransform>> {
    let object_world = match object {
        Some(index) => match graph.worlds.get(&index).copied() {
            Some(world) => world,
            None => return Ok(None),
        },
        None => PrecipitationTransform::IDENTITY,
    };

    Ok(Some(system_world.inverse().then_child(&object_world)))
}

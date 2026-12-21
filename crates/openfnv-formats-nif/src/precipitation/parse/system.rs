//! Particle-system extraction into precipitation renderer data.

use crate::precipitation::{
    EmitterEmission, PrecipitationBillboard, PrecipitationEmitter, PrecipitationGrowFade,
    PrecipitationMesh, PrecipitationSystem, PrecipitationTemplate, PrecipitationTransform,
    PrecipitationVolume, SystemDynamics,
};
use crate::prelude::*;
use crate::scene::shape::MATERIAL_ENTRY_BYTES;

use super::interpolator;
use super::modifier::{self, ParsedModifierKind, RawEmitter, RawGravity};
use super::walk::Graph;
use super::{SystemCandidate, block_at, read_optional_refs};

/// Engine scale applied to raw gravity modifier strength.
const GRAVITY_STRENGTH_SCALE: f32 = 1.6;

/// Particle generation used by generated precipitation geometry.
const PARTICLE_GENERATION: u16 = 0;

impl PrecipitationSystem {
    /// Parses one candidate particle system if it yields renderable geometry.
    pub(super) fn parse(
        nif: &Nif,
        graph: &Graph,
        candidate: SystemCandidate,
    ) -> Result<Option<Self>> {
        let block = block_at(nif, candidate.origin.block)?;
        let Some(kind) = nif.block_kind(block) else {
            return Ok(None);
        };
        let prefix = nif.read_object_prefix(block)?;
        let object = prefix.object;
        let mut cursor = prefix.cursor;
        let tail = read_system_tail(nif, &mut cursor)?;
        let modifiers = collect_modifiers(nif, &tail.modifier_refs)?;
        let Some(controller) = interpolator::EmitterController::first(nif, object.controller)?
        else {
            return Ok(None);
        };
        let Some(raw_emitter) =
            emitter_for_controller(modifiers.emitters, controller.modifier.as_deref())
        else {
            return Ok(None);
        };
        let world = if tail.world_space {
            PrecipitationTransform::scaled(candidate.world.scale.value())
        } else {
            candidate.world
        };
        let Some(emitter) = build_emitter(nif, graph, world, raw_emitter, controller.birth_rate)?
        else {
            return Ok(None);
        };
        let Some(template) = resolve_template(kind, modifiers.template) else {
            return Ok(None);
        };
        let gravity = resolve_gravity(graph, world, modifiers.gravity);
        let grow_fade = modifiers.grow_fade.map(grow_fade_for_generated_particles);
        let texture = candidate
            .material
            .textures
            .as_ref()
            .and_then(|set| set.paths.iter().find(|path| !path.is_empty()).cloned());

        Ok(Some(Self {
            billboard: billboard_for_parent(candidate.origin.parent_billboard),
            texture,
            emitter,
            dynamics: SystemDynamics {
                rotation_speed: modifiers.rotation_speed,
                world_space: tail.world_space,
            },
            gravity,
            grow_fade,
            placement: world,
            template,
        }))
    }
}

/// Builds the emitter data and resolves its volume in system space.
fn build_emitter(
    nif: &Nif,
    graph: &Graph,
    world: PrecipitationTransform,
    raw: RawEmitter,
    birth_rate: f32,
) -> Result<Option<PrecipitationEmitter>> {
    let RawEmitter { parameters, shape } = raw;
    let Some(volume) = PrecipitationVolume::resolve(nif, graph, world, shape)? else {
        return Ok(None);
    };

    Ok(Some(PrecipitationEmitter {
        parameters,
        emission: EmitterEmission::new(birth_rate),
        volume,
    }))
}

/// Shape tail marker state and modifier references decoded from a particle system.
struct SystemTail {
    /// Whether the system resets its world transform while running.
    world_space: bool,

    /// Modifier block references in serialized list order.
    modifier_refs: Vec<u32>,
}

/// Reads the shape tail, world-space flag and modifier list.
fn read_system_tail(nif: &Nif, cursor: &mut Cursor<'_>) -> Result<SystemTail> {
    let _data = optional_ref(cursor, nif)?;
    let _skin = optional_ref(cursor, nif)?;
    let material_count = cursor.u32()? as usize;
    cursor.ensure_count(material_count, MATERIAL_ENTRY_BYTES)?;

    for _ in 0..material_count {
        let _name = cursor.u32()?;
        let _extra = cursor.u32()?;
    }

    let _active_material = cursor.u32()?;
    let _needs_update = cursor.u8()?;
    let world_space = cursor.u8()? != 0;
    let modifier_refs = read_optional_refs(nif, cursor)?;

    Ok(SystemTail {
        world_space,
        modifier_refs,
    })
}

/// Named emitter modifier before matching against an emitter controller.
struct NamedEmitter {
    /// Modifier name from the string table, used by emitter controllers.
    name: Option<String>,

    /// Decoded emitter scalar parameters and volume shape.
    emitter: RawEmitter,
}

/// Modifier data gathered in one pass over the system's modifier list.
struct CollectedModifiers {
    /// Emitter modifiers in list order.
    emitters: Vec<NamedEmitter>,

    /// Initial speed of the first rotation modifier.
    rotation_speed: f32,

    /// First active gravity modifier.
    gravity: Option<RawGravity>,

    /// First active grow/fade modifier.
    grow_fade: Option<modifier::RawGrowFade>,

    /// Geometry from the first mesh update modifier.
    template: Option<PrecipitationMesh>,
}

/// Records one parsed modifier when it supplies a field not seen yet.
fn record_modifier(
    nif: &Nif,
    parsed: modifier::ParsedModifier,
    collected: &mut CollectedModifiers,
    seen_rotation: &mut bool,
    seen_mesh_update: &mut bool,
) -> Result<()> {
    let active = parsed.header.active;

    match parsed.kind {
        ParsedModifierKind::Emitter { emitter } => collected.emitters.push(NamedEmitter {
            name: parsed.header.name,
            emitter,
        }),
        ParsedModifierKind::Rotation { speed } if !*seen_rotation => {
            collected.rotation_speed = speed;
            *seen_rotation = true;
        }
        ParsedModifierKind::Gravity { gravity } if active && collected.gravity.is_none() => {
            collected.gravity = Some(gravity);
        }
        ParsedModifierKind::GrowFade { grow_fade } if active && collected.grow_fade.is_none() => {
            collected.grow_fade = Some(grow_fade);
        }
        ParsedModifierKind::MeshUpdate { mesh_refs } if !*seen_mesh_update => {
            *seen_mesh_update = true;
            collected.template = mesh_from_refs(nif, &mesh_refs)?;
        }
        ParsedModifierKind::Rotation { .. }
        | ParsedModifierKind::Gravity { .. }
        | ParsedModifierKind::GrowFade { .. }
        | ParsedModifierKind::MeshUpdate { .. }
        | ParsedModifierKind::Ignored
        | ParsedModifierKind::Unknown => {}
    }

    Ok(())
}

/// Collects the modifiers precipitation geometry uses.
fn collect_modifiers(nif: &Nif, refs: &[u32]) -> Result<CollectedModifiers> {
    let mut collected = CollectedModifiers {
        emitters: Vec::new(),
        rotation_speed: 0.0,
        gravity: None,
        grow_fade: None,
        template: None,
    };
    let mut seen_rotation = false;
    let mut seen_mesh_update = false;

    for index in refs {
        let Some(parsed) = modifier::ParsedModifier::parse(nif, *index)? else {
            continue;
        };

        record_modifier(
            nif,
            parsed,
            &mut collected,
            &mut seen_rotation,
            &mut seen_mesh_update,
        )?;
    }

    Ok(collected)
}

/// Resolves a planar zero-decay zero-turbulence gravity modifier into a
/// constant acceleration in system space.
fn resolve_gravity(
    graph: &Graph,
    system_world: PrecipitationTransform,
    gravity: Option<RawGravity>,
) -> Acceleration {
    let Some(raw) = gravity else {
        return Acceleration::ZERO;
    };

    if !raw.options.is_constant_planar() {
        return Acceleration::ZERO;
    }

    let Some(object) = raw.object else {
        return Acceleration::ZERO;
    };

    let Some(object_world) = graph.worlds.get(&object).copied() else {
        return Acceleration::ZERO;
    };

    let rotation = if raw.options.world_aligned {
        object_world.rotation
    } else {
        system_world.inverse().then_child(&object_world).rotation
    };
    let transform = PrecipitationTransform {
        rotation,
        ..PrecipitationTransform::IDENTITY
    };
    let direction = transform.apply_direction(raw.axis);
    let length =
        (direction.x * direction.x + direction.y * direction.y + direction.z * direction.z).sqrt();

    if length == 0.0 || !length.is_finite() {
        return Acceleration::ZERO;
    }

    let scale = raw.options.strength * GRAVITY_STRENGTH_SCALE / length;

    Acceleration::new(
        direction.x * scale,
        direction.y * scale,
        direction.z * scale,
    )
}

/// Keeps grow/fade times only for the particle generation this path emits.
fn grow_fade_for_generated_particles(raw: modifier::RawGrowFade) -> PrecipitationGrowFade {
    PrecipitationGrowFade {
        grow_time: if raw.grow_generation == PARTICLE_GENERATION {
            raw.grow_time
        } else {
            0.0
        },
        fade_time: if raw.fade_generation == PARTICLE_GENERATION {
            raw.fade_time
        } else {
            0.0
        },
        base_scale: raw.base_scale,
    }
}

/// Resolves the first referenced mesh for a mesh update modifier.
fn mesh_from_refs(nif: &Nif, refs: &[u32]) -> Result<Option<PrecipitationMesh>> {
    let Some(first) = refs.first() else {
        return Ok(None);
    };

    PrecipitationMesh::resolve(nif, *first, true)
}

/// Finds the emitter modifier named by the first emitter controller.
fn emitter_for_controller(
    emitters: Vec<NamedEmitter>,
    modifier: Option<&str>,
) -> Option<RawEmitter> {
    emitters
        .into_iter()
        .find(|entry| entry.name.as_deref() == modifier)
        .map(|entry| entry.emitter)
}

/// Selects the template geometry for one system kind.
fn resolve_template(
    kind: BlockKind,
    template: Option<PrecipitationMesh>,
) -> Option<PrecipitationTemplate> {
    if kind != BlockKind::MeshParticleSystem {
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

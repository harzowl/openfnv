//! Modifier blocks needed to build precipitation geometry.

use crate::prelude::*;

use super::{BlockCursor, read_optional_refs, string_at};

/// Parsed common modifier fields and the kind-specific payload.
pub(super) struct ParsedModifier {
    /// Fixed-string modifier name used by emitter controllers.
    pub(super) name: Option<String>,

    /// Whether the modifier is active.
    pub(super) active: bool,

    /// Kind-specific modifier payload.
    pub(super) kind: ParsedModifierKind,
}

/// The modifier payloads precipitation consumes.
pub(super) enum ParsedModifierKind {
    /// An emitter modifier and its volume description.
    Emitter {
        /// Decoded emitter shape and particle parameters.
        ///
        /// The emitter controller supplies the birth rate separately from the
        /// modifier payload.
        emitter: RawEmitter,
    },

    /// A rotation modifier with its initial angular speed.
    Rotation {
        /// Initial angular speed in radians per second.
        speed: f32,
    },

    /// A constant planar gravity modifier before resolving its object frame.
    Gravity {
        /// Decoded gravity axis, strength and force options.
        ///
        /// The gravity object's world transform is resolved later by the system
        /// parser.
        gravity: RawGravity,
    },

    /// A grow/fade modifier with its scale curve.
    GrowFade {
        /// Decoded grow and fade timing, generations and base scale.
        ///
        /// The parser keeps only the values matching the generated particle
        /// generation.
        grow_fade: RawGrowFade,
    },

    /// A mesh-particle update modifier naming its mesh objects.
    MeshUpdate {
        /// Referenced mesh objects in list order.
        mesh_refs: Vec<u32>,
    },

    /// A known NIF block that is not a precipitation modifier.
    Ignored,

    /// A block whose type name is outside the canonical NIF taxonomy.
    Unknown,
}

/// Gravity modifier fields before resolving the gravity object transform.
pub(super) struct RawGravity {
    /// Referenced gravity object node.
    pub(super) object: Option<u32>,

    /// Unnormalized gravity axis in the gravity object's frame.
    pub(super) axis: Direction,

    /// Distance decay; only zero decays are currently consumed.
    pub(super) decay: f32,

    /// Raw gravity strength.
    pub(super) strength: f32,

    /// Zero means planar force along the axis.
    pub(super) force_type: u32,

    /// Turbulence amount; only zero turbulence is currently consumed.
    pub(super) turbulence: f32,

    /// Whether the axis is already world aligned.
    pub(super) world_aligned: bool,
}

/// Grow/fade modifier fields before matching particle generations.
pub(super) struct RawGrowFade {
    /// Growth time in seconds.
    pub(super) grow_time: f32,

    /// Particle generation that grows.
    pub(super) grow_generation: u16,

    /// Fade time in seconds.
    pub(super) fade_time: f32,

    /// Particle generation that fades.
    pub(super) fade_generation: u16,

    /// Minimum scale during growth and fade.
    pub(super) base_scale: f32,
}

/// Emitter fields before resolving node transforms and mesh geometry.
pub(super) struct RawEmitter {
    /// Base speed in model units per second.
    pub(super) speed: f32,

    /// Symmetric speed variation.
    pub(super) speed_variation: f32,

    /// Base declination in radians.
    pub(super) declination: f32,

    /// Symmetric declination variation.
    pub(super) declination_variation: f32,

    /// Base planar angle in radians.
    pub(super) planar_angle: f32,

    /// Symmetric planar-angle variation.
    pub(super) planar_angle_variation: f32,

    /// Initial particle radius, used as the billboard quad scale.
    pub(super) initial_radius: f32,

    /// Symmetric radius variation.
    pub(super) initial_radius_variation: f32,

    /// Particle lifetime in seconds.
    pub(super) life_span: f32,

    /// Symmetric lifetime variation.
    pub(super) life_span_variation: f32,

    /// Emitter volume description.
    pub(super) shape: RawShape,
}

/// Serialized emitter volume data.
pub(super) enum RawShape {
    /// Box emitter with its referenced emitter node.
    Box {
        /// Referenced emitter object block.
        object: Option<u32>,

        /// Box width.
        width: f32,

        /// Box height.
        height: f32,

        /// Box depth.
        depth: f32,
    },

    /// Sphere emitter with its referenced emitter node.
    Sphere {
        /// Referenced emitter object block.
        object: Option<u32>,

        /// Sphere radius.
        radius: f32,
    },

    /// Cylinder emitter with its referenced emitter node.
    Cylinder {
        /// Referenced emitter object block.
        object: Option<u32>,

        /// Cylinder radius.
        radius: f32,

        /// Cylinder height.
        height: f32,
    },

    /// Mesh emitter sampling its referenced mesh objects.
    Mesh {
        /// Referenced mesh object blocks.
        mesh_refs: Vec<u32>,

        /// Emission surface mode.
        emission_type: u32,
    },
}

impl ParsedModifier {
    /// Parses one modifier block, classifying ignored known kinds separately
    /// from unknown type names.
    pub(super) fn parse(nif: &Nif, block_index: u32) -> Result<Option<Self>> {
        let Some(block) = BlockCursor::for_block(nif, block_index)? else {
            return Ok(None);
        };
        let BlockCursor { mut cursor, kind } = block;
        let name = string_at(nif, cursor.u32()?)?;
        let _order = cursor.u32()?;
        let _target = cursor.u32()?;
        let active = cursor.u8()? != 0;
        let kind = parse_kind(nif, kind, &mut cursor)?;

        Ok(Some(Self { name, active, kind }))
    }
}

/// Parses the fields following the shared modifier prefix.
fn parse_kind(
    nif: &Nif,
    kind: Option<BlockKind>,
    cursor: &mut Cursor<'_>,
) -> Result<ParsedModifierKind> {
    let Some(kind) = kind else {
        return Ok(ParsedModifierKind::Unknown);
    };

    let parsed = match kind {
        BlockKind::BoxEmitter => ParsedModifierKind::Emitter {
            emitter: box_emitter(nif, cursor)?,
        },
        BlockKind::SphereEmitter => ParsedModifierKind::Emitter {
            emitter: sphere_emitter(nif, cursor)?,
        },
        BlockKind::CylinderEmitter => ParsedModifierKind::Emitter {
            emitter: cylinder_emitter(nif, cursor)?,
        },
        BlockKind::MeshEmitter => ParsedModifierKind::Emitter {
            emitter: mesh_emitter(nif, cursor)?,
        },
        BlockKind::RotationModifier => ParsedModifierKind::Rotation {
            speed: cursor.f32()?,
        },
        BlockKind::GravityModifier => ParsedModifierKind::Gravity {
            gravity: gravity_modifier(nif, cursor)?,
        },
        BlockKind::GrowFadeModifier => ParsedModifierKind::GrowFade {
            grow_fade: grow_fade_modifier(cursor)?,
        },
        BlockKind::MeshUpdateModifier => ParsedModifierKind::MeshUpdate {
            mesh_refs: read_optional_refs(nif, cursor)?,
        },
        _ => ParsedModifierKind::Ignored,
    };

    Ok(parsed)
}

/// Parses a gravity modifier after its shared prefix.
fn gravity_modifier(nif: &Nif, cursor: &mut Cursor<'_>) -> Result<RawGravity> {
    let object = optional_ref(cursor, nif)?;
    let axis = Direction::new(cursor.f32()?, cursor.f32()?, cursor.f32()?);
    let decay = cursor.f32()?;
    let strength = cursor.f32()?;
    let force_type = cursor.u32()?;
    let turbulence = cursor.f32()?;
    let _turbulence_scale = cursor.f32()?;
    let world_aligned = if nif.bs_version() > 20 {
        cursor.u8()? != 0
    } else {
        false
    };

    Ok(RawGravity {
        object,
        axis,
        decay,
        strength,
        force_type,
        turbulence,
        world_aligned,
    })
}

/// Parses a grow/fade modifier after its shared prefix.
fn grow_fade_modifier(cursor: &mut Cursor<'_>) -> Result<RawGrowFade> {
    let grow_time = cursor.f32()?;
    let grow_generation = cursor.u16()?;
    let fade_time = cursor.f32()?;
    let fade_generation = cursor.u16()?;
    let base_scale = cursor.f32()?;

    Ok(RawGrowFade {
        grow_time,
        grow_generation,
        fade_time,
        fade_generation,
        base_scale,
    })
}

/// Scalar emitter parameters decoded before the volume shape tail.
struct EmitterFields {
    /// Base particle speed in model units per second.
    speed: f32,

    /// Symmetric variation around the base speed.
    speed_variation: f32,

    /// Base declination from the +Z axis in radians.
    declination: f32,

    /// Symmetric declination variation.
    declination_variation: f32,

    /// Base planar angle about +Z in radians.
    planar_angle: f32,

    /// Symmetric planar-angle variation.
    planar_angle_variation: f32,

    /// Particle radius serialized on the emitter before the shape tail.
    initial_radius: f32,

    /// Symmetric variation added to the emitted particle radius.
    initial_radius_variation: f32,

    /// Particle lifetime in seconds.
    life_span: f32,

    /// Symmetric variation added to the emitted particle lifetime.
    life_span_variation: f32,
}

/// Reads the shared `NiPSysEmitter` fields and returns them by role.
fn emitter_fields(cursor: &mut Cursor<'_>) -> Result<EmitterFields> {
    let speed = cursor.f32()?;
    let speed_variation = cursor.f32()?;
    let declination = cursor.f32()?;
    let declination_variation = cursor.f32()?;
    let planar_angle = cursor.f32()?;
    let planar_angle_variation = cursor.f32()?;
    let _color = cursor.take(16)?;
    let initial_radius = cursor.f32()?;
    let initial_radius_variation = cursor.f32()?;
    let life_span = cursor.f32()?;
    let life_span_variation = cursor.f32()?;

    Ok(EmitterFields {
        speed,
        speed_variation,
        declination,
        declination_variation,
        planar_angle,
        planar_angle_variation,
        initial_radius,
        initial_radius_variation,
        life_span,
        life_span_variation,
    })
}

/// Reads an emitter base into the common raw structure.
fn emitter_base(cursor: &mut Cursor<'_>, shape: RawShape) -> Result<RawEmitter> {
    let fields = emitter_fields(cursor)?;

    Ok(RawEmitter {
        speed: fields.speed,
        speed_variation: fields.speed_variation,
        declination: fields.declination,
        declination_variation: fields.declination_variation,
        planar_angle: fields.planar_angle,
        planar_angle_variation: fields.planar_angle_variation,
        initial_radius: fields.initial_radius,
        initial_radius_variation: fields.initial_radius_variation,
        life_span: fields.life_span,
        life_span_variation: fields.life_span_variation,
        shape,
    })
}

/// Parses a box emitter volume.
fn box_emitter(nif: &Nif, cursor: &mut Cursor<'_>) -> Result<RawEmitter> {
    let mut emitter = emitter_base(
        cursor,
        RawShape::Box {
            object: None,
            width: 0.0,
            height: 0.0,
            depth: 0.0,
        },
    )?;
    let object = optional_ref(cursor, nif)?;
    let width = cursor.f32()?;
    let height = cursor.f32()?;
    let depth = cursor.f32()?;
    emitter.shape = RawShape::Box {
        object,
        width,
        height,
        depth,
    };

    Ok(emitter)
}

/// Parses a sphere emitter volume.
fn sphere_emitter(nif: &Nif, cursor: &mut Cursor<'_>) -> Result<RawEmitter> {
    let mut emitter = emitter_base(
        cursor,
        RawShape::Sphere {
            object: None,
            radius: 0.0,
        },
    )?;
    let object = optional_ref(cursor, nif)?;
    let radius = cursor.f32()?;
    emitter.shape = RawShape::Sphere { object, radius };

    Ok(emitter)
}

/// Parses a cylinder emitter volume.
fn cylinder_emitter(nif: &Nif, cursor: &mut Cursor<'_>) -> Result<RawEmitter> {
    let mut emitter = emitter_base(
        cursor,
        RawShape::Cylinder {
            object: None,
            radius: 0.0,
            height: 0.0,
        },
    )?;
    let object = optional_ref(cursor, nif)?;
    let radius = cursor.f32()?;
    let height = cursor.f32()?;
    emitter.shape = RawShape::Cylinder {
        object,
        radius,
        height,
    };

    Ok(emitter)
}

/// Parses a mesh emitter and its mesh reference list.
fn mesh_emitter(nif: &Nif, cursor: &mut Cursor<'_>) -> Result<RawEmitter> {
    let mut emitter = emitter_base(
        cursor,
        RawShape::Mesh {
            mesh_refs: Vec::new(),
            emission_type: 0,
        },
    )?;
    let mesh_refs = read_optional_refs(nif, cursor)?;
    let _velocity_type = cursor.u32()?;
    let emission_type = cursor.u32()?;
    let _axis = [cursor.f32()?, cursor.f32()?, cursor.f32()?];
    emitter.shape = RawShape::Mesh {
        mesh_refs,
        emission_type,
    };

    Ok(emitter)
}

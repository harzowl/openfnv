//! Modifier blocks needed to build precipitation geometry.

use crate::precipitation::EmitterParameters;
use crate::prelude::*;

use super::{BlockCursor, read_optional_refs, string_at};

/// Common prefix fields shared by every parsed modifier.
pub(super) struct ModifierHeader {
    /// Fixed-string modifier name used by emitter controllers.
    pub(super) name: Option<String>,

    /// Whether the modifier is active.
    pub(super) active: bool,
}

/// Parsed common modifier fields and the kind-specific payload.
pub(super) struct ParsedModifier {
    /// Common modifier name and active state.
    pub(super) header: ModifierHeader,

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

/// Scalar gravity options before resolving the gravity object transform.
pub(super) struct GravityOptions {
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

impl GravityOptions {
    /// Returns whether the modifier is constant planar gravity.
    pub(super) fn is_constant_planar(&self) -> bool {
        self.force_type == 0 && self.decay == 0.0 && self.turbulence == 0.0
    }
}

/// Gravity modifier fields before resolving the gravity object transform.
pub(super) struct RawGravity {
    /// Referenced gravity object node.
    pub(super) object: Option<u32>,

    /// Unnormalized gravity axis in the gravity object's frame.
    pub(super) axis: Direction,

    /// Scalar gravity options.
    pub(super) options: GravityOptions,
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
    /// Shared scalar emitter parameters.
    pub(super) parameters: EmitterParameters,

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
        let header = ModifierHeader { name, active };
        let kind = parse_kind(nif, kind, &mut cursor)?;

        Ok(Some(Self { header, kind }))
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
        options: GravityOptions {
            decay,
            strength,
            force_type,
            turbulence,
            world_aligned,
        },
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

/// Reads the shared `NiPSysEmitter` fields and returns them by role.
fn emitter_fields(cursor: &mut Cursor<'_>) -> Result<EmitterParameters> {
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

    Ok(EmitterParameters {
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
    Ok(RawEmitter {
        parameters: emitter_fields(cursor)?,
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

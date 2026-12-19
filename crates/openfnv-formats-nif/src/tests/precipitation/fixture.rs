//! Low-level synthetic NIF writer for precipitation parser tests.

use openfnv_core::{Extents, Offset, RotationMatrix};

use super::super::{push_f32, push_u8_string, push_u16, push_u32, push_u32_string};

/// NIF version used by every synthetic fixture.
const VERSION: u32 = 0x1402_0007;

/// Bethesda stream version used by every synthetic fixture.
const BS_VERSION: u32 = 34;

/// Identity rotation shared by fixture objects.
pub(super) const IDENTITY_ROTATION: RotationMatrix = RotationMatrix::IDENTITY;

/// Rotation of 90 degrees about Z.
pub(super) const ROTATION_Z: RotationMatrix = RotationMatrix::new(
    openfnv_core::RotationRow::new(0.0, 1.0, 0.0),
    openfnv_core::RotationRow::new(-1.0, 0.0, 0.0),
    openfnv_core::RotationRow::new(0.0, 0.0, 1.0),
);

/// Birth-rate curve choice for a fixture controller.
#[derive(Clone, Copy)]
pub(super) enum RateSpec {
    /// Constant interpolator value.
    Constant {
        /// Interpolated birth rate.
        value: f32,
    },

    /// Interpolator fallback and one key at time zero.
    Keyed {
        /// Fallback value.
        value: f32,

        /// Key value at time zero.
        key: f32,
    },
}

/// Builds a multi-block NIF with a managed string table.
pub(super) struct TestModel {
    /// Unique block type names.
    types: Vec<&'static str>,

    /// Type-table index of each block.
    type_indices: Vec<u16>,

    /// Serialized block bodies in block order.
    bodies: Vec<Vec<u8>>,

    /// Shared string table, starting with the footer root name.
    strings: Vec<String>,
}

impl TestModel {
    /// Starts an empty model with the root name at string index zero.
    pub(super) fn new() -> Self {
        Self {
            types: Vec::new(),
            type_indices: Vec::new(),
            bodies: Vec::new(),
            strings: vec!["Root".to_string()],
        }
    }

    /// Interns a string and returns its table index.
    pub(super) fn string(&mut self, value: &str) -> u32 {
        if let Some(index) = self.strings.iter().position(|item| item == value) {
            return index as u32;
        }

        self.strings.push(value.to_string());

        (self.strings.len() - 1) as u32
    }

    /// Adds one block and returns its block index.
    pub(super) fn add(&mut self, type_name: &'static str, body: Vec<u8>) -> u32 {
        let type_index = match self.types.iter().position(|item| *item == type_name) {
            Some(index) => index,
            None => {
                self.types.push(type_name);

                self.types.len() - 1
            }
        };
        self.type_indices.push(type_index as u16);
        self.bodies.push(body);

        (self.bodies.len() - 1) as u32
    }

    /// Serializes the model with one footer root.
    fn finish(&self, root: u32) -> Vec<u8> {
        let mut bytes = b"Gamebryo File Format, Version 20.2.0.7\n".to_vec();
        push_words(&mut bytes, &[VERSION]);
        bytes.push(1);
        push_words(&mut bytes, &[11, self.bodies.len() as u32, BS_VERSION]);
        push_u8_string(&mut bytes, b"a\0");
        push_u8_string(&mut bytes, b"\0");
        push_u8_string(&mut bytes, b"\0");
        push_u16(&mut bytes, self.types.len() as u16);

        for name in &self.types {
            push_u32_string(&mut bytes, name.as_bytes());
        }

        for index in &self.type_indices {
            push_u16(&mut bytes, *index);
        }

        for body in &self.bodies {
            push_u32(&mut bytes, body.len() as u32);
        }

        push_u32(&mut bytes, self.strings.len() as u32);

        let max_length = self.strings.iter().map(String::len).max().unwrap_or(0) as u32;
        push_u32(&mut bytes, max_length + 1);

        for value in &self.strings {
            push_u32_string(&mut bytes, value.as_bytes());
        }

        push_u32(&mut bytes, 0);

        for body in &self.bodies {
            bytes.extend_from_slice(body);
        }

        push_words(&mut bytes, &[1, root]);

        bytes
    }
}

/// Pushes a sequence of little-endian 32-bit words.
fn push_words(bytes: &mut Vec<u8>, words: &[u32]) {
    for word in words {
        push_u32(bytes, *word);
    }
}

/// Writes a null object name, no extras, and the given controller reference.
fn object_net(body: &mut Vec<u8>, controller: u32) {
    push_words(body, &[u32::MAX, 0, controller]);
}

/// Builds an `NiAVObject` prefix with transform and property references.
pub(super) fn av_prefix(
    controller: u32,
    properties: &[u32],
    translation: Offset,
    rotation: RotationMatrix,
    scale: f32,
) -> Vec<u8> {
    let mut body = Vec::new();
    object_net(&mut body, controller);
    push_u32(&mut body, 0);

    for value in [translation.x, translation.y, translation.z] {
        push_f32(&mut body, value);
    }

    for row in [rotation.first_row, rotation.second_row, rotation.third_row] {
        for value in [row.x, row.y, row.z] {
            push_f32(&mut body, value);
        }
    }

    push_f32(&mut body, scale);
    push_u32(&mut body, properties.len() as u32);

    for property in properties {
        push_u32(&mut body, *property);
    }

    push_u32(&mut body, u32::MAX);

    body
}

/// Adds a node block with children and an optional billboard mode.
pub(super) fn add_node(
    model: &mut TestModel,
    type_name: &'static str,
    prefix: Vec<u8>,
    children: &[u32],
    billboard_mode: Option<u16>,
) -> u32 {
    let mut body = prefix;
    push_u32(&mut body, children.len() as u32);

    for child in children {
        push_u32(&mut body, *child);
    }

    push_u32(&mut body, 0);

    if let Some(mode) = billboard_mode {
        push_u16(&mut body, mode);
    }

    model.add(type_name, body)
}

/// Adds a shape block with one geometry-data reference.
pub(super) fn add_shape(model: &mut TestModel, type_name: &'static str, data: u32) -> u32 {
    let mut body = av_prefix(u32::MAX, &[], Offset::ZERO, IDENTITY_ROTATION, 1.0);
    push_words(&mut body, &[data, u32::MAX, 0, 0]);
    body.push(0);

    model.add(type_name, body)
}

/// Adds a particle system with its object prefix and modifier list.
pub(super) fn add_system(
    model: &mut TestModel,
    type_name: &'static str,
    controller: u32,
    texture: u32,
    world_space: bool,
    modifiers: &[u32],
) -> u32 {
    let mut body = av_prefix(controller, &[texture], Offset::ZERO, IDENTITY_ROTATION, 1.0);
    push_words(&mut body, &[u32::MAX, u32::MAX, 0, 0]);
    body.push(0);
    body.push(u8::from(world_space));
    push_u32(&mut body, modifiers.len() as u32);

    for modifier in modifiers {
        push_u32(&mut body, *modifier);
    }

    model.add(type_name, body)
}

/// Adds a one-triangle `NiTriShapeData` block.
pub(super) fn add_triangle_geometry(model: &mut TestModel) -> u32 {
    let mut body = Vec::new();
    push_words(&mut body, &[0]);
    push_u16(&mut body, 3);
    body.extend_from_slice(&[0, 0, 1]);

    for point in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        for value in point {
            push_f32(&mut body, value);
        }
    }

    push_u16(&mut body, 1);
    body.push(0);

    for value in [0.5f32, 0.5, 0.0, 2.0] {
        push_f32(&mut body, value);
    }

    body.push(0);

    for uv in [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0]] {
        push_f32(&mut body, uv[0]);
        push_f32(&mut body, uv[1]);
    }

    push_u16(&mut body, 0);
    push_u32(&mut body, u32::MAX);
    push_u16(&mut body, 1);
    push_u32(&mut body, 3);
    body.push(1);
    push_u16(&mut body, 0);
    push_u16(&mut body, 1);
    push_u16(&mut body, 2);
    push_u16(&mut body, 0);

    model.add("NiTriShapeData", body)
}

/// Adds a no-lighting property naming one texture.
pub(super) fn add_texture(model: &mut TestModel, texture: &str) -> u32 {
    let mut body = Vec::new();
    object_net(&mut body, u32::MAX);
    push_u16(&mut body, 1);
    push_words(&mut body, &[33, 0x8200_0108, 0]);
    push_f32(&mut body, 1.0);
    push_u32(&mut body, 3);
    push_u32_string(&mut body, texture.as_bytes());

    model.add("BSShaderNoLightingProperty", body)
}

/// Writes the common `NiPSysModifier` prefix.
pub(super) fn modifier_prefix(body: &mut Vec<u8>, name: u32) {
    push_words(body, &[name, 1000, 0]);
    body.push(1);
}

/// Writes the shared emitter fields.
fn emitter_fields(body: &mut Vec<u8>, speed: f32, speed_variation: f32, life_span: f32) {
    for value in [
        speed,
        speed_variation,
        0.0,
        std::f32::consts::PI,
        0.0,
        std::f32::consts::TAU,
    ] {
        push_f32(body, value);
    }

    for value in [1.0f32, 1.0, 1.0, 1.0, 32.0, 0.0, life_span, 0.0] {
        push_f32(body, value);
    }
}

/// Adds an emitter controller backed by a constant or keyed interpolator.
pub(super) fn add_controller(model: &mut TestModel, modifier_name: u32, rate: RateSpec) -> u32 {
    let interpolator = match rate {
        RateSpec::Constant { value } => {
            let mut body = Vec::new();
            push_f32(&mut body, value);
            push_u32(&mut body, u32::MAX);

            model.add("NiFloatInterpolator", body)
        }
        RateSpec::Keyed { value, key } => {
            let mut data = Vec::new();
            push_words(&mut data, &[1, 1]);
            push_f32(&mut data, 0.0);
            push_f32(&mut data, key);

            let data = model.add("NiFloatData", data);
            let mut body = Vec::new();
            push_f32(&mut body, value);
            push_u32(&mut body, data);

            model.add("NiFloatInterpolator", body)
        }
    };
    let mut body = Vec::new();
    push_words(&mut body, &[u32::MAX]);
    push_u16(&mut body, 0x0048);
    push_f32(&mut body, 1.0);
    push_f32(&mut body, 0.0);
    push_f32(&mut body, 0.0);
    push_f32(&mut body, 1.0);
    push_words(&mut body, &[0, interpolator, modifier_name, u32::MAX]);

    model.add("NiPSysEmitterCtlr", body)
}

/// Adds a box emitter modifier.
pub(super) fn add_box_emitter(
    model: &mut TestModel,
    name: u32,
    object: u32,
    dimensions: Extents,
    life_span: f32,
) -> u32 {
    let mut body = Vec::new();
    modifier_prefix(&mut body, name);
    emitter_fields(&mut body, 3.0, 0.0, life_span);
    push_u32(&mut body, object);

    for value in [dimensions.x, dimensions.y, dimensions.z] {
        push_f32(&mut body, value);
    }

    model.add("NiPSysBoxEmitter", body)
}

/// Adds a sphere or cylinder emitter modifier.
fn add_radial_emitter(
    model: &mut TestModel,
    type_name: &'static str,
    name: u32,
    object: u32,
    radius: f32,
    height: Option<f32>,
    life_span: f32,
) -> u32 {
    let mut body = Vec::new();
    modifier_prefix(&mut body, name);
    emitter_fields(&mut body, 2.0, 0.0, life_span);
    push_u32(&mut body, object);
    push_f32(&mut body, radius);

    if let Some(height) = height {
        push_f32(&mut body, height);
    }

    model.add(type_name, body)
}

/// Adds a sphere emitter modifier.
pub(super) fn add_sphere_emitter(
    model: &mut TestModel,
    name: u32,
    object: u32,
    radius: f32,
    life_span: f32,
) -> u32 {
    add_radial_emitter(
        model,
        "NiPSysSphereEmitter",
        name,
        object,
        radius,
        None,
        life_span,
    )
}

/// Adds a cylinder emitter modifier.
pub(super) fn add_cylinder_emitter(
    model: &mut TestModel,
    name: u32,
    object: u32,
    radius: f32,
    height: f32,
    life_span: f32,
) -> u32 {
    add_radial_emitter(
        model,
        "NiPSysCylinderEmitter",
        name,
        object,
        radius,
        Some(height),
        life_span,
    )
}

/// Adds a rotation modifier.
pub(super) fn add_rotation(model: &mut TestModel, name: u32, speed: f32) -> u32 {
    let mut body = Vec::new();
    modifier_prefix(&mut body, name);

    for value in [speed, 0.0f32, 0.0, 0.0] {
        push_f32(&mut body, value);
    }

    body.extend_from_slice(&[0, 0]);

    for value in [0.0f32, 0.0, 1.0] {
        push_f32(&mut body, value);
    }

    model.add("NiPSysRotationModifier", body)
}

/// Adds a mesh update modifier.
pub(super) fn add_mesh_update(model: &mut TestModel, name: u32, mesh: u32) -> u32 {
    let mut body = Vec::new();
    modifier_prefix(&mut body, name);
    push_words(&mut body, &[1, mesh]);

    model.add("NiPSysMeshUpdateModifier", body)
}

/// Adds a mesh emitter modifier.
pub(super) fn add_mesh_emitter(model: &mut TestModel, name: u32, mesh: u32) -> u32 {
    let mut body = Vec::new();
    modifier_prefix(&mut body, name);
    emitter_fields(&mut body, 5.0, 0.0, 2.0);
    push_words(&mut body, &[1, mesh, 0, 3]);

    for value in [0.0f32, 0.0, 1.0] {
        push_f32(&mut body, value);
    }

    model.add("NiPSysMeshEmitter", body)
}

/// Adds a root `BSFadeNode` and serializes the model.
pub(super) fn finish_with_root(model: &mut TestModel, children: &[u32]) -> Vec<u8> {
    let prefix = av_prefix(u32::MAX, &[], Offset::ZERO, IDENTITY_ROTATION, 1.0);
    let root = add_node(model, "BSFadeNode", prefix, children, None);

    model.finish(root)
}

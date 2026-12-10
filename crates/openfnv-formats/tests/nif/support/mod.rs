//! Synthetic NIF header and object builders shared by the tests.

mod collision;
mod mesh;
mod properties;

pub use collision::{
    BodyFixture, add_collision_object, add_inactive_collision_object, add_phantom_object,
    body_body, box_shape_body, capsule_shape_body, convex_list_shape_body, convex_vertices_body,
    cylinder_shape_body, list_shape_body, mopp_body, packed_data_body, packed_shape_body,
    sphere_shape_body, strip_shape_body, transform_shape_body,
};
pub use mesh::{
    add_shape, add_shape_data, add_shape_using_data, add_strip_shape, bare_triangle_fixture,
    quad_fixture, square_fixture, strip_data_body, triangle_fixture,
};
pub use properties::{
    alpha_body, material_property_body, no_lighting_body, shader_pp_body, source_texture_body,
    stencil_body, texture_set_body, texturing_property_body, zbuffer_body,
};

/// A transform written in file order.
pub struct TestTransform {
    /// Translation vector.
    pub translation: [f32; 3],

    /// Nine rotation floats in file order.
    pub rotation: [f32; 9],

    /// Uniform scale.
    pub scale: f32,
}

impl Default for TestTransform {
    fn default() -> Self {
        Self {
            translation: [0.0, 0.0, 0.0],
            rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            scale: 1.0,
        }
    }
}

/// Builder for a complete synthetic NIF.
pub struct NifBuilder {
    version: u32,
    endian: u8,
    user_version: u32,
    bs_version: u32,
    blocks: Vec<TestBlock>,
    type_names: Vec<String>,
    strings: Vec<String>,
}

struct TestBlock {
    type_name: String,
    body: Vec<u8>,
    skipped: bool,
}

impl Default for NifBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl NifBuilder {
    /// Builds a valid 20.2.0.7, user-version 11, BS-version 34 file.
    pub fn new() -> Self {
        Self {
            version: 0x1402_0007,
            endian: 1,
            user_version: 11,
            bs_version: 34,
            blocks: Vec::new(),
            type_names: Vec::new(),
            strings: Vec::new(),
        }
    }

    /// Returns a builder with a different BS version.
    pub fn with_bs_version(mut self, version: u32) -> Self {
        self.bs_version = version;
        self
    }

    /// Returns a builder with a different file version.
    pub fn with_version(mut self, version: u32) -> Self {
        self.version = version;
        self
    }

    /// Returns a builder with a different endian flag.
    pub fn with_endian(mut self, endian: u8) -> Self {
        self.endian = endian;
        self
    }

    /// Returns a builder with a different user version.
    pub fn with_user_version(mut self, version: u32) -> Self {
        self.user_version = version;
        self
    }

    /// Adds a fixed string and returns its table index.
    pub fn intern(&mut self, text: &str) -> u32 {
        if let Some(index) = self.strings.iter().position(|existing| existing == text) {
            return index as u32;
        }

        let index = self.strings.len() as u32;
        self.strings.push(text.to_string());
        index
    }

    /// Adds a block and returns its index.
    pub fn add(&mut self, type_name: &str, body: Vec<u8>) -> u32 {
        self.add_with_skip(type_name, body, false)
    }

    /// Adds a block with the skip bit set and returns its index.
    pub fn add_skipped(&mut self, type_name: &str, body: Vec<u8>) -> u32 {
        self.add_with_skip(type_name, body, true)
    }

    fn add_with_skip(&mut self, type_name: &str, body: Vec<u8>, skipped: bool) -> u32 {
        if !self.type_names.iter().any(|name| name == type_name) {
            self.type_names.push(type_name.to_string());
        }

        let id = self.blocks.len() as u32;
        self.blocks.push(TestBlock {
            type_name: type_name.to_string(),
            body,
            skipped,
        });

        id
    }

    /// Builds the file bytes with the given footer roots.
    pub fn build(&self, roots: &[u32]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"Gamebryo File Format, Version 20.2.0.7\n");
        bytes.extend_from_slice(&self.version.to_le_bytes());
        bytes.push(self.endian);
        bytes.extend_from_slice(&self.user_version.to_le_bytes());
        bytes.extend_from_slice(&(self.blocks.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&self.bs_version.to_le_bytes());
        bytes.extend_from_slice(&[0u8; 3]);

        write_type_names(&mut bytes, &self.type_names);
        write_type_indices(&mut bytes, &self.blocks, &self.type_names);
        write_sizes(&mut bytes, &self.blocks);
        write_strings(&mut bytes, &self.strings);

        bytes.extend_from_slice(&0u32.to_le_bytes());

        for block in &self.blocks {
            bytes.extend_from_slice(&block.body);
        }

        bytes.extend_from_slice(&(roots.len() as u32).to_le_bytes());

        for root in roots {
            bytes.extend_from_slice(&root.to_le_bytes());
        }

        bytes
    }
}

/// Writes the type-name table.
fn write_type_names(bytes: &mut Vec<u8>, names: &[String]) {
    bytes.extend_from_slice(&(names.len() as u16).to_le_bytes());

    for name in names {
        bytes.extend_from_slice(&(name.len() as u32).to_le_bytes());
        bytes.extend_from_slice(name.as_bytes());
    }
}

/// Writes one type index per block.
fn write_type_indices(bytes: &mut Vec<u8>, blocks: &[TestBlock], names: &[String]) {
    const SKIP_FLAG: u16 = 0x8000;

    for block in blocks {
        let index = names
            .iter()
            .position(|name| name == &block.type_name)
            .expect("type name should exist") as u16;
        let raw = if block.skipped {
            index | SKIP_FLAG
        } else {
            index
        };
        bytes.extend_from_slice(&raw.to_le_bytes());
    }
}

/// Writes one body size per block.
fn write_sizes(bytes: &mut Vec<u8>, blocks: &[TestBlock]) {
    for block in blocks {
        bytes.extend_from_slice(&(block.body.len() as u32).to_le_bytes());
    }
}

/// Writes the fixed-string table and its allocation hint.
fn write_strings(bytes: &mut Vec<u8>, strings: &[String]) {
    let max = strings.iter().map(String::len).max().unwrap_or(0);

    bytes.extend_from_slice(&(strings.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&(max as u32).to_le_bytes());

    for text in strings {
        bytes.extend_from_slice(&(text.len() as u32).to_le_bytes());
        bytes.extend_from_slice(text.as_bytes());
    }
}

/// Writes the `NiObjectNET` prefix shared by properties.
pub fn property_prefix(builder: &mut NifBuilder) -> Vec<u8> {
    let _name = builder.intern("");
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());

    bytes
}

/// Writes the `NiAVObject` prefix shared by nodes and shapes.
pub fn object_prefix(
    builder: &NifBuilder,
    name: Option<u32>,
    transform: &TestTransform,
    properties: &[u32],
) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&name.unwrap_or(u32::MAX).to_le_bytes());
    bytes.extend_from_slice(&0u32.to_le_bytes());
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());

    if builder.bs_version > 26 {
        bytes.extend_from_slice(&0u32.to_le_bytes());
    } else {
        bytes.extend_from_slice(&0u16.to_le_bytes());
    }

    write_transform(&mut bytes, transform);
    bytes.extend_from_slice(&(properties.len() as u32).to_le_bytes());
    write_refs(&mut bytes, properties);
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());

    bytes
}

/// Builds a node body.
pub fn node_body(
    builder: &NifBuilder,
    name: Option<u32>,
    transform: &TestTransform,
    children: &[u32],
    properties: &[u32],
) -> Vec<u8> {
    let mut bytes = object_prefix(builder, name, transform, properties);
    bytes.extend_from_slice(&(children.len() as u32).to_le_bytes());
    write_refs(&mut bytes, children);
    bytes.extend_from_slice(&0u32.to_le_bytes());

    bytes
}

/// Adds a plain node and returns its index.
pub fn add_node(builder: &mut NifBuilder, children: &[u32], properties: &[u32]) -> u32 {
    add_named_node(
        builder,
        None,
        &TestTransform::default(),
        children,
        properties,
    )
}

/// Adds a named node with an explicit transform.
pub fn add_named_node(
    builder: &mut NifBuilder,
    name: Option<u32>,
    transform: &TestTransform,
    children: &[u32],
    properties: &[u32],
) -> u32 {
    let body = node_body(builder, name, transform, children, properties);

    builder.add("NiNode", body)
}

/// Builds a shape body.
pub fn shape_body(
    builder: &NifBuilder,
    name: Option<u32>,
    transform: &TestTransform,
    data: Option<u32>,
    properties: &[u32],
) -> Vec<u8> {
    let mut bytes = object_prefix(builder, name, transform, properties);
    bytes.extend_from_slice(&data.unwrap_or(u32::MAX).to_le_bytes());
    bytes.extend_from_slice(&u32::MAX.to_le_bytes());

    bytes
}

/// Writes a transform in file order.
fn write_transform(bytes: &mut Vec<u8>, transform: &TestTransform) {
    write_floats(bytes, &transform.translation);
    write_floats(bytes, &transform.rotation);
    bytes.extend_from_slice(&transform.scale.to_le_bytes());
}

/// Writes a float slice.
pub(crate) fn write_floats(bytes: &mut Vec<u8>, values: &[f32]) {
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
}

/// Writes a list of block references.
fn write_refs(bytes: &mut Vec<u8>, references: &[u32]) {
    for reference in references {
        bytes.extend_from_slice(&reference.to_le_bytes());
    }
}

//! First pass: turn known block bodies into typed intermediate data.

use std::collections::BTreeMap;

use super::super::block::{BlockType, MaterialKind, ShapeKind, StateKind, TextureKind};
use super::super::error::{NifWarning, Result};
use super::super::header::NifHeader;
use super::super::math::Transform;
use super::super::reader::Cursor;
use super::super::table::BlockTable;
use super::super::types::{BlockId, NifMesh, NifSegment};
use super::geometry;
use super::material::{self, ParsedMaterialData};
use super::object::read_av_object;

/// A group node before reference validation and world transforms.
pub(crate) struct ParsedNode {
    /// Resolved object name.
    pub(crate) name: String,

    /// Local transform.
    pub(crate) transform: Transform,

    /// Child references.
    pub(crate) children: Vec<Option<BlockId>>,

    /// Property references.
    pub(crate) properties: Vec<Option<BlockId>>,
}

/// A shape before material resolution.
pub(crate) struct ParsedShape {
    /// Resolved object name.
    pub(crate) name: String,

    /// Local transform.
    pub(crate) transform: Transform,

    /// Geometry-data reference.
    pub(crate) data: Option<BlockId>,

    /// Property references.
    pub(crate) properties: Vec<Option<BlockId>>,

    /// Cell segments for a segmented shape.
    pub(crate) segments: Vec<NifSegment>,
}

/// Everything extracted before the scene graph is assembled.
#[derive(Default)]
pub(crate) struct ParsedContents {
    /// Parsed nodes.
    pub(crate) nodes: BTreeMap<BlockId, ParsedNode>,

    /// Parsed shapes.
    pub(crate) shapes: BTreeMap<BlockId, ParsedShape>,

    /// Expanded meshes keyed by data block.
    pub(crate) meshes: BTreeMap<BlockId, NifMesh>,

    /// Parsed material and state properties.
    pub(crate) materials: ParsedMaterialData,

    /// Recoverable problems found during the first pass.
    pub(crate) warnings: Vec<NifWarning>,
}

impl ParsedContents {
    /// Parses every supported block in the table.
    pub(crate) fn parse(header: &NifHeader, table: &BlockTable) -> Result<Self> {
        let mut contents = Self::default();

        for block in table.raw_blocks() {
            if block.skipped {
                continue;
            }

            let mut cursor = Cursor::new(block.body, block.offset);
            contents.parse_block(
                header,
                table,
                block.id,
                block.kind,
                block.type_name,
                &mut cursor,
            )?;
        }

        Ok(contents)
    }

    /// Parses one block body.
    fn parse_block(
        &mut self,
        header: &NifHeader,
        table: &BlockTable,
        id: BlockId,
        kind: BlockType,
        type_name: &str,
        cursor: &mut Cursor<'_>,
    ) -> Result<()> {
        match kind {
            BlockType::Node { .. } => {
                let node = parse_node(cursor, header.bs_version, table)?;
                self.nodes.insert(id, node);
            }
            BlockType::Shape { kind } => {
                let shape = parse_shape(cursor, header.bs_version, table, kind)?;
                self.shapes.insert(id, shape);
            }
            BlockType::ShapeData { kind } => {
                let mesh = geometry::parse(kind, cursor)?;
                self.meshes.insert(id, mesh);
            }
            BlockType::Material { kind } => self.parse_material(id, kind, cursor)?,
            BlockType::Texture { kind } => self.parse_texture(id, kind, cursor, table)?,
            BlockType::State { kind } => self.parse_state(id, kind, cursor)?,
            BlockType::Collision => {}
            BlockType::Other => self.warnings.push(NifWarning::UnknownBlock {
                block: id,
                type_name: type_name.to_string(),
                offset: cursor.position(),
            }),
        }

        Ok(())
    }

    /// Parses a material or shader property.
    fn parse_material(
        &mut self,
        id: BlockId,
        kind: MaterialKind,
        cursor: &mut Cursor<'_>,
    ) -> Result<()> {
        match kind {
            MaterialKind::MaterialProperty => {
                let data = material::material_property(cursor)?;
                self.materials.material_properties.insert(id, data);
            }
            MaterialKind::TexturingProperty => {
                let data = material::texturing_property(cursor)?;
                self.materials.texturing_properties.insert(id, data);
            }
            MaterialKind::ShaderPpLighting => {
                let data = material::shader_pp(cursor)?;
                self.materials.shader_pp.insert(id, data);
            }
            MaterialKind::ShaderNoLighting => {
                let data = material::no_lighting(cursor)?;
                self.materials.shader_no_lighting.insert(id, data);
            }
        }

        Ok(())
    }

    /// Parses a texture or texture-set block.
    fn parse_texture(
        &mut self,
        id: BlockId,
        kind: TextureKind,
        cursor: &mut Cursor<'_>,
        table: &BlockTable,
    ) -> Result<()> {
        match kind {
            TextureKind::SourceTexture => {
                let path = material::source_texture(cursor, table)?;
                self.materials.source_textures.insert(id, path);
            }
            TextureKind::ShaderTextureSet => {
                let paths = material::texture_set(cursor)?;
                self.materials.texture_sets.insert(id, paths);
            }
        }

        Ok(())
    }

    /// Parses a render-state property.
    fn parse_state(&mut self, id: BlockId, kind: StateKind, cursor: &mut Cursor<'_>) -> Result<()> {
        match kind {
            StateKind::Alpha => {
                let state = material::alpha(cursor)?;
                self.materials.alpha.insert(id, state);
            }
            StateKind::Stencil => {
                let state = material::stencil(cursor)?;
                self.materials.stencil.insert(id, state);
            }
            StateKind::Specular => {
                let enabled = material::specular(cursor)?;
                self.materials.specular.insert(id, enabled);
            }
            StateKind::Shade => {
                let mode = material::shade(cursor)?;
                self.materials.shade.insert(id, mode);
            }
            StateKind::ZBuffer => {
                let state = material::zbuffer(cursor)?;
                self.materials.depth.insert(id, state);
            }
            StateKind::Culling | StateKind::Wireframe => {}
        }

        Ok(())
    }
}

/// Parses a node's children after its `NiAVObject` prefix.
fn parse_node(cursor: &mut Cursor<'_>, bs_version: u32, table: &BlockTable) -> Result<ParsedNode> {
    let object = read_av_object(cursor, bs_version)?;
    let child_count = cursor.read_u32()?;
    let mut children = Vec::new();

    for _ in 0..child_count {
        children.push(cursor.read_ref()?);
    }

    Ok(ParsedNode {
        name: object_name(object.name, table),
        transform: object.transform,
        children,
        properties: object.properties,
    })
}

/// Parses a shape's data and skin references after its `NiAVObject` prefix.
fn parse_shape(
    cursor: &mut Cursor<'_>,
    bs_version: u32,
    table: &BlockTable,
    kind: ShapeKind,
) -> Result<ParsedShape> {
    let object = read_av_object(cursor, bs_version)?;
    let data = cursor.read_ref()?;
    let _skin_instance = cursor.read_ref()?;
    let mut segments = Vec::new();

    if kind == ShapeKind::SegmentedTriShape {
        // FO3/FNV `MaterialData` is nine bytes for the shipped LOD shapes.
        cursor.skip(9)?;

        let count = cursor.read_u32()?;

        for _ in 0..count {
            segments.push(NifSegment {
                flags: cursor.read_u8()?,
                start: cursor.read_u32()?,
                count: cursor.read_u32()?,
            });
        }
    }

    Ok(ParsedShape {
        name: object_name(object.name, table),
        transform: object.transform,
        data,
        properties: object.properties,
        segments,
    })
}

/// Resolves a fixed-string index to a name, using an empty string on a miss.
fn object_name(index: Option<u32>, table: &BlockTable) -> String {
    table.fixed_string(index).unwrap_or("").to_string()
}

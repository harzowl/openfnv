//! Sky shader property fields used by the atmosphere, cloud and star models.

use crate::materials::read_shader_block;
use crate::prelude::*;

/// Fields serialized in a `SkyShaderProperty` block.
///
/// The colour, blend value and layer index are runtime fields in the engine;
/// the serialized block carries the shader flags, the texture path and the sky
/// property kind.
#[derive(Debug, Clone, PartialEq)]
pub struct SkyShader {
    /// Property flags shared by Bethesda shader properties.
    pub property_flags: u16,

    /// Raw shader-type code; sky properties use the sky shader type.
    pub shader_type: u32,

    /// First shader flag word from `SkyShaderProperty`.
    ///
    /// The bit meanings are format-specific and are not decoded here.
    pub shader_flags: u32,

    /// Second shader flag word from `SkyShaderProperty`.
    ///
    /// Carries the additional shader feature bits alongside `shader_flags`.
    pub second_shader_flags: u32,

    /// Environment-map scale inherited from `BSShaderProperty`.
    pub environment_scale: f32,

    /// Sky shader mode word serialized before the texture path.
    pub sky_type: u32,

    /// Texture path from the NIF property, empty when the property is procedural.
    pub texture: String,

    /// Sky property kind: 2 atmosphere, 3 cloud layer, 5 stars.
    pub kind: u32,
}

impl Nif {
    /// Parses a `SkyShaderProperty`; returns `None` for another block type.
    pub fn parse_sky_shader(&self, block: Block) -> Result<Option<SkyShader>> {
        let Some(shader_block) = read_shader_block(self, block, BlockKind::SkyShaderProperty)?
        else {
            return Ok(None);
        };
        let mut cursor = shader_block.cursor;
        let header = shader_block.header;

        let sky_type = cursor.u32()?;
        let encoded = cursor.string_u32()?;
        let texture = decode_text(encoded.bytes, encoded.prefix_offset)?;
        let kind = cursor.u32()?;

        Ok(Some(SkyShader {
            property_flags: header.property_flags,
            shader_type: header.shader_type,
            shader_flags: header.shader_flags,
            second_shader_flags: header.second_shader_flags,
            environment_scale: header.environment_scale,
            sky_type,
            texture,
            kind,
        }))
    }
}

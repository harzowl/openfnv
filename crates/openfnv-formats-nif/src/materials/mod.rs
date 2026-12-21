//! Shader, texture-set and material properties.

pub(crate) mod properties;
pub(crate) mod sky;
pub(crate) mod texturing;

use crate::cursor::LENGTH_PREFIX_BYTES;
use crate::prelude::*;

/// Fields decoded from a `BSShaderPPLightingProperty` block.
#[derive(Debug, Clone, PartialEq)]
pub struct Shader {
    /// Property flags that precede the shader fields.
    pub property_flags: u16,

    /// Raw shader-type code; only known codes are mapped to a renderer shader
    /// model.
    pub kind: u32,

    /// First shader flag word from `BSShaderPPLightingProperty`.
    ///
    /// The bit meanings are format-specific and are not decoded here.
    pub flags: u32,

    /// Second shader flag word from `BSShaderPPLightingProperty`.
    ///
    /// Carries the additional shader feature bits alongside `flags`.
    pub second_shader_flags: u32,

    /// Scale applied to environment-map coordinates.
    pub environment_scale: f32,

    /// NIF clamp-mode code; not yet mapped to a renderer sampler mode.
    pub clamp_mode: u32,

    /// Block reference to the texture set, when present.
    ///
    /// `None` means the shader property has no texture-set link.
    pub texture_set: Option<u32>,

    /// Raw float strength passed directly to the refraction shader.
    pub refraction_strength: f32,

    /// Integer frame period for refraction animation.
    ///
    /// The shader property stores this as an integer; the script assignment
    /// path truncates a float argument to an integer before storing it.
    pub refraction_fire_period: i32,

    /// Maximum parallax passes requested by the shader.
    pub parallax_max_passes: f32,

    /// Depth scale applied to parallax offset.
    pub parallax_scale: f32,
}

/// Scalar shading factors decoded from a `NiMaterialProperty` block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShadingFactors {
    /// Specular exponent from `NiMaterialProperty`.
    pub glossiness: f32,

    /// Opacity from `NiMaterialProperty`, before the shader alpha test.
    pub alpha: f32,

    /// Multiplier applied to the emissive colour.
    pub emissive_multiplier: f32,
}

/// Fields decoded from a `NiMaterialProperty` block.
#[derive(Debug, Clone, PartialEq)]
pub struct MaterialProperty {
    /// Specular colour from `NiMaterialProperty`; three floats, not packed
    /// bytes.
    pub specular: Rgb,

    /// Emissive colour from `NiMaterialProperty`; three floats.
    pub emissive: Rgb,

    /// Scalar glossiness, opacity and emissive multiplier.
    pub shading: ShadingFactors,
}

/// Texture paths decoded from a `BSShaderTextureSet` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextureSet {
    /// Texture paths in slot order.
    pub paths: Vec<String>,
}

/// Shader fields shared by Bethesda shader-property blocks.
pub(crate) struct ShaderHeader {
    /// Property flags that precede the shader fields.
    pub(crate) property_flags: u16,

    /// Raw shader-type code from the shader property header.
    ///
    /// Only known codes are mapped to renderer shader models; unknown values
    /// stay available for diagnostics.
    pub(crate) shader_type: u32,

    /// First shader flag word from the shader property header.
    ///
    /// The bit meanings are format-specific and are not decoded here.
    pub(crate) shader_flags: u32,

    /// Second shader flag word from the shader property header.
    ///
    /// Carries the additional shader feature bits alongside `shader_flags`.
    pub(crate) second_shader_flags: u32,

    /// Scale applied to environment-map coordinates.
    pub(crate) environment_scale: f32,
}

/// Shader header and cursor positioned after the shared shader fields.
pub(crate) struct ShaderBlock<'a> {
    /// Cursor left at the first shader-specific field after the header.
    pub(crate) cursor: Cursor<'a>,

    /// Shared shader fields decoded from the block prefix.
    pub(crate) header: ShaderHeader,
}

impl ShaderHeader {
    /// Reads the object prefix and the shader fields common to NIF shader blocks.
    pub(crate) fn read(cursor: &mut Cursor<'_>, nif: &Nif) -> Result<Self> {
        read_object_net(cursor, nif)?;

        let property_flags = cursor.u16()?;
        let shader_type = cursor.u32()?;
        let shader_flags = cursor.u32()?;
        let second_shader_flags = cursor.u32()?;
        let environment_scale = cursor.f32()?;

        Ok(Self {
            property_flags,
            shader_type,
            shader_flags,
            second_shader_flags,
            environment_scale,
        })
    }
}

impl<'a> ShaderBlock<'a> {
    /// Opens a shader block of the expected kind and reads its shared header.
    pub(crate) fn read(nif: &'a Nif, block: Block, expected: BlockKind) -> Result<Option<Self>> {
        if nif.block_kind(block) != Some(expected) {
            return Ok(None);
        }

        let mut cursor = Cursor::start(nif.block_body(block));
        let header = ShaderHeader::read(&mut cursor, nif)?;

        Ok(Some(Self { cursor, header }))
    }
}

impl Nif {
    /// Parses a `BSShaderPPLightingProperty`; returns `None` for another block type.
    pub fn parse_shader(&self, block: Block) -> Result<Option<Shader>> {
        let Some(shader_block) = ShaderBlock::read(self, block, BlockKind::ShaderLightingProperty)?
        else {
            return Ok(None);
        };
        let mut cursor = shader_block.cursor;
        let header = shader_block.header;

        let clamp_mode = cursor.u32()?;
        let texture_set = optional_ref(&mut cursor, self)?;
        let refraction_strength = cursor.f32()?;
        let refraction_fire_period = cursor.u32()? as i32;
        let parallax_max_passes = cursor.f32()?;
        let parallax_scale = cursor.f32()?;

        Ok(Some(Shader {
            property_flags: header.property_flags,
            kind: header.shader_type,
            flags: header.shader_flags,
            second_shader_flags: header.second_shader_flags,
            environment_scale: header.environment_scale,
            clamp_mode,
            texture_set,
            refraction_strength,
            refraction_fire_period,
            parallax_max_passes,
            parallax_scale,
        }))
    }

    /// Parses a `NiMaterialProperty`; returns `None` for another block type.
    pub fn parse_material_property(&self, block: Block) -> Result<Option<MaterialProperty>> {
        if self.block_kind(block) != Some(BlockKind::MaterialProperty) {
            return Ok(None);
        }

        let mut cursor = Cursor::start(self.block_body(block));
        read_object_net(&mut cursor, self)?;

        let specular_components = Components::read(&mut cursor)?;
        let specular = Rgb::new(
            specular_components.x,
            specular_components.y,
            specular_components.z,
        );
        let emissive_components = Components::read(&mut cursor)?;
        let emissive = Rgb::new(
            emissive_components.x,
            emissive_components.y,
            emissive_components.z,
        );
        let glossiness = cursor.f32()?;
        let alpha = cursor.f32()?;
        let emissive_multiplier = cursor.f32()?;

        Ok(Some(MaterialProperty {
            specular,
            emissive,
            shading: ShadingFactors {
                glossiness,
                alpha,
                emissive_multiplier,
            },
        }))
    }

    /// Parses a `BSShaderTextureSet`; returns `None` for another block type.
    pub fn parse_texture_set(&self, block: Block) -> Result<Option<TextureSet>> {
        if self.block_kind(block) != Some(BlockKind::ShaderTextureSet) {
            return Ok(None);
        }

        let mut cursor = Cursor::start(self.block_body(block));
        let count = cursor.u32()? as usize;
        cursor.ensure_count(count, LENGTH_PREFIX_BYTES)?;

        let mut paths = Vec::with_capacity(count);

        for _ in 0..count {
            let encoded = cursor.string_u32()?;
            paths.push(decode_text(encoded.bytes, encoded.prefix_offset)?);
        }

        Ok(Some(TextureSet { paths }))
    }
}

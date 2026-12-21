//! Legacy texturing and no-lighting material properties.

use crate::materials::{TextureSet, read_shader_block};
use crate::prelude::*;

/// Padding after a source reference when a texture transform follows.
const TEXTURE_TRANSFORM_BYTES: usize = 32;

/// Size of the `FormatPrefs` block in `NiSourceTexture`.
const SOURCE_TEXTURE_FORMAT_PREFS_BYTES: usize = 12;

/// Number of floats in a 2x2 texture matrix.
const MATRIX22_FLOATS: usize = 4;

/// Legacy texturing map slot indices.
#[repr(u32)]
enum TextureSlot {
    /// Slot where the bump map becomes present.
    Bump = 5,

    /// Slot where the normal map becomes present.
    Normal = 6,

    /// Slot where the parallax map becomes present.
    Parallax = 7,

    /// First of the four decal slots.
    DecalFirst = 8,
}

impl TextureSlot {
    /// Returns the slot index in the legacy map list.
    const fn index(self) -> u32 {
        self as u32
    }
}

/// Number of decal slots.
const DECAL_COUNT: u32 = 4;

/// Presence byte at the start of one legacy shader-map slot.
const SHADER_MAP_PRESENCE_BYTES: usize = 1;

/// Fields decoded from a `BSShaderNoLightingProperty` block.
#[derive(Debug, Clone, PartialEq)]
pub struct NoLightingProperty {
    /// Shared shader property flags.
    pub property_flags: u16,

    /// Raw shader-type code from `BSShaderNoLightingProperty`.
    ///
    /// Only known codes are mapped to renderer shader models; unknown values
    /// stay available for diagnostics.
    pub shader_type: u32,

    /// First shader flag word from `BSShaderNoLightingProperty`.
    ///
    /// The bit meanings are format-specific and are not decoded here.
    pub shader_flags: u32,

    /// Second shader flag word from `BSShaderNoLightingProperty`.
    ///
    /// Carries the additional shader feature bits alongside `shader_flags`.
    pub second_shader_flags: u32,

    /// Environment-map scale inherited from the shader property.
    pub environment_scale: f32,

    /// NIF clamp-mode code.
    pub clamp_mode: u32,

    /// Length-prefixed texture path stored in the block, when non-empty.
    pub texture: Option<String>,
}

/// File path decoded from a `NiSourceTexture` block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceTexture {
    /// Fixed-string texture path, when the block names one.
    pub path: Option<String>,
}

/// Texture paths decoded from a legacy `NiTexturingProperty` block.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TexturingProperty {
    /// Diffuse/base map path.
    pub base: Option<String>,

    /// Normal/gloss map path.
    pub normal: Option<String>,

    /// Glow map path from the fifth legacy map slot.
    ///
    /// `None` when the slot is absent or the property does not include it.
    pub glow: Option<String>,

    /// Height or bump map path.
    pub height: Option<String>,
}

impl TexturingProperty {
    /// Converts the legacy maps into the shared texture-set slot layout.
    #[must_use]
    pub(crate) fn into_texture_set(self) -> TextureSet {
        TextureSet {
            paths: vec![
                self.base.unwrap_or_default(),
                self.normal.unwrap_or_default(),
                self.glow.unwrap_or_default(),
                self.height.unwrap_or_default(),
                String::new(),
                String::new(),
            ],
        }
    }
}

impl Nif {
    /// Parses a `BSShaderNoLightingProperty`; returns `None` for another block type.
    pub fn parse_no_lighting_property(&self, block: Block) -> Result<Option<NoLightingProperty>> {
        let Some(shader_block) =
            read_shader_block(self, block, BlockKind::ShaderNoLightingProperty)?
        else {
            return Ok(None);
        };
        let mut cursor = shader_block.cursor;
        let header = shader_block.header;
        let clamp_mode = cursor.u32()?;
        let encoded = cursor.string_u32()?;
        let texture = decode_text(encoded.bytes, encoded.prefix_offset)?;
        let texture = (!texture.is_empty()).then_some(texture);

        Ok(Some(NoLightingProperty {
            property_flags: header.property_flags,
            shader_type: header.shader_type,
            shader_flags: header.shader_flags,
            second_shader_flags: header.second_shader_flags,
            environment_scale: header.environment_scale,
            clamp_mode,
            texture,
        }))
    }

    /// Parses a `NiSourceTexture`; returns `None` for another block type.
    pub fn parse_source_texture(&self, block: Block) -> Result<Option<SourceTexture>> {
        if self.block_kind(block) != Some(BlockKind::SourceTexture) {
            return Ok(None);
        }

        let mut cursor = Cursor::start(self.block_body(block));
        read_object_net(&mut cursor, self)?;

        let _use_external = cursor.u8()?;
        let name = cursor.u32()?;
        let _pixel_data = optional_ref(&mut cursor, self)?;
        let _format_prefs = cursor.take(SOURCE_TEXTURE_FORMAT_PREFS_BYTES)?;
        let _is_static = cursor.u8()?;
        let _direct_render = cursor.u8()?;
        let _persist_render_data = cursor.u8()?;
        let path = if name == u32::MAX {
            None
        } else {
            Some(
                self.strings()
                    .get(name as usize)
                    .ok_or(NifError::InvalidString { index: name })?
                    .clone(),
            )
        };

        Ok(Some(SourceTexture { path }))
    }

    /// Parses a `NiTexturingProperty`; returns `None` for another block type.
    pub fn parse_texturing_property(&self, block: Block) -> Result<Option<TexturingProperty>> {
        if self.block_kind(block) != Some(BlockKind::TexturingProperty) {
            return Ok(None);
        }

        let mut cursor = Cursor::start(self.block_body(block));
        read_object_net(&mut cursor, self)?;

        let refs = self.read_texture_refs(&mut cursor)?;

        Ok(Some(TexturingProperty {
            base: self.source_path(refs.base)?,
            normal: self.source_path(refs.normal)?,
            glow: self.source_path(refs.glow)?,
            height: self.source_path(refs.height)?,
        }))
    }

    /// Reads the legacy texturing map slots into source-texture references.
    fn read_texture_refs(&self, cursor: &mut Cursor<'_>) -> Result<TextureRefs> {
        let _flags = cursor.u16()?;
        let texture_count = cursor.u32()?;
        let base = self.read_texture_map(cursor)?;
        let _dark = self.read_texture_map(cursor)?;
        let _detail = self.read_texture_map(cursor)?;
        let _gloss = self.read_texture_map(cursor)?;
        let glow = self.read_texture_map(cursor)?;
        let height = self.read_bump_map(cursor, texture_count)?;
        let normal = if texture_count > TextureSlot::Normal.index() {
            self.read_texture_map(cursor)?
        } else {
            None
        };

        self.read_parallax(cursor, texture_count)?;
        self.read_decals(cursor, texture_count)?;
        self.read_shader_maps(cursor)?;

        Ok(TextureRefs {
            base,
            normal,
            glow,
            height,
        })
    }

    /// Reads one optional map entry from the current slot.
    ///
    /// A zero presence byte consumes no further fields and returns `None`; a
    /// set byte reads the full texture description.
    fn read_texture_map(&self, cursor: &mut Cursor<'_>) -> Result<Option<u32>> {
        if cursor.u8()? == 0 {
            Ok(None)
        } else {
            self.read_texture_description(cursor)
        }
    }

    /// Reads a map reference plus its optional texture transform.
    ///
    /// The source reference and flags are always present; a nonzero transform
    /// flag consumes the fixed 32-byte transform block.
    fn read_texture_description(&self, cursor: &mut Cursor<'_>) -> Result<Option<u32>> {
        let source = optional_ref(cursor, self)?;
        let _flags = cursor.u16()?;

        if cursor.u8()? != 0 {
            let _ = cursor.take(TEXTURE_TRANSFORM_BYTES)?;
        }

        Ok(source)
    }

    /// Reads the bump map record and its luma and matrix extras.
    fn read_bump_map(&self, cursor: &mut Cursor<'_>, texture_count: u32) -> Result<Option<u32>> {
        if texture_count <= TextureSlot::Bump.index() || cursor.u8()? == 0 {
            return Ok(None);
        }

        let source = self.read_texture_description(cursor)?;
        let _luma_scale = cursor.f32()?;
        let _luma_offset = cursor.f32()?;

        for _ in 0..MATRIX22_FLOATS {
            let _value = cursor.f32()?;
        }

        Ok(source)
    }

    /// Skips the optional parallax map.
    fn read_parallax(&self, cursor: &mut Cursor<'_>, texture_count: u32) -> Result<()> {
        if texture_count > TextureSlot::Parallax.index() && cursor.u8()? != 0 {
            let _source = self.read_texture_description(cursor)?;
            let _offset = cursor.f32()?;
        }

        Ok(())
    }

    /// Skips the four decal map slots.
    fn read_decals(&self, cursor: &mut Cursor<'_>, texture_count: u32) -> Result<()> {
        let first = TextureSlot::DecalFirst.index();

        for slot in first..first + DECAL_COUNT {
            if texture_count > slot {
                let _source = self.read_texture_map(cursor)?;
            }
        }

        Ok(())
    }

    /// Skips the shader-map list.
    fn read_shader_maps(&self, cursor: &mut Cursor<'_>) -> Result<()> {
        let count = cursor.u32()? as usize;
        cursor.ensure_count(count, SHADER_MAP_PRESENCE_BYTES)?;

        for _ in 0..count {
            if cursor.u8()? != 0 {
                let _source = self.read_texture_description(cursor)?;
                let _map_id = cursor.u32()?;
            }
        }

        Ok(())
    }

    /// Resolves a source-texture reference to a non-empty path.
    fn source_path(&self, source: Option<u32>) -> Result<Option<String>> {
        let Some(index) = source else {
            return Ok(None);
        };
        let block = *self
            .blocks()
            .get(index as usize)
            .ok_or(NifError::InvalidReference { index })?;
        let Some(texture) = self.parse_source_texture(block)? else {
            return Ok(None);
        };

        Ok(texture.path.filter(|path| !path.is_empty()))
    }
}

/// Source-texture references for the maps the renderer uses.
struct TextureRefs {
    /// Base map source.
    base: Option<u32>,

    /// Normal map source.
    normal: Option<u32>,

    /// Glow map source.
    glow: Option<u32>,

    /// Height or bump map source.
    height: Option<u32>,
}

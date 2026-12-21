//! Render material state from a NIF material.

pub(crate) mod world;

use openfnv_core::ByteRgba;
use openfnv_formats_nif::Material;

use crate::state::{
    AlphaTest, AlphaThreshold, BlendFactor, BlendMode, Compare, CullMode, DepthState, DepthWrites,
    RenderState, ShaderModel,
};

/// Shader flag 2 bit 22: disable transparency multisampling for this material.
const NO_TRANSPARENCY_MULTISAMPLING: u32 = 0x0040_0000;

/// Transparency multisampling state for one NIF material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransparencyMultisampling {
    /// Whether the material carries the `No_Transparency_Multisampling` flag.
    disabled: bool,
}

impl TransparencyMultisampling {
    /// Builds transparency multisampling state from the NIF flag.
    #[must_use]
    pub const fn new(disabled: bool) -> Self {
        Self { disabled }
    }

    /// Returns whether transparency multisampling is disabled.
    #[must_use]
    pub const fn is_disabled(self) -> bool {
        self.disabled
    }
}

/// One NIF material's state and texture paths, flattened for the pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderMaterial {
    /// Final pipeline state after the NIF flags and defaults are applied.
    pub state: RenderState,

    /// Transparency multisampling state from the NIF shader flags.
    pub multisampling: TransparencyMultisampling,

    /// Texture paths in slot order; empty slots stay in place.
    pub textures: Vec<String>,

    /// Solid colour shown when a named diffuse texture cannot be loaded.
    ///
    /// The engine binds its built-in normal map when a lit material's base
    /// texture is missing, and the normal-gloss variant when shader flag
    /// `0x80` is set. Untextured non-lighting materials use the renderer's
    /// default white texture.
    // TODO(#134): confirm the built-in fallback maps against the oracle.
    pub missing_texture_color: ByteRgba,
}

impl RenderMaterial {
    /// Applies the NIF shader, alpha, depth and stencil flags, filling in defaults.
    #[must_use]
    pub fn from_nif(material: &Material) -> Self {
        let unlit = material.no_lighting.is_some()
            || material
                .shader
                .as_ref()
                .is_some_and(|shader| shader.kind == 33);
        let shader = if unlit {
            ShaderModel::Unlit
        } else {
            ShaderModel::Lit
        };
        let blend = match material.surface.alpha {
            Some(alpha) if alpha.blending() => BlendMode::Blend {
                source: BlendFactor::from_raw(alpha.source_blend()),
                destination: BlendFactor::from_raw(alpha.destination_blend()),
            },
            _ => BlendMode::Opaque,
        };
        let alpha_test = material.surface.alpha.and_then(|alpha| {
            alpha.test().then_some(AlphaTest {
                function: Compare::from_raw(alpha.test_function()),
                threshold: AlphaThreshold::new(alpha.threshold),
            })
        });
        let depth = match material.surface.zbuffer {
            Some(zbuffer) => DepthState {
                function: Compare::from_raw(zbuffer.test_function()),
                writes: DepthWrites {
                    test: zbuffer.test(),
                    write: zbuffer.write(),
                },
            },
            None => DepthState::default(),
        };
        let cull = match material.surface.stencil {
            Some(stencil) if stencil.draw_mode() == 3 => CullMode::None,
            _ => CullMode::Back,
        };
        let second_shader_flags = material
            .no_lighting
            .as_ref()
            .map(|property| property.second_shader_flags)
            .or_else(|| {
                material
                    .shader
                    .as_ref()
                    .map(|property| property.second_shader_flags)
            })
            .unwrap_or(0);
        let no_transparency_multisampling =
            second_shader_flags & NO_TRANSPARENCY_MULTISAMPLING != 0;
        let textures = material
            .textures
            .as_ref()
            .map(|textures| textures.paths.clone())
            .unwrap_or_default();

        let missing_texture_color = match &material.shader {
            Some(shader) if shader.flags & 0x80 != 0 => ByteRgba::new(0x80, 0x80, 0xff, 0x40),
            Some(_) => ByteRgba::new(0x80, 0x80, 0xff, 0xff),
            None => ByteRgba::new(0xff, 0xff, 0xff, 0xff),
        };

        Self {
            state: RenderState {
                shader,
                blend,
                alpha_test,
                depth,
                cull,
            },
            multisampling: TransparencyMultisampling::new(no_transparency_multisampling),
            textures,
            missing_texture_color,
        }
    }

    /// Returns whether the material names a diffuse texture path.
    #[must_use]
    pub fn has_texture_path(&self) -> bool {
        self.textures.iter().any(|path| !path.is_empty())
    }
}

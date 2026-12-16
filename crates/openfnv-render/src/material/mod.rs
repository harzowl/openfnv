//! Render material state from a NIF material.

pub(crate) mod world;

use openfnv_formats_nif::Material;

use crate::state::{
    AlphaTest, BlendFactor, BlendMode, Compare, CullMode, DepthState, RenderState, ShaderModel,
};

/// Shader flag 2 bit 22: disable transparency multisampling for this material.
const NO_TRANSPARENCY_MULTISAMPLING: u32 = 0x0040_0000;

/// One NIF material's state and texture paths, flattened for the pipeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderMaterial {
    /// Final pipeline state after the NIF flags and defaults are applied.
    pub state: RenderState,

    /// Whether the material carries the `No_Transparency_Multisampling` flag.
    pub no_transparency_multisampling: bool,

    /// Texture paths in slot order; empty slots stay in place.
    pub textures: Vec<String>,
}

impl RenderMaterial {
    /// Applies the NIF shader, alpha, depth and stencil flags, filling in defaults.
    #[must_use]
    pub fn from_nif(material: &Material) -> Self {
        let unlit = material.no_lighting.is_some()
            || material
                .shader
                .as_ref()
                .is_some_and(|shader| shader.shader_type == 33);
        let shader = if unlit {
            ShaderModel::Unlit
        } else {
            ShaderModel::Lit
        };
        let blend = match material.alpha {
            Some(alpha) if alpha.blending() => BlendMode::Blend {
                source: BlendFactor::from_raw(alpha.source_blend()),
                destination: BlendFactor::from_raw(alpha.destination_blend()),
            },
            _ => BlendMode::Opaque,
        };
        let alpha_test = material.alpha.and_then(|alpha| {
            alpha.alpha_test().then_some(AlphaTest {
                function: Compare::from_raw(alpha.test_function()),
                threshold: alpha.threshold,
            })
        });
        let depth = match material.zbuffer {
            Some(zbuffer) => DepthState {
                test: zbuffer.test(),
                write: zbuffer.write(),
                function: Compare::from_raw(zbuffer.test_function()),
            },
            None => DepthState::default(),
        };
        let cull = match material.stencil {
            Some(stencil) if stencil.draw_mode() == 3 => CullMode::None,
            _ => CullMode::Back,
        };
        let shader_flags2 = material
            .no_lighting
            .as_ref()
            .map(|property| property.shader_flags2)
            .or_else(|| {
                material
                    .shader
                    .as_ref()
                    .map(|property| property.shader_flags2)
            })
            .unwrap_or(0);
        let no_transparency_multisampling = shader_flags2 & NO_TRANSPARENCY_MULTISAMPLING != 0;
        let textures = material
            .textures
            .as_ref()
            .map(|textures| textures.paths.clone())
            .unwrap_or_default();

        Self {
            state: RenderState {
                shader,
                blend,
                alpha_test,
                depth,
                cull,
            },
            no_transparency_multisampling,
            textures,
        }
    }
}

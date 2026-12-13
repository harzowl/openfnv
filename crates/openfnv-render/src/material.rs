//! Render material state from a NIF material.

use openfnv_formats_nif::Material;

use crate::state::{
    AlphaTest, BlendFactor, BlendMode, Compare, CullMode, DepthState, RenderState, ShaderModel,
};

/// Flattened render state for one mesh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderMaterial {
    /// Pipeline state.
    pub state: RenderState,

    /// Texture paths in slot order.
    pub textures: Vec<String>,
}

impl RenderMaterial {
    /// Builds render state from a NIF material.
    #[must_use]
    pub fn from_nif(material: &Material) -> Self {
        let shader = match &material.shader {
            Some(shader) if shader.shader_type == 33 => ShaderModel::Unlit,
            _ => ShaderModel::Lit,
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
            textures,
        }
    }
}

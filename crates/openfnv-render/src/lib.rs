#![deny(unsafe_code)]

//! Renderer state, pipeline keys and draw order.
//!
//! The wgpu backend consumes this state. The layer is backend-neutral so the
//! pipeline cache and draw order can be tested without a GPU.

mod material;
mod scene;
mod state;

#[cfg(test)]
mod tests;

pub use material::RenderMaterial;
pub use scene::{DrawItem, RenderScene};
pub use state::{
    AlphaTest, BlendFactor, BlendMode, ColorFormat, Compare, CullMode, DepthFormat, DepthState,
    PipelineKey, RenderState, ShaderModel, VertexLayout,
};

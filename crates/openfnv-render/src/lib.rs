#![deny(unsafe_code)]

//! Renderer state, pipeline keys, GPU upload and draw order.
//!
//! The state layer is backend-neutral so the pipeline cache and draw order can
//! be tested without a GPU. The wgpu backend consumes the same state.

mod camera;
mod collision;
mod frame;
mod gpu;
mod material;
mod mesh;
mod pipeline;
mod scene;
mod sky;
mod state;
mod terrain;
mod texture;
mod transform;
mod vertex;
mod world_scene;

#[cfg(test)]
mod tests;

pub use camera::{Camera, transform};
pub use collision::{StaticCollider, static_colliders, static_colliders_around};
pub use frame::{DrawCall, Frame, FrameRenderer, RenderTarget, Renderer};
pub use gpu::{Gpu, GpuError};
pub use material::RenderMaterial;
pub use mesh::GpuMesh;
pub use pipeline::PipelineCache;
pub use scene::{DrawItem, RenderScene};
pub use sky::Sky;
pub use state::{
    AlphaTest, BlendFactor, BlendMode, ColorFormat, Compare, CullMode, DepthFormat, DepthState,
    PipelineKey, RenderState, ShaderModel, VertexLayout,
};
pub use terrain::{TerrainMesh, terrain_meshes};
pub use texture::{GpuTexture, texture_format};
pub use transform::{
    multiply, place_mesh, place_scene, place_scene_with_transform, placement_transform,
    reference_transform,
};
pub use vertex::Vertex;
pub use world_scene::WorldScene;

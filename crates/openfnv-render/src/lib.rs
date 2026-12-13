#![deny(unsafe_code)]

//! Bevy renderer, scene extraction and sky.
//!
//! The crate turns runtime records and NIF meshes into Bevy assets, spawns the
//! cell scene, and owns the camera, lights and sky.

mod collision;
mod material;
mod math;
mod render;
mod scene_assets;
mod session;
mod sky;
mod state;
mod terrain;
mod transform;
mod vertex;
mod world_scene;

#[cfg(test)]
mod tests;

pub use collision::{StaticCollider, static_colliders, static_colliders_around};
pub use material::RenderMaterial;
pub use render::{GameAssets, OpenFnvRenderPlugin};
pub use session::SessionHost;
pub use sky::Sky;
pub use state::{
    AlphaTest, BlendFactor, BlendMode, Compare, CullMode, DepthState, RenderState, ShaderModel,
};
pub use terrain::{TerrainMesh, terrain_meshes};
pub use transform::{
    multiply, place_mesh, place_scene, place_scene_with_transform, placement_transform,
    reference_transform,
};
pub use vertex::Vertex;
pub use world_scene::{SceneMesh, WorldScene};

#![deny(unsafe_code)]

//! Bevy renderer, scene extraction and sky.
//!
//! The crate turns runtime records and NIF meshes into Bevy assets, spawns the
//! cell scene, and owns the camera, lights and sky.

mod collision;
mod color;
mod image_space;
mod material;
mod math;
mod precipitation;
mod precipitation_test;
mod render;
mod scene;
mod session;
mod settings;
mod sky;
mod state;
mod terrain;
mod transform;
mod vertex;

#[cfg(test)]
mod tests;

pub use collision::{
    ColliderCache, ColliderShape, StaticCollider, static_colliders, static_colliders_around,
    static_colliders_around_cached,
};
pub use material::RenderMaterial;
pub use precipitation_test::PrecipitationTest;
pub use render::{GameAssets, OpenFnvRenderPlugin};
pub use scene::{SceneCache, SceneMesh, WorldScene};
pub use session::SessionHost;
pub use settings::RenderSettings;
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

#![deny(unsafe_code)]

//! Bevy renderer, scene extraction and sky.
//!
//! The crate turns runtime records and NIF meshes into Bevy assets, spawns the
//! cell scene, and owns the camera, lights and sky.

mod celestial;
mod cloud_dome;
mod collision;
mod collision_shapes;
mod color;
mod exterior_fog;
mod image_space;
mod image_space_bloom;
mod image_space_pass;
mod image_space_post;
mod interior;
mod material;
mod math;
mod moons;
mod moons_render;
mod precipitation;
mod precipitation_blend;
mod precipitation_geometry;
mod precipitation_material;
mod precipitation_root;
mod precipitation_test;
mod render;
mod scene_assets;
mod scene_stream;
mod scene_worker;
mod session;
mod settings;
mod sky;
mod sky_billboard;
mod sky_cloud;
mod sky_color;
mod sky_dome;
mod sky_material;
mod stars;
mod state;
mod sun;
mod terrain;
mod transform;
mod vertex;
mod world_material;
mod world_scene;

#[cfg(test)]
mod tests;

pub use collision::{
    ColliderCache, ColliderShape, StaticCollider, static_colliders, static_colliders_around,
    static_colliders_around_cached,
};
pub use material::RenderMaterial;
pub use precipitation_test::PrecipitationTest;
pub use render::{GameAssets, OpenFnvRenderPlugin};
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
pub use world_scene::{SceneCache, SceneMesh, WorldScene};

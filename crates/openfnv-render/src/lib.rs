#![deny(unsafe_code)]

//! Bevy renderer, scene extraction and sky.
//!
//! The crate turns runtime records and NIF meshes into Bevy assets, spawns the
//! cell scene, and owns the camera, lights and sky.

mod actors;
mod appearance;
mod bind_group_layout;
mod camera;
mod color;
mod image_space;
mod material;
mod math;
mod precipitation;
mod render;
mod scene;
mod session;
mod settings;
mod sky;
mod state;
mod terrain;
mod terrain_lod;
mod transform;
mod vertex;

#[cfg(test)]
pub(crate) mod tests;

pub use actors::SpeechFace;
pub use appearance::AppearancePreviewTarget;
pub use material::RenderMaterial;
pub use openfnv_models::{ColliderShape, StaticCollider, WorldCollisionExt};
pub use render::{GameAssets, OpenFnvRenderPlugin};
pub use scene::assets::{image_from_bytes, image_from_shared_bytes};
pub use scene::{SceneMesh, TerrainSurface, WorldScene};
pub use session::SessionHost;
pub use settings::RenderSettings;
pub use sky::Sky;
pub use state::{
    AlphaTest, AlphaThreshold, BlendFactor, BlendMode, Compare, CullMode, DepthState, DepthWrites,
    RenderState, ShaderModel,
};
pub use terrain::TerrainMesh;
pub use transform::PlacedMesh;
pub use vertex::Vertex;

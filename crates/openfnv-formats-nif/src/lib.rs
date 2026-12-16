#![deny(unsafe_code)]

//! Reader for the Gamebryo NIF container used by Fallout: New Vegas.
//!
//! The first slice parses the header, block type names, per-block index,
//! string table, groups, block extents and footer roots. Typed block bodies
//! and the scene graph come later.

mod collision;
mod cursor;
mod error;
mod geometry;
mod materials;
mod nif;
mod object;
mod precipitation;
mod prelude;
mod properties;
mod refs;
mod scene;
mod scene_data;
mod shape;
mod sky;
mod texturing;

#[cfg(test)]
mod tests;

pub use collision::{BodyOffset, CollisionBody, CollisionObject, CollisionShape, RigidBody};
pub use error::{NifError, Result};
pub use geometry::GeometryData;
pub use materials::{MaterialProperty, Shader, TextureSet};
pub use nif::{Block, Nif};
pub use object::Object;
pub use precipitation::{
    PrecipitationBillboard, PrecipitationEmitter, PrecipitationGrowFade, PrecipitationMesh,
    PrecipitationModel, PrecipitationSystem, PrecipitationTemplate, PrecipitationTransform,
    PrecipitationVolume, SNOW_MODEL_PATH, is_snow_model,
};
pub use properties::{Alpha, Property, Shade, Specular, Stencil, ZBuffer};
pub use scene::Node;
pub use scene_data::{Material, Mesh, Scene};
pub use shape::Shape;
pub use sky::SkyShader;
pub use texturing::{NoLightingProperty, SourceTexture, TexturingProperty};

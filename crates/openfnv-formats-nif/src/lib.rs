#![deny(unsafe_code)]

//! Reader for the Gamebryo NIF container used by Fallout: New Vegas.
//!
//! The reader parses the header, block type names, per-block index, string
//! table, groups, block extents and footer roots, then decodes typed block
//! bodies and the scene graph. Serialized block type names are owned by
//! [`BlockKind`] and resolved through [`Nif::block_kind`].

mod additional;
mod block;
mod collision;
mod cursor;
mod error;
mod materials;
mod nif;
mod object;
mod precipitation;
mod prelude;
mod refs;
mod scene;

#[cfg(test)]
mod tests;

pub use additional::{AdditionalChannel, AdditionalGeometry};
pub use block::BlockKind;
pub use collision::{BodyOffset, CollisionBody, CollisionObject, CollisionShape, RigidBody};
pub use error::{NifError, Result};
pub use materials::properties::{Alpha, Property, Shade, Specular, Stencil, ZBuffer};
pub use materials::sky::SkyShader;
pub use materials::texturing::{NoLightingProperty, SourceTexture, TexturingProperty};
pub use materials::{MaterialProperty, Shader, TextureSet};
pub use nif::{Block, Nif};
pub use object::Object;
pub use precipitation::{
    PrecipitationBillboard, PrecipitationEmitter, PrecipitationGrowFade, PrecipitationMesh,
    PrecipitationModel, PrecipitationSystem, PrecipitationTemplate, PrecipitationTransform,
    PrecipitationVolume, is_snow_model,
};
pub use scene::data::{Material, Mesh, Scene};
pub use scene::geometry::GeometryData;
pub use scene::shape::{Segment, Shape};
pub use scene::skeleton::SceneNode;
pub use scene::skin::{MeshSkin, SkinBone, SkinWeight};
pub use scene::{Bound, Node};

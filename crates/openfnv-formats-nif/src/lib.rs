#![deny(unsafe_code)]

//! Reader for the Gamebryo NIF container used by Fallout: New Vegas.
//!
//! The reader parses the header, block type names, per-block index, string
//! table, groups, block extents and footer roots, then decodes typed block
//! bodies and the scene graph. Serialized block type names are owned by
//! [`BlockKind`] and resolved through [`Nif::block_kind`].

mod additional;
mod block;
mod bounds;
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
pub use bounds::{BoundingSphere, Radius};
pub use collision::{
    BodyOffset, CollisionBlockRefs, CollisionBody, CollisionObject, CollisionShape, RigidBody,
};
pub use error::{NifError, Result};
pub use materials::properties::{Alpha, Property, Shade, Specular, Stencil, ZBuffer};
pub use materials::sky::SkyShader;
pub use materials::texturing::{NoLightingProperty, SourceTexture, TexturingProperty};
pub use materials::{MaterialProperty, Shader, ShadingFactors, TextureSet};
pub use nif::{Block, Nif};
pub use object::{Object, ObjectFlags, TransformScale};
pub use precipitation::{
    BoxDimensions, CylinderDimensions, EmitterEmission, EmitterParameters, MeshEmission,
    PrecipitationBillboard, PrecipitationEmitter, PrecipitationGrowFade, PrecipitationMesh,
    PrecipitationModel, PrecipitationSystem, PrecipitationTemplate, PrecipitationTransform,
    PrecipitationVolume, SystemDynamics, is_snow_model,
};
pub use scene::data::{Material, Mesh, Scene, SurfaceState};
pub use scene::geometry::GeometryData;
pub use scene::shape::{Segment, Shape, ShapeMaterialState};
pub use scene::skeleton::SceneNode;
pub use scene::skin::{MeshSkin, SkinBone, SkinWeight};
pub use scene::{Bound, Node};

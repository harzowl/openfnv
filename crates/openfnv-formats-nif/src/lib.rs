#![deny(unsafe_code)]

//! Reader for the Gamebryo NIF container used by Fallout: New Vegas.
//!
//! The first slice parses the header, block type names, per-block index,
//! string table, groups, block extents and footer roots. Typed block bodies
//! and the scene graph come later.

mod cursor;
mod error;
mod geometry;
mod materials;
mod nif;
mod prelude;
mod properties;
mod refs;
mod scene;

#[cfg(test)]
mod tests;

pub use error::{NifError, Result};
pub use geometry::GeometryData;
pub use materials::{MaterialProperty, Shader, TextureSet};
pub use nif::{Block, Nif};
pub use properties::{Alpha, Property, Shade, Specular, Stencil, ZBuffer};
pub use scene::Node;

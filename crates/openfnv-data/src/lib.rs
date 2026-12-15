#![deny(unsafe_code)]

//! Typed records decoded from ESM/ESP subrecords.
//!
//! The container layer exposes raw signatures and payloads. This crate turns
//! the subset needed by the world layer into concrete forms. It does not own
//! runtime state; arenas and references belong to `openfnv-world`.

mod bytes;
mod climate;
mod error;
mod image_space;
mod landscape;
mod records;
mod reference;
mod region;
mod rotation;
mod settings;
mod signature;
mod textures;
mod transform;
mod weather;

#[cfg(test)]
mod tests;

pub use climate::{Climate, ClimateTiming, ClimateWeather};
pub use error::{DataError, Result};
pub use image_space::{
    ImageSpace, ImageSpaceColorKey, ImageSpaceFloatKey, ImageSpaceModifier, ImageSpaceParameterData,
};
pub use landscape::{
    AlphaLayer, BaseLayer, CELL_SIZE, ColorGrid, GRID_SIDE, HeightGrid, Landscape, LandscapeFlags,
    NormalGrid, QUADRANT_SAMPLE_COUNT, QUADRANT_SIDE, Quadrant, SAMPLE_COUNT, SAMPLE_SPACING,
    VertexWeight,
};
pub use records::{
    Cell, CellGrid, CellLighting, CollectionPlacement, Named, Static, StaticCollection,
    StaticCollectionPart, Worldspace,
};
pub use reference::{EnableParent, Reference, Teleport};
pub use region::{Region, RegionPoint, RegionShape};
pub use rotation::Rotation;
pub use settings::{GameSetting, Global};
pub use signature::RecordKind;
pub use textures::{LandTexture, TextureSet};
pub use transform::{Transform, Vector3};
pub use weather::{Weather, WeatherColor, WeatherColors, WeatherFog, WeatherSound};

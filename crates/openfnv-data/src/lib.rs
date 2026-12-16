#![deny(unsafe_code)]

//! Typed records decoded from ESM/ESP subrecords.
//!
//! The container layer exposes raw signatures and payloads. This crate turns
//! the subset needed by the world layer into concrete forms. It does not own
//! runtime state; arenas and references belong to `openfnv-world`.

mod bytes;
mod error;
mod records;
mod rotation;
mod signature;
mod transform;

#[cfg(test)]
mod tests;

pub use error::{DataError, Result};
pub use records::climate::{Climate, ClimateTiming, ClimateWeather};
pub use records::image_space::{
    ImageSpace, ImageSpaceColorKey, ImageSpaceFloatKey, ImageSpaceModifier, ImageSpaceParameterData,
};
pub use records::landscape::{
    AlphaLayer, BaseLayer, CELL_SIZE, ColorGrid, GRID_SIDE, HeightGrid, Landscape, LandscapeFlags,
    NormalGrid, QUADRANT_SAMPLE_COUNT, QUADRANT_SIDE, Quadrant, SAMPLE_COUNT, SAMPLE_SPACING,
    VertexWeight,
};
pub use records::quest::Quest;
pub use records::reference::{EnableParent, Reference, Teleport};
pub use records::region::{Region, RegionPoint, RegionShape};
pub use records::script::{Script, ScriptHeader, ScriptReference, ScriptVariable};
pub use records::settings::{GameSetting, Global};
pub use records::textures::{LandTexture, TextureSet};
pub use records::weather::{Weather, WeatherColor, WeatherColors, WeatherFog, WeatherSound};
pub use records::{
    Cell, CellGrid, CellLighting, CollectionPlacement, Named, Static, StaticCollection,
    StaticCollectionPart, Worldspace,
};
pub use rotation::Rotation;
pub use signature::RecordKind;
pub use transform::{Transform, Vector3};

#![deny(unsafe_code)]

//! Runtime world state built on the core arenas.
//!
//! Forms own a small header, typed tables hold their components, and cells
//! own ordered reference lists. The crate has no host or middleware
//! dependency; a data builder feeds it from decoded plugin records.

mod cell;
mod error;
mod form;
mod reference;
mod world;

#[cfg(test)]
mod tests;

pub use cell::{Cell, CellHandle, CellLink, Spawn};
pub use error::{Result, WorldError};
pub use form::{Form, FormHandle, FormLink};
pub use reference::{Reference, ReferenceHandle, ReferenceLink};
pub use world::weather::state::{SkyMode, WeatherFrame, WeatherState};
pub use world::{
    CellEntry, FormEntry, GameSettingChange, GameSettingEditorId, GlobalRecord, PlayableRace,
    QuestRecord, ReferenceEntry, RegionHit, StartGameScript, TraitPerk, WeatherRecord, World,
};

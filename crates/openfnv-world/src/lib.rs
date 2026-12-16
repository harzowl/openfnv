#![deny(unsafe_code)]

//! Runtime world state built on the core arenas.
//!
//! Forms own a small header, typed tables hold their components, and cells
//! own ordered reference lists. The crate has no host or middleware
//! dependency; a data builder feeds it from decoded plugin records.

mod cell;
mod error;
mod form;
mod image_space;
mod query;
mod reference;
mod region;
mod water;
mod world;

#[cfg(test)]
mod tests;
mod weather;
mod weather_state;

pub use cell::{Cell, CellHandle, Spawn};
pub use error::{Result, WorldError};
pub use form::{Form, FormHandle};
pub use reference::{Reference, ReferenceHandle};
pub use weather_state::{SkyMode, WeatherFrame, WeatherState};
pub use world::World;

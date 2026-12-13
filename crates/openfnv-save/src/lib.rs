#![deny(unsafe_code)]

//! The versioned debug save state.
//!
//! This is not the retail save format. It stores the cell and player pose so
//! the first walking skeleton can reload without the Gamebryo container.
//!
//! Temporary: tracked in [#134](https://github.com/harzowl/openfnv/issues/134)
//! for replacement by the retail container.

mod error;
mod file;
mod state;

#[cfg(test)]
mod tests;

pub use error::{Result, SaveError};
pub use file::{read_state, write_state};
pub use state::{LEN, State};

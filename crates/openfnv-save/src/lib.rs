#![deny(unsafe_code)]

//! The versioned debug save state.
//!
//! This is not the retail save format. It stores the cell and player pose so
//! the first walking skeleton can reload without the Gamebryo container.

mod error;
mod state;

#[cfg(test)]
mod tests;

pub use error::{Result, SaveError};
pub use state::{LEN, State};

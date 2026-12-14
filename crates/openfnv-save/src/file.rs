//! Reading and writing the debug save file.

use std::path::Path;

use crate::error::{Result, SaveError};
use crate::state::State;

/// Writes a debug save, overwriting an existing file.
///
/// Parent directories are not created.
pub fn write_state(path: impl AsRef<Path>, state: State) -> Result<()> {
    let path = path.as_ref();

    std::fs::write(path, state.to_bytes()).map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })
}

/// Reads a debug save, rejecting short, mistyped or wrong-version files.
pub fn read_state(path: impl AsRef<Path>) -> Result<State> {
    let path = path.as_ref();
    let bytes = std::fs::read(path).map_err(|source| SaveError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    State::from_bytes(&bytes)
}

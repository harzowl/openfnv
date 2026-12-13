#![deny(unsafe_code)]

//! OpenFNV's public API.
//!
//! The facade re-exports the small subsystem crates so the public path stays
//! stable while the implementation moves behind it.

/// Core identity and storage.
pub use openfnv_core as core;

/// Typed plugin records.
pub use openfnv_data as data;

/// Runtime world state.
pub use openfnv_world as world;

/// Plugin-to-world loading.
pub use openfnv_loader as loader;

/// Physics stepping, filtering and bodies.
pub use openfnv_physics as physics;

/// Bevy renderer, scene extraction and sky.
pub use openfnv_render as render;

/// Debug save state.
pub use openfnv_save as save;

/// The playable session loop.
pub use openfnv_game as game;

/// The Bevy host.
pub use openfnv_host as host;

/// Game data archives.
pub use openfnv_assets as assets;

/// Game data formats.
pub mod formats {
    /// BSA archive reading.
    pub use openfnv_formats_bsa as bsa;

    /// ESM/ESP plugin containers.
    pub use openfnv_formats_esm as esm;

    /// DDS textures.
    pub use openfnv_formats_dds as dds;

    /// NIF meshes.
    pub use openfnv_formats_nif as nif;
}

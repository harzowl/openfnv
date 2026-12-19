#![deny(unsafe_code)]

//! OpenFNV's public API.
//!
//! The facade re-exports the small subsystem crates so the public path stays
//! stable while the implementation moves behind it.

/// FormIDs, arena handles and the storage shared by the engine.
pub use openfnv_core as core;

/// Typed records decoded from ESM/ESP subrecords.
pub use openfnv_data as data;

/// Runtime world state built on the core arenas.
pub use openfnv_world as world;

/// Builds runtime worlds from plugin records.
pub use openfnv_loader as loader;

/// Shared model cache, placement and static collision extraction.
pub use openfnv_models as models;

/// Compiled ObScript runtime and quest scheduler.
pub use openfnv_obscript as obscript;

/// Physics stepping, filtering and bodies.
pub use openfnv_physics as physics;

/// Bevy renderer, scene extraction and sky.
pub use openfnv_render as render;

/// Debug save state.
pub use openfnv_save as save;

/// Data-driven UI pagination and revision-cached text state.
pub use openfnv_ui as ui;

/// The playable session loop.
pub use openfnv_game as game;

/// Bevy host for the walking session: window, input and schedules.
pub use openfnv_host as host;

/// Project-owned audio mixer and playback output.
pub use openfnv_audio as audio;

/// Game data directory and archive access.
pub use openfnv_assets as assets;

/// Game data formats.
pub mod formats {
    /// BSA archive reading.
    pub use openfnv_formats_bsa as bsa;

    /// ESM/ESP plugin containers.
    pub use openfnv_formats_esm as esm;

    /// DirectDraw Surface texture headers and mip layout.
    pub use openfnv_formats_dds as dds;

    /// Gamebryo NIF containers and scene data.
    pub use openfnv_formats_nif as nif;

    /// Gamebryo KF animation sequences.
    pub use openfnv_formats_kf as kf;

    /// FaceGen morph sidecar files.
    pub use openfnv_formats_facegen as facegen;

    /// Audio container decoders.
    pub use openfnv_formats_audio as audio;
}

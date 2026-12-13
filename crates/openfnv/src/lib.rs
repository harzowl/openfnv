#![deny(unsafe_code)]

//! OpenFNV's public API.
//!
//! The facade re-exports the small subsystem crates so the public path stays
//! stable while the implementation moves behind it.

/// Game data formats.
pub mod formats {
    /// BSA archive reading.
    pub use openfnv_formats_bsa as bsa;

    /// ESM/ESP plugin containers.
    pub use openfnv_formats_esm as esm;
}

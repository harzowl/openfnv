//! Shared retail LOD NIF loading.

use openfnv_assets::AssetSource;
use openfnv_formats_nif::{Nif, Scene};

/// Raw blocks and parsed scene for one distant-land or object LOD model.
pub(crate) struct LodScene {
    /// Parsed NIF blocks retained for additional geometry lookup.
    pub(crate) nif: Nif,

    /// Scene built from the NIF for mesh extraction.
    pub(crate) scene: Scene,
}

impl LodScene {
    /// Reads and parses one LOD NIF, returning its raw blocks and scene.
    pub(crate) fn load(assets: &AssetSource, model_path: &str, kind: &str) -> Option<Self> {
        let bytes = assets.read_model(model_path).or_else(|| {
            tracing::warn!(model = model_path, kind, "lod model missing");

            None
        })?;
        let nif = Nif::from_shared_bytes(bytes)
            .map_err(|error| {
                tracing::warn!(model = model_path, kind, %error, "lod nif parse failed");

                error
            })
            .ok()?;
        let scene = nif
            .build_scene()
            .map_err(|error| {
                tracing::warn!(model = model_path, kind, %error, "lod scene failed");

                error
            })
            .ok()?;

        Some(Self { nif, scene })
    }
}

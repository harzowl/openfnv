//! Published furniture model markers used by package destination selection.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_game::{FurnitureMarker, Session};
use openfnv_models::ModelCache;
use openfnv_world::World;

use crate::{GameAssets, SessionHost};

/// Collects enabled furniture markers for furniture bases referenced in one cell.
pub(crate) fn collect(
    world: &World,
    cell: FormId,
    assets: &AssetSource,
    cache: &ModelCache,
) -> BTreeMap<FormId, Vec<FurnitureMarker>> {
    let mut result = BTreeMap::new();
    let Some(cell_handle) = world.cell_by_id(cell) else {
        return result;
    };
    let Some(cell_data) = world.cell(cell_handle) else {
        return result;
    };
    let mut seen = BTreeSet::new();

    for handle in cell_data.references() {
        let Some(reference) = world.reference(*handle) else {
            continue;
        };

        if !world.reference_enabled(*handle) {
            continue;
        }

        let Some(base) = world.form_data(reference.base()).map(|form| form.id()) else {
            continue;
        };

        if !seen.insert(base) {
            continue;
        }

        add_base_markers(&mut result, world, base, assets, cache);
    }

    result
}

/// Adds one furniture base's enabled model markers when present.
fn add_base_markers(
    result: &mut BTreeMap<FormId, Vec<FurnitureMarker>>,
    world: &World,
    base: FormId,
    assets: &AssetSource,
    cache: &ModelCache,
) {
    let Some(data) = world.furniture_by_form(base) else {
        return;
    };
    let Some(model_path) = data.model.as_deref() else {
        return;
    };
    let Some(model) = cache.model(assets, model_path) else {
        return;
    };
    let mask = marker_mask(&data.marker_flags);
    let markers: Vec<FurnitureMarker> = model
        .furniture_markers()
        .iter()
        .enumerate()
        .filter_map(|(index, marker)| {
            if index >= 32 || mask & (1 << index) == 0 {
                return None;
            }

            Some(FurnitureMarker {
                position: marker.position,
                heading: marker.heading,
                kind: marker.kind,
            })
        })
        .collect();

    if !markers.is_empty() {
        result.insert(base, markers);
    }
}

/// Copies a raw little-endian `MNAM` marker mask.
fn marker_mask(flags: &[u8]) -> u32 {
    let mut bytes = [0u8; 4];

    for (target, source) in bytes.iter_mut().zip(flags) {
        *target = *source;
    }

    u32::from_le_bytes(bytes)
}

/// Publishes furniture markers from the current world into the session.
pub(crate) fn apply(session: &mut Session, assets: &AssetSource, cache: &ModelCache) {
    let cell = session.active_cell_id();
    let markers = session.with_world(|world| collect(world, cell, assets, cache));

    session.set_furniture_markers(markers);
}

/// Tracks which loaded session cell already has furniture markers.
#[derive(Default)]
pub(crate) struct FurnitureMarkerSync {
    /// World allocation pointer, active cell and payload revision last synced.
    key: Option<(usize, FormId, u64)>,
}

/// Updates session furniture markers when the active session or cell changes.
pub(crate) fn sync(
    mut host: Option<ResMut<SessionHost>>,
    assets: Option<Res<GameAssets>>,
    mut state: Local<FurnitureMarkerSync>,
) {
    let Some(host) = host.as_deref_mut() else {
        return;
    };
    let Some(assets) = assets else {
        return;
    };
    let Some(session) = host.session.as_mut() else {
        state.key = None;

        return;
    };
    let key = (
        std::sync::Arc::as_ptr(&session.world_handle()) as usize,
        session.active_cell_id(),
        session.cell_payload_revision(),
    );

    if state.key == Some(key) {
        return;
    }

    let cache = assets.model_cache_handle();
    apply(session, &assets.source, &cache);
    state.key = Some(key);
}

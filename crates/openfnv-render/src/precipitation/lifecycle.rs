//! Retained weather precipitation roots across model switches.

use bevy::prelude::*;
use openfnv_formats_nif::{PrecipitationTransform, is_snow_model};

use super::blend::{current_factor, current_low_threshold, previous_factor, previous_high_for};
use super::root::{
    PrecipitationAssets, PrecipitationRoot, PrecipitationRootMarker, despawn_root, spawn_root,
    update_root_simulations,
};
use super::{FrameInputs, PrecipitationState, apply_materials, set_root_visibility};

/// Caches the fading previous root once the transition finishes.
pub(super) fn retire_previous(
    assets: &mut PrecipitationAssets,
    state: &mut PrecipitationState,
    share: f32,
) {
    if share >= 1.0
        && let Some(old) = state.previous.take()
    {
        cache_root(assets, state, old);
    }
}

/// Keeps a weather root hidden for a later model switch.
fn cache_root(
    assets: &mut PrecipitationAssets,
    state: &mut PrecipitationState,
    root: PrecipitationRoot,
) {
    if root.models.is_empty() {
        despawn_root(assets, root);
        return;
    }

    if let Some(previous) = state.cached.insert(root.models.clone(), root) {
        despawn_root(assets, previous);
    }
}

/// Applies blend factors, time and camera basis to active and cached roots.
pub(super) fn apply_root_materials(
    assets: &mut PrecipitationAssets,
    state: &mut PrecipitationState,
    inputs: &FrameInputs<'_>,
    share: f32,
) {
    let low = inputs.current_weather.map_or(0.0, current_low_threshold);
    let high = previous_high_for(inputs.previous_weather);
    let current = current_factor(share, low);
    let previous = previous_factor(share, high);
    let seconds = state.time;

    if let Some(root) = state.current.as_mut() {
        update_root_simulations(
            &mut assets.meshes,
            root,
            inputs.delta,
            inputs.camera_forward,
        );
        apply_materials(
            &mut assets.materials,
            root,
            current,
            seconds,
            inputs.delta,
            inputs.camera_right,
            inputs.camera_up,
        );
    }

    if let Some(root) = state.previous.as_mut() {
        update_root_simulations(
            &mut assets.meshes,
            root,
            inputs.delta,
            inputs.camera_forward,
        );
        apply_materials(
            &mut assets.materials,
            root,
            previous,
            seconds,
            inputs.delta,
            inputs.camera_right,
            inputs.camera_up,
        );
    }

    for root in state.cached.values_mut() {
        update_root_simulations(
            &mut assets.meshes,
            root,
            inputs.delta,
            inputs.camera_forward,
        );
    }
}

/// Applies one visibility value to active roots and hides cached roots.
pub(super) fn set_roots_visibility(
    visibility: &mut Query<&mut Visibility, With<PrecipitationRootMarker>>,
    state: &PrecipitationState,
    visible: bool,
) {
    for root in state
        .current
        .as_ref()
        .into_iter()
        .chain(state.previous.as_ref())
    {
        set_root_visibility(visibility, root.entity, visible);
    }

    for root in state.cached.values() {
        set_root_visibility(visibility, root.entity, false);
    }

    state.scripted.set_visibility(visibility, visible);
}

/// Returns whether the active model paths differ from the current paths.
pub(super) fn paths_changed(active: &[String], current: &[&str]) -> bool {
    active.len() != current.len()
        || active
            .iter()
            .zip(current)
            .any(|(active, current)| active != current)
}

/// Replaces or reuses the current model root when weather model paths change.
pub(super) fn sync_model(
    assets: &mut PrecipitationAssets,
    source: Option<&openfnv_assets::AssetSource>,
    weather_root: Entity,
    paths: &[&str],
    root_placement: PrecipitationTransform,
    state: &mut PrecipitationState,
) {
    if let Some(old_current) = state.current.take() {
        if let Some(old_previous) = state.previous.take() {
            cache_root(assets, state, old_previous);
        }

        state.previous = Some(old_current);
    }

    state.active_paths = paths.iter().map(|path| (*path).to_string()).collect();

    let Some(source) = source else {
        return;
    };

    if paths.is_empty() {
        state.current = None;
        return;
    }

    let key: Vec<String> = paths.iter().map(|path| (*path).to_string()).collect();

    state.current = state.cached.remove(&key).or_else(|| {
        spawn_root(
            assets,
            source,
            weather_root,
            paths,
            is_snow_model(paths.first().copied().unwrap_or_default()),
            root_placement,
            &mut state.textures,
        )
    });
}

/// Despawns all precipitation roots and clears the active model paths.
pub(super) fn clear_roots(assets: &mut PrecipitationAssets, state: &mut PrecipitationState) {
    if let Some(root) = state.current.take() {
        despawn_root(assets, root);
    }

    if let Some(root) = state.previous.take() {
        despawn_root(assets, root);
    }

    for (_, root) in state.cached.drain() {
        despawn_root(assets, root);
    }

    state.scripted.clear(assets);
    state.active_paths.clear();
}

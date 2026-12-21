//! Retained weather precipitation roots across model switches.

use bevy::prelude::*;

use super::blend::{current_factor, previous_factor};
use super::root::{
    PrecipitationAssets, PrecipitationRoot, PrecipitationRootMarker, RootSpawn,
    update_root_simulations,
};
use super::{FrameInputs, PrecipitationState, apply_materials, set_root_visibility};

impl<'w, 's> PrecipitationAssets<'w, 's> {
    /// Caches the fading previous root once the transition finishes.
    pub(super) fn retire_previous(&mut self, state: &mut PrecipitationState, share: f32) {
        if share >= 1.0
            && let Some(old) = state.previous.take()
        {
            self.cache_root(state, old);
        }
    }

    /// Keeps a weather root hidden for a later model switch.
    fn cache_root(&mut self, state: &mut PrecipitationState, root: PrecipitationRoot) {
        if root.models.is_empty() {
            self.despawn_root(root);

            return;
        }

        if let Some(previous) = state.cached.insert(root.models.clone(), root) {
            self.despawn_root(previous);
        }
    }

    /// Applies blend factors, time and camera basis to active and cached roots.
    pub(super) fn apply_root_materials(
        &mut self,
        state: &mut PrecipitationState,
        inputs: &FrameInputs,
        share: f32,
    ) {
        let low = inputs.weather.low();
        let current = current_factor(share, low);
        let previous = previous_factor(share, inputs.weather.previous_high());
        let seconds = state.clock.seconds();
        let delta = inputs.step.seconds();

        if let Some(root) = state.current.as_mut() {
            update_root_simulations(&mut self.meshes, root, delta, inputs.camera.forward);
            apply_materials(
                &mut self.materials,
                root,
                current,
                seconds,
                delta,
                inputs.camera,
            );
        }

        if let Some(root) = state.previous.as_mut() {
            update_root_simulations(&mut self.meshes, root, delta, inputs.camera.forward);
            apply_materials(
                &mut self.materials,
                root,
                previous,
                seconds,
                delta,
                inputs.camera,
            );
        }

        for root in state.cached.values_mut() {
            update_root_simulations(&mut self.meshes, root, delta, inputs.camera.forward);
        }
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
        set_root_visibility(visibility, root.entity(), visible);
    }

    for root in state.cached.values() {
        set_root_visibility(visibility, root.entity(), false);
    }

    state.scripted.set_visibility(visibility, visible);
}

/// Returns whether the active model paths differ from the current paths.
pub(super) fn paths_changed(active: &[String], current: &[String]) -> bool {
    active.len() != current.len()
        || active
            .iter()
            .zip(current)
            .any(|(active, current)| active != current)
}

impl<'w, 's> PrecipitationAssets<'w, 's> {
    /// Replaces or reuses the current model root when weather model paths change.
    pub(super) fn sync_model(
        &mut self,
        source: Option<&openfnv_assets::AssetSource>,
        weather_root: Entity,
        spawn: RootSpawn<'_>,
        state: &mut PrecipitationState,
    ) {
        if let Some(old_current) = state.current.take() {
            if let Some(old_previous) = state.previous.take() {
                self.cache_root(state, old_previous);
            }

            state.previous = Some(old_current);
        }

        state.active_paths = spawn.paths.iter().map(|path| (*path).to_string()).collect();

        let Some(source) = source else {
            return;
        };

        if spawn.paths.is_empty() {
            state.current = None;

            return;
        }

        let key: Vec<String> = spawn.paths.iter().map(|path| (*path).to_string()).collect();

        state.current = state
            .cached
            .remove(&key)
            .or_else(|| self.spawn_root(source, weather_root, &mut state.textures, spawn));
    }

    /// Despawns all precipitation roots and clears the active model paths.
    pub(super) fn clear_roots(&mut self, state: &mut PrecipitationState) {
        if let Some(root) = state.current.take() {
            self.despawn_root(root);
        }

        if let Some(root) = state.previous.take() {
            self.despawn_root(root);
        }

        for (_, root) in std::mem::take(&mut state.cached) {
            self.despawn_root(root);
        }

        state.scripted.clear(self);
        state.active_paths.clear();
    }
}

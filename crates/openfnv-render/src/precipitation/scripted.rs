//! Scripted precipitation activator roots and their per-frame placement.

use std::collections::HashMap;

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_core::{Direction, Offset, Position};
use openfnv_formats_nif::PrecipitationTransform;
use openfnv_game::ActiveActivator;

use super::geometry::Random;
use super::root::{
    PrecipitationAssets, PrecipitationRoot, PrecipitationRootMarker, RootSpawn, despawn_root,
    spawn_root, system_transform, update_root_simulations,
};
use super::set_root_visibility;
use super::simulation::FrameHistory;

/// Per-frame inputs used to sync scripted activator roots.
pub(crate) struct ScriptedFrame<'a> {
    /// Archive source shared with the renderer.
    pub(crate) source: Option<&'a AssetSource>,

    /// Camera-relative parent for precipitation model roots.
    pub(crate) weather_root: Entity,

    /// Activators currently enabled by the script runtime.
    pub(crate) activators: &'a [ActiveActivator],

    /// Camera eye in game axes.
    pub(crate) eye: Position,

    /// Shared process random stream.
    pub(crate) random: &'a Random,

    /// Recorded frame steps before new roots spawn.
    pub(crate) history: &'a FrameHistory,
}

/// Stable reference identity and model that select one root.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ActivatorKey {
    /// Placed reference form.
    form: FormId,

    /// Model path relative to `Data\Meshes`.
    model: String,
}

impl ActivatorKey {
    /// Builds the binding key for one scripted activator.
    fn of(activator: &ActiveActivator) -> Self {
        Self {
            form: activator.form,
            model: activator.model.clone(),
        }
    }
}

/// One cached scripted root and whether its activator is currently enabled.
struct ScriptedRoot {
    /// Stable activator binding identity.
    key: ActivatorKey,

    /// Model root and particle systems.
    root: PrecipitationRoot,

    /// Whether the binding is enabled by the script now.
    active: bool,
}

/// Script-enabled activator roots and the activators they represent.
#[derive(Default)]
pub(crate) struct ScriptedPrecipitation {
    /// One cached precipitation root per seen activator binding.
    entries: Vec<ScriptedRoot>,
}

impl ScriptedPrecipitation {
    /// Binds script activators to persistent roots without resetting simulations.
    ///
    /// Roots stay hidden and keep simulating while their activator is disabled
    /// or a script swaps the active model, so moving or re-enabling a binding
    /// continues its running state.
    pub(crate) fn sync(
        &mut self,
        assets: &mut PrecipitationAssets<'_, '_>,
        frame: ScriptedFrame<'_>,
        textures: &mut HashMap<String, Handle<Image>>,
        transforms: &mut Query<&mut Transform, With<PrecipitationRootMarker>>,
    ) {
        let Some(source) = frame.source else {
            return;
        };

        for entry in &mut self.entries {
            entry.active = false;
        }

        for activator in frame.activators {
            let key = ActivatorKey::of(activator);
            let placement = activator_placement(activator, frame.eye);

            if let Some(entry) = self
                .entries
                .iter_mut()
                .find(|entry| !entry.active && entry.key == key)
            {
                entry.active = true;
                set_root_placement(assets, &mut entry.root, placement, transforms);
                continue;
            }

            let paths = [activator.model.as_str()];

            let spawn = RootSpawn {
                paths: &paths,
                placement,
                random: frame.random,
                history: frame.history,
            };

            if let Some(root) = spawn_root(assets, source, frame.weather_root, textures, spawn) {
                self.entries.push(ScriptedRoot {
                    key,
                    root,
                    active: true,
                });
            }
        }
    }

    /// Applies full particle count, time and camera basis to every cached root.
    pub(crate) fn apply_materials(
        &mut self,
        assets: &mut PrecipitationAssets<'_, '_>,
        seconds: f32,
        frame_seconds: f32,
        camera_right: Direction,
        camera_up: Direction,
        camera_forward: Direction,
    ) {
        for entry in &mut self.entries {
            update_root_simulations(
                &mut assets.meshes,
                &mut entry.root,
                frame_seconds,
                camera_forward,
            );
            super::apply_materials(
                &mut assets.materials,
                &entry.root,
                1.0,
                seconds,
                frame_seconds,
                camera_right,
                camera_up,
            );
        }
    }

    /// Updates visibility for active and cached scripted roots.
    pub(crate) fn set_visibility(
        &self,
        visibility: &mut Query<&mut Visibility, With<PrecipitationRootMarker>>,
        visible: bool,
    ) {
        for entry in &self.entries {
            set_root_visibility(visibility, entry.root.entity, visible && entry.active);
        }
    }

    /// Returns whether any cached scripted root exists.
    pub(crate) fn has_roots(&self) -> bool {
        !self.entries.is_empty()
    }

    /// Despawns all scripted roots, including cached hidden bindings.
    pub(crate) fn clear(&mut self, assets: &mut PrecipitationAssets<'_, '_>) {
        for entry in self.entries.drain(..) {
            despawn_root(assets, entry.root);
        }
    }
}

/// Builds the model-root placement from an activator world pose and camera eye.
fn activator_placement(activator: &ActiveActivator, eye: Position) -> PrecipitationTransform {
    let position = activator.transform.position;

    PrecipitationTransform {
        rotation: crate::transform::pose_rotation(activator.transform.rotation),
        translation: Offset::new(position.x - eye.x, position.y - eye.y, position.z - eye.z),
        scale: activator.scale,
    }
}

/// Moves one root and updates the material placements under it.
fn set_root_placement(
    assets: &mut PrecipitationAssets<'_, '_>,
    root: &mut PrecipitationRoot,
    placement: PrecipitationTransform,
    transforms: &mut Query<&mut Transform, With<PrecipitationRootMarker>>,
) {
    if root.placement == placement {
        return;
    }

    root.placement = placement;

    if let Ok(mut transform) = transforms.get_mut(root.entity) {
        *transform = system_transform(&placement);
    }

    for visual in &root.systems {
        let composed = placement.then_child(&visual.system_placement);

        if let Some(mut material) = assets.materials.get_mut(&visual.material) {
            material.set_placement(composed);
        }
    }
}

#[cfg(test)]
mod tests;

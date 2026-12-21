//! Scripted precipitation activator roots and their per-frame placement.

use std::collections::HashMap;

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_core::{Basis, Offset, Position};
use openfnv_formats_nif::{PrecipitationTransform, TransformScale};
use openfnv_game::ActiveActivator;

use super::geometry::Random;
use super::root::{
    PrecipitationAssets, PrecipitationRoot, PrecipitationRootMarker, RootSpawn, system_transform,
    update_root_simulations,
};
use super::set_root_visibility;
use super::simulation::FrameHistory;

/// Camera-relative parent entity for scripted precipitation roots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WeatherRootEntity {
    /// Camera-relative weather root entity.
    entity: Entity,
}

impl WeatherRootEntity {
    /// Wraps the weather root entity for scripted root spawning.
    #[must_use]
    pub(crate) const fn new(entity: Entity) -> Self {
        Self { entity }
    }

    /// Returns the weather root entity.
    #[must_use]
    pub(crate) const fn entity(self) -> Entity {
        self.entity
    }
}

/// Per-frame inputs used to sync scripted activator roots.
pub(crate) struct ScriptedFrame<'a> {
    /// Archive source shared with the renderer.
    pub(crate) source: Option<&'a AssetSource>,

    /// Camera-relative parent for precipitation model roots.
    pub(crate) host: WeatherRootEntity,

    /// Activators currently enabled by the script runtime.
    pub(crate) activators: &'a [ActiveActivator],

    /// Camera eye in game axes.
    pub(crate) eye: Position,

    /// Shared process random stream.
    pub(crate) random: &'a Random,

    /// Recorded frame steps before new roots spawn.
    pub(crate) history: &'a FrameHistory,
}

/// Model path relative to `Data\Meshes` for one scripted activator.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ActivatorModel {
    /// Model archive path.
    path: String,
}

impl ActivatorModel {
    /// Builds an activator model path from an owned string.
    fn new(path: &str) -> Self {
        Self {
            path: path.to_string(),
        }
    }
}

/// Stable reference identity and model that select one root.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ActivatorKey {
    /// Placed reference form.
    form: FormId,

    /// Model path relative to `Data\Meshes`.
    model: ActivatorModel,
}

impl ActivatorKey {
    /// Builds the binding key for one scripted activator.
    fn of(activator: &ActiveActivator) -> Self {
        Self {
            form: activator.form,
            model: ActivatorModel::new(&activator.model),
        }
    }
}

/// Whether a cached scripted binding is currently enabled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ActivatorEnabled {
    /// Whether the script currently enables the binding.
    active: bool,
}

impl ActivatorEnabled {
    /// Builds the enabled state for a freshly spawned binding.
    const fn new(active: bool) -> Self {
        Self { active }
    }

    /// Marks the binding enabled for the current script sweep.
    fn activate(&mut self) {
        self.active = true;
    }

    /// Marks the binding disabled for the current script sweep.
    fn deactivate(&mut self) {
        self.active = false;
    }

    /// Returns whether the binding is enabled.
    const fn is_active(self) -> bool {
        self.active
    }
}

/// One cached scripted root and whether its activator is currently enabled.
struct ScriptedRoot {
    /// Stable activator binding identity.
    key: ActivatorKey,

    /// Model root and particle systems.
    root: PrecipitationRoot,

    /// Whether the binding is enabled by the script now.
    enabled: ActivatorEnabled,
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
            entry.enabled.deactivate();
        }

        for activator in frame.activators {
            let key = ActivatorKey::of(activator);
            let placement = activator_placement(activator, frame.eye);

            if let Some(entry) = self
                .entries
                .iter_mut()
                .find(|entry| !entry.enabled.is_active() && entry.key == key)
            {
                entry.enabled.activate();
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

            if let Some(root) = assets.spawn_root(source, frame.host.entity(), textures, spawn) {
                self.entries.push(ScriptedRoot {
                    key,
                    root,
                    enabled: ActivatorEnabled::new(true),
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
        camera: Basis,
    ) {
        for entry in &mut self.entries {
            update_root_simulations(
                &mut assets.meshes,
                &mut entry.root,
                frame_seconds,
                camera.forward,
            );
            super::apply_materials(
                &mut assets.materials,
                &entry.root,
                1.0,
                seconds,
                frame_seconds,
                camera,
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
            set_root_visibility(
                visibility,
                entry.root.entity(),
                visible && entry.enabled.is_active(),
            );
        }
    }

    /// Returns whether any cached scripted root exists.
    pub(crate) fn has_roots(&self) -> bool {
        !self.entries.is_empty()
    }

    /// Despawns all scripted roots, including cached hidden bindings.
    pub(crate) fn clear(&mut self, assets: &mut PrecipitationAssets<'_, '_>) {
        for entry in self.entries.drain(..) {
            assets.despawn_root(entry.root);
        }
    }
}

/// Builds the model-root placement from an activator world pose and camera eye.
fn activator_placement(activator: &ActiveActivator, eye: Position) -> PrecipitationTransform {
    let position = activator.transform.position;

    PrecipitationTransform {
        rotation: activator.transform.rotation.matrix(),
        translation: Offset::new(position.x - eye.x, position.y - eye.y, position.z - eye.z),
        scale: TransformScale::new(activator.scale),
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

    if let Ok(mut transform) = transforms.get_mut(root.entity()) {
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

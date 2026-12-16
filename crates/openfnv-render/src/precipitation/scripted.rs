//! Scripted precipitation activator roots and their per-frame placement.

use std::collections::HashMap;

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_formats_nif::{PrecipitationTransform, is_snow_model};
use openfnv_game::ActiveActivator;

use super::material::PrecipitationMaterial;
use super::root::{
    PrecipitationAssets, PrecipitationRoot, PrecipitationRootMarker, despawn_root, spawn_root,
    system_transform,
};

/// Per-frame inputs used to sync scripted activator roots.
pub(crate) struct ScriptedFrame<'a> {
    /// Archive source shared with the renderer.
    pub(crate) source: Option<&'a AssetSource>,

    /// Camera-relative parent for precipitation model roots.
    pub(crate) weather_root: Entity,

    /// Activators currently enabled by the script runtime.
    pub(crate) activators: &'a [ActiveActivator],

    /// Camera eye in game axes.
    pub(crate) eye: [f32; 3],
}

/// Script-enabled activator roots and the activators they represent.
#[derive(Default)]
pub(crate) struct ScriptedPrecipitation {
    /// One precipitation root per enabled activator model.
    roots: Vec<PrecipitationRoot>,

    /// Activator list that produced the current roots.
    key: Vec<ActiveActivator>,
}

impl ScriptedPrecipitation {
    /// Creates or replaces roots when the active activator set changes.
    pub(crate) fn sync(
        &mut self,
        assets: &mut PrecipitationAssets<'_, '_>,
        frame: ScriptedFrame<'_>,
        textures: &mut HashMap<String, Handle<Image>>,
        transforms: &mut Query<&mut Transform, With<PrecipitationRootMarker>>,
    ) {
        if self.key == frame.activators
            && (!self.roots.is_empty() || frame.activators.is_empty() || frame.source.is_none())
        {
            self.update_placements(assets, frame.activators, frame.eye, transforms);
            return;
        }

        self.clear(assets);
        self.key = frame.activators.to_vec();

        let Some(source) = frame.source else {
            return;
        };

        for activator in frame.activators {
            let placement = activator_placement(activator, frame.eye);
            let paths = [activator.model.as_str()];

            if let Some(root) = spawn_root(
                assets,
                source,
                frame.weather_root,
                &paths,
                is_snow_model(&activator.model),
                placement,
                textures,
            ) {
                self.roots.push(root);
            }
        }
    }

    /// Updates each root placement relative to the camera eye.
    pub(crate) fn update_placements(
        &mut self,
        assets: &mut PrecipitationAssets<'_, '_>,
        activators: &[ActiveActivator],
        eye: [f32; 3],
        transforms: &mut Query<&mut Transform, With<PrecipitationRootMarker>>,
    ) {
        for (root, activator) in self.roots.iter_mut().zip(activators) {
            let placement = activator_placement(activator, eye);
            set_root_placement(assets, root, placement, transforms);
        }
    }

    /// Applies full particle count, time and camera basis to scripted roots.
    pub(crate) fn apply_materials(
        &self,
        materials: &mut Assets<PrecipitationMaterial>,
        seconds: f32,
        frame_seconds: f32,
        camera_right: [f32; 3],
        camera_up: [f32; 3],
    ) {
        for root in &self.roots {
            super::apply_materials(
                materials,
                root,
                1.0,
                seconds,
                frame_seconds,
                camera_right,
                camera_up,
            );
        }
    }

    /// Returns the scripted roots for visibility updates.
    pub(crate) fn roots(&self) -> impl Iterator<Item = &PrecipitationRoot> {
        self.roots.iter()
    }

    /// Returns whether any scripted root exists.
    pub(crate) fn has_roots(&self) -> bool {
        !self.roots.is_empty()
    }

    /// Despawns all scripted roots and clears the activator key.
    pub(crate) fn clear(&mut self, assets: &mut PrecipitationAssets<'_, '_>) {
        for root in self.roots.drain(..) {
            despawn_root(assets, root);
        }

        self.key.clear();
    }
}

/// Builds the model-root placement from an activator world pose and camera eye.
fn activator_placement(activator: &ActiveActivator, eye: [f32; 3]) -> PrecipitationTransform {
    let position = activator.transform.position;

    PrecipitationTransform {
        rotation: crate::transform::pose_rotation(activator.transform.rotation),
        translation: [
            position.x - eye[0],
            position.y - eye[1],
            position.z - eye[2],
        ],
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

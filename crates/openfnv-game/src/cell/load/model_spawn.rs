//! Standalone model spawning for entities outside the cell loader.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{AssetConversion, AssetSourceResource, spawn_converted_nif};

use super::model::NifCache;
use crate::cell::static_models::PlacedModel;

/// The caches needed to spawn one standalone model.
#[derive(SystemParam)]
pub(crate) struct ModelSpawner<'w> {
    /// Shared mesh, material, and image conversion caches.
    conversion: ResMut<'w, AssetConversion>,

    /// Parsed NIF files shared by every placed instance.
    nif: ResMut<'w, NifCache>,

    /// The synchronous asset source.
    source: Option<Res<'w, AssetSourceResource>>,

    /// Image assets.
    images: Option<ResMut<'w, Assets<Image>>>,

    /// Material assets.
    materials: Option<ResMut<'w, Assets<StandardMaterial>>>,

    /// Mesh assets.
    meshes: Option<ResMut<'w, Assets<Mesh>>>,
}

impl ModelSpawner<'_> {
    /// Spawns one NIF under a parent with an identity local transform.
    pub(crate) fn spawn(&mut self, commands: &mut Commands, path: &str, parent: Entity) -> bool {
        let Some(source) = self.source.as_deref() else {
            return false;
        };
        let (Some(meshes), Some(materials), Some(images)) = (
            self.meshes.as_deref_mut(),
            self.materials.as_deref_mut(),
            self.images.as_deref_mut(),
        ) else {
            return false;
        };
        let model = PlacedModel {
            path: path.to_string(),
            transform: Transform::IDENTITY,
        };
        let Some((path, nif)) = self.nif.open_model(source.source.as_ref(), &model) else {
            return false;
        };
        let converted = self.conversion.convert_nif(
            &path,
            nif.scene(),
            source.source.as_ref(),
            meshes,
            materials,
            images,
        );
        let roots = spawn_converted_nif(commands, &converted, Transform::IDENTITY);

        for root in roots {
            commands.entity(root).insert(ChildOf(parent));
        }

        true
    }
}

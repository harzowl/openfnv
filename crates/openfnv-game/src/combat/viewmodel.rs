//! First-person equipped-weapon model.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::FirstPersonCamera;
use tracing::warn;

use super::equipped_weapon;
use crate::cell::{ModelSpawner, PluginLoadOrder};
use crate::containers::PlayerInventory;
use crate::inventory::Equipment;

/// TEMPORARY: provisional first-person weapon placement in camera space.
/// Replace it with the weapon's first-person animation data in #375.
const VIEWMODEL_TRANSLATION: Vec3 = Vec3::new(11.0, -16.0, -21.5);

/// TEMPORARY: provisional first-person weapon scale. Replace it with the
/// first-person model scale in #375.
const VIEWMODEL_SCALE: f32 = 1.0;

/// Marks the first-person weapon anchor.
#[derive(Component)]
pub(super) struct WeaponViewmodel;

/// State used to rebuild and place the first-person weapon.
#[derive(SystemParam)]
pub(super) struct ViewmodelInput<'w, 's> {
    /// The validated load order.
    order: Option<Res<'w, PluginLoadOrder>>,

    /// Equipped items.
    equipment: Res<'w, Equipment>,

    /// Player inventory.
    inventory: Res<'w, PlayerInventory>,

    /// The render shell camera.
    cameras: Query<'w, 's, Entity, With<FirstPersonCamera>>,

    /// Existing weapon anchors.
    existing: Query<'w, 's, Entity, With<WeaponViewmodel>>,
}

/// Rebuilds the first-person weapon when the equipped weapon changes and
/// follows the debug placement sliders.
pub(super) fn sync_viewmodel(
    mut commands: Commands,
    mut spawner: ModelSpawner,
    input: ViewmodelInput,
    mut equipped: Local<Option<u64>>,
) {
    let spawned = !input.existing.is_empty();
    let weapon = equipped_weapon(input.order.as_deref(), &input.equipment, &input.inventory);

    if *equipped == input.equipment.weapon && spawned == input.equipment.weapon.is_some() {
        return;
    }

    for entity in &input.existing {
        commands.entity(entity).despawn();
    }

    *equipped = input.equipment.weapon;

    let Some(weapon) = weapon else {
        return;
    };
    let Some(path) = weapon.model else {
        return;
    };
    let Ok(camera) = input.cameras.single() else {
        return;
    };

    let anchor = commands
        .spawn((
            WeaponViewmodel,
            Transform {
                translation: VIEWMODEL_TRANSLATION,
                rotation: viewmodel_rotation(),
                scale: Vec3::splat(VIEWMODEL_SCALE),
            },
            Visibility::Inherited,
        ))
        .id();

    commands.entity(camera).add_child(anchor);

    if !spawner.spawn(&mut commands, path.as_str(), anchor) {
        warn!(model = %path, "first-person weapon model could not be spawned");
    }
}

/// Rotates a converted weapon model so its barrel points down the crosshair.
///
/// Converted weapon meshes keep their authored axes: the barrel runs along
/// `+X`, the slide up the `-Z` axis and the sides along `+Y`. Camera space
/// needs the barrel on `-Z`, up on `+Y` and the sides on `X`.
fn viewmodel_rotation() -> Quat {
    Quat::from_mat3(&Mat3::from_cols(Vec3::NEG_Z, Vec3::X, Vec3::NEG_Y))
}

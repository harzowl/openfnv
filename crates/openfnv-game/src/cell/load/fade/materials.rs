//! Per-cell material clones and alpha for streamed object fades.

use std::collections::HashMap;

use bevy::light::NotShadowCaster;
use bevy::prelude::*;

use super::super::terrain::TerrainMesh;
use super::super::water::WaterPlane;
use super::CellFade;

/// Temporary material clones for one fading cell.
#[derive(Default)]
pub(super) struct FadeMaterials {
    /// Clone used for each original material in the cell.
    clone_for: HashMap<Handle<StandardMaterial>, Handle<StandardMaterial>>,

    /// Original material behind each clone.
    original_for: HashMap<Handle<StandardMaterial>, Handle<StandardMaterial>>,

    /// Source alpha of each clone.
    alpha_for: HashMap<Handle<StandardMaterial>, f32>,
}

/// Marks a mesh whose shadow casting was disabled for a cell fade.
#[derive(Component)]
pub(crate) struct FadeNoShadow;

/// Object meshes and their fade markers under a cell root.
pub(crate) type FadeMeshes<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut MeshMaterial3d<StandardMaterial>,
        Option<&'static NotShadowCaster>,
        Option<&'static FadeNoShadow>,
    ),
    (Without<TerrainMesh>, Without<WaterPlane>),
>;

/// Points every object mesh at this cell's fading material clone.
pub(super) fn apply_cell_fade(
    commands: &mut Commands,
    root: Entity,
    fade: &mut CellFade,
    materials: &mut Assets<StandardMaterial>,
    children: &Query<&Children>,
    meshes: &mut FadeMeshes,
) {
    for entity in children.iter_descendants(root) {
        let Ok((mut material, shadow, fade_shadow)) = meshes.get_mut(entity) else {
            continue;
        };

        fade_mesh(
            commands,
            entity,
            &mut material,
            shadow,
            fade_shadow,
            fade,
            materials,
        );
    }
}

/// Applies one mesh's fading material clone and alpha.
fn fade_mesh(
    commands: &mut Commands,
    entity: Entity,
    material: &mut MeshMaterial3d<StandardMaterial>,
    shadow: Option<&NotShadowCaster>,
    fade_shadow: Option<&FadeNoShadow>,
    fade: &mut CellFade,
    materials: &mut Assets<StandardMaterial>,
) {
    let level = fade.level;
    let handle = material.0.clone();

    if fade.materials.original_for.contains_key(&handle) {
        let base = fade
            .materials
            .alpha_for
            .get(&handle)
            .copied()
            .unwrap_or(1.0);

        set_alpha(materials, &handle, base * level);

        return;
    }

    let clone = if let Some(clone) = fade.materials.clone_for.get(&handle) {
        clone.clone()
    } else {
        let Some(source) = materials.get(&handle) else {
            return;
        };
        let mut clone = source.clone();
        clone.alpha_mode = AlphaMode::Blend;

        let source_alpha = clone.base_color.alpha();
        let clone = materials.add(clone);

        fade.materials
            .clone_for
            .insert(handle.clone(), clone.clone());
        fade.materials.original_for.insert(clone.clone(), handle);
        fade.materials.alpha_for.insert(clone.clone(), source_alpha);

        clone
    };

    let base = fade.materials.alpha_for.get(&clone).copied().unwrap_or(1.0);

    set_alpha(materials, &clone, base * level);
    material.0 = clone;

    if shadow.is_none() && fade_shadow.is_none() {
        commands
            .entity(entity)
            .insert((NotShadowCaster, FadeNoShadow));
    }
}

/// Sets one material clone's base alpha.
fn set_alpha(
    materials: &mut Assets<StandardMaterial>,
    handle: &Handle<StandardMaterial>,
    alpha: f32,
) {
    if let Some(mut material) = materials.get_mut(handle) {
        material.base_color.set_alpha(alpha);
    }
}

/// Restores the shared materials after a cell has fully faded in.
pub(super) fn restore_cell_materials(
    materials: &mut Assets<StandardMaterial>,
    children: &Query<&Children>,
    meshes: &mut FadeMeshes,
    commands: &mut Commands,
    root: Entity,
    fade: &mut CellFade,
) {
    for entity in children.iter_descendants(root) {
        let Ok((mut material, _, fade_shadow)) = meshes.get_mut(entity) else {
            continue;
        };

        if let Some(original) = fade.materials.original_for.get(&material.0) {
            material.0 = original.clone();
        }

        if fade_shadow.is_some() {
            commands
                .entity(entity)
                .remove::<NotShadowCaster>()
                .remove::<FadeNoShadow>();
        }
    }

    remove_clones(&mut fade.materials, materials);
}

/// Drops the temporary material assets of one cell.
pub(super) fn remove_clones(fade: &mut FadeMaterials, materials: &mut Assets<StandardMaterial>) {
    for clone in fade.clone_for.values() {
        materials.remove(clone.id());
    }

    fade.clone_for.clear();
    fade.original_for.clear();
    fade.alpha_for.clear();
}

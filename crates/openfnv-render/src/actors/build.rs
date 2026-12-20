//! Runtime actor snapshots and Bevy entity construction.

use std::sync::Arc;

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{ByteRgba, FormId, TransformMatrix};
use openfnv_data::FaceGenValues;
use openfnv_game::Session;
use openfnv_models::{
    ActorPartKind, ModelCache, RaceActorPart, actor_facegen_values, actor_hair_color,
    actor_render_parts, race_body_facegen_model, reference_transform,
};
use openfnv_world::World;

use super::facegen::FaceGenCache;
use super::part::{PartBuild, build_part};
use super::{ActorAssetStores, ActorInstance, ActorPart};
use crate::GameAssets;
use crate::scene::assets::ActorTextureCache;

/// One placed actor captured from the world before asset loading.
pub(super) struct ActorSnapshot {
    /// Placed reference FormID.
    reference: FormId,

    /// Reference model-to-world transform.
    pub(super) transform: TransformMatrix,

    /// Skeleton model path when the actor base names one.
    skeleton: Option<String>,

    /// Race, face, body and hair parts in assembly order.
    parts: Vec<RaceActorPart>,

    /// Eye texture path selected from the actor's eye-colour record.
    pub(super) eye_texture: Option<String>,

    /// Hair tint from the actor base record.
    pub(super) hair_color: ByteRgba,

    /// Combined race and actor FaceGen shape/texture coordinates.
    pub(super) facegen: FaceGenValues,

    /// Whether equipped headwear selects the hat hair variant.
    pub(super) wearing_headgear: bool,

    /// Race body FaceGen texture-model path for skin modulation.
    pub(super) body_facegen_model: Option<String>,

    /// Default locomotion idle path for the actor's sex.
    default_idle: Option<String>,

    /// Walking locomotion clip path for the actor's sex.
    walk_idle: Option<String>,
}

/// Spawns every enabled placed actor in one cell and returns their instances.
pub(super) fn spawn_cell_actors(
    commands: &mut Commands,
    assets: &GameAssets,
    session: &Session,
    cell: FormId,
    stores: &mut ActorAssetStores<'_>,
) -> Vec<ActorInstance> {
    let source = assets.source.clone();
    let cache = assets.model_cache_handle();
    let snapshots = snapshot_cell_actors(session, cell);
    let mut facegen_cache = FaceGenCache::default();
    let mut texture_cache = ActorTextureCache::default();

    snapshots
        .into_iter()
        .filter_map(|snapshot| {
            spawn_actor(
                commands,
                &source,
                &cache,
                snapshot,
                &mut facegen_cache,
                &mut texture_cache,
                stores,
            )
        })
        .collect()
}

/// Captures placed actor references and their parts under the world lock.
fn snapshot_cell_actors(session: &Session, cell: FormId) -> Vec<ActorSnapshot> {
    let world = session.world_handle();
    let world = world
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let Some(cell_handle) = world.cell_by_id(cell) else {
        return Vec::new();
    };
    let Some(cell_data) = world.cell(cell_handle) else {
        return Vec::new();
    };
    let mut snapshots = Vec::new();

    for handle in cell_data.references().iter().copied() {
        if !world.reference_enabled(handle) {
            continue;
        }

        let Some(reference) = world.reference(handle) else {
            continue;
        };
        let Some(snapshot) = actor_snapshot(&world, reference) else {
            continue;
        };

        snapshots.push(snapshot);
    }

    snapshots
}

/// Returns the default idle and walking clip paths for an actor skeleton.
pub(super) fn locomotion_paths(skeleton: Option<&str>, female: bool) -> (String, String) {
    let model_dir = skeleton
        .and_then(|path| path.rsplit_once('\\').map(|(dir, _)| dir))
        .filter(|dir| !dir.is_empty())
        .unwrap_or("Characters\\_Male");
    let default_idle = format!("{model_dir}\\locomotion\\mtidle.kf");
    let sex_dir = if female { "female" } else { "male" };
    let walk_idle = format!("{model_dir}\\locomotion\\{sex_dir}\\mtforward.kf");

    (default_idle, walk_idle)
}

/// Builds one snapshot from a placed reference's actor base and race data.
fn actor_snapshot(world: &World, reference: &openfnv_world::Reference) -> Option<ActorSnapshot> {
    let base = world
        .form_data(reference.base())
        .map(openfnv_world::Form::id)?;
    let actor = world.actor_base_by_form(base)?;
    let race = actor.race?;
    let female = actor.is_female();
    let owner = world
        .form_data(reference.form())
        .map(openfnv_world::Form::id)?;
    let (parts, equipment) = actor_render_parts(world, base)?;
    let wearing_headgear = equipment.wearing_headgear();
    let eye_texture = actor
        .eyes
        .and_then(|form| world.eyes_by_form(form))
        .and_then(|eyes| eyes.texture.clone());

    let (default_idle, walk_idle) = locomotion_paths(actor.model.as_deref(), female);

    Some(ActorSnapshot {
        reference: owner,
        transform: reference_transform(reference.data()),
        skeleton: actor.model.clone(),
        parts,
        eye_texture,
        hair_color: actor_hair_color(world, base),
        facegen: actor_facegen_values(world, base, female),
        wearing_headgear,
        body_facegen_model: race_body_facegen_model(world, race, female),
        default_idle: Some(default_idle),
        walk_idle: Some(walk_idle),
    })
}

/// Builds and spawns one actor from its captured snapshot.
fn spawn_actor(
    commands: &mut Commands,
    source: &AssetSource,
    cache: &ModelCache,
    snapshot: ActorSnapshot,
    facegen_cache: &mut FaceGenCache,
    texture_cache: &mut ActorTextureCache,
    stores: &mut ActorAssetStores<'_>,
) -> Option<ActorInstance> {
    let hierarchy = snapshot
        .skeleton
        .as_deref()
        .and_then(|path| cache.model(source, path))
        .map(|model| model.hierarchy().to_vec())
        .unwrap_or_default();
    let parts = build_actor_parts(
        commands,
        source,
        cache,
        &snapshot,
        facegen_cache,
        texture_cache,
        stores,
    );
    let head_inverse_bind = parts
        .iter()
        .find(|part| part.kind == ActorPartKind::Head)
        .and_then(|part| part.model.inverse_bind("Bip01 Head"));

    Some(ActorInstance {
        reference: snapshot.reference,
        transform: snapshot.transform,
        phase: f32::from(snapshot.reference.plugin_id().raw()) * 0.37
            + (snapshot.reference.object_id().raw() % 628) as f32 / 100.0,
        hierarchy,
        head_inverse_bind,
        parts,
        default_idle: snapshot.default_idle,
        walk_idle: snapshot.walk_idle,
        animation_source: None,
        animation_sequence: None,
        animation_start: 0.0,
        animation_speed: 1.0,
        animation_looping: true,
    })
}

/// Builds every render part of one actor snapshot.
fn build_actor_parts(
    commands: &mut Commands,
    source: &AssetSource,
    cache: &ModelCache,
    snapshot: &ActorSnapshot,
    facegen_cache: &mut FaceGenCache,
    texture_cache: &mut ActorTextureCache,
    stores: &mut ActorAssetStores<'_>,
) -> Vec<ActorPart> {
    let mut parts = Vec::new();

    for part in &snapshot.parts {
        let Some(model) = cache.model(source, &part.model) else {
            tracing::warn!(model = part.model, "actor part model missing");

            continue;
        };
        let Some(scene) = model.scene() else {
            continue;
        };

        for (mesh_index, source_mesh) in scene.meshes.iter().enumerate() {
            let input = PartBuild {
                part,
                model: Arc::clone(&model),
                mesh_index,
                mesh: source_mesh,
            };

            if let Some(built) = build_part(
                commands,
                source,
                snapshot,
                input,
                facegen_cache,
                texture_cache,
                stores,
            ) {
                parts.push(built);
            }
        }
    }

    parts
}

#[cfg(test)]
mod tests {
    use super::locomotion_paths;

    #[test]
    fn locomotion_paths_use_the_sex_subfolder_for_walking_clips() {
        assert_eq!(
            locomotion_paths(Some(r"Characters\_Male\skeleton.nif"), false),
            (
                r"Characters\_Male\locomotion\mtidle.kf".to_string(),
                r"Characters\_Male\locomotion\male\mtforward.kf".to_string(),
            )
        );
        assert_eq!(
            locomotion_paths(Some(r"Characters\_Male\skeleton.nif"), true).1,
            r"Characters\_Male\locomotion\female\mtforward.kf"
        );
    }
}

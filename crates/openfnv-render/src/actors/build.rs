//! Runtime actor snapshots and Bevy entity construction.

use std::sync::Arc;

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{FormId, TransformMatrix};
use openfnv_formats_nif::Mesh as NifMesh;
use openfnv_game::Session;
use openfnv_models::{
    ActorPartKind, Model, ModelCache, RaceActorPart, actor_equipment_parts, actor_head_model,
    hair_actor_part, race_actor_parts, reference_transform,
};
use openfnv_world::World;

use super::morphs::FaceMorphs;
use super::{ActorAssetStores, ActorInstance, ActorPart};
use crate::scene::assets::{
    load_texture_handle, material_from_scene, mesh_from_vertices, resolve_actor_texture_path,
    source_scene_mesh,
};
use crate::{GameAssets, RenderMaterial, Vertex};

/// One placed actor captured from the world before asset loading.
struct ActorSnapshot {
    /// Placed reference FormID.
    reference: FormId,

    /// Reference model-to-world transform.
    transform: TransformMatrix,

    /// Skeleton model path when the actor base names one.
    skeleton: Option<String>,

    /// Race, face, body and hair parts in assembly order.
    parts: Vec<RaceActorPart>,

    /// Eye texture path selected from the actor's eye-colour record.
    eye_texture: Option<String>,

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

    snapshots
        .into_iter()
        .filter_map(|snapshot| spawn_actor(commands, &source, &cache, snapshot, stores))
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
    let mut parts = race_actor_parts(world, race, female);
    let head = actor_head_model(&parts).map(str::to_string);

    if let (Some(head), Some(hair)) = (head, actor.hair)
        && let Some(part) = hair_actor_part(world, hair, &head)
    {
        parts.push(part);
    }

    parts.extend(actor_equipment_parts(world, base, female));

    let eye_texture = actor
        .eyes
        .and_then(|form| world.eyes_by_form(form))
        .and_then(|eyes| eyes.texture.clone());

    let default_idle = "Characters\\_Male\\locomotion\\mtidle.kf".to_string();
    let walk_idle = if female {
        "Characters\\_Male\\locomotion\\female\\mtforward.kf".to_string()
    } else {
        "Characters\\_Male\\locomotion\\mtforward.kf".to_string()
    };

    Some(ActorSnapshot {
        reference: owner,
        transform: reference_transform(reference.data()),
        skeleton: actor.model.clone(),
        parts,
        eye_texture,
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
    stores: &mut ActorAssetStores<'_>,
) -> Option<ActorInstance> {
    let hierarchy = snapshot
        .skeleton
        .as_deref()
        .and_then(|path| cache.model(source, path))
        .map(|model| model.hierarchy().to_vec())
        .unwrap_or_default();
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
            let Some(built) = build_part(commands, source, &snapshot, input, stores) else {
                continue;
            };

            parts.push(built);
        }
    }

    Some(ActorInstance {
        reference: snapshot.reference,
        transform: snapshot.transform,
        phase: f32::from(snapshot.reference.plugin_id().raw()) * 0.37
            + (snapshot.reference.object_id().raw() % 628) as f32 / 100.0,
        hierarchy,
        parts,
        default_idle: snapshot.default_idle,
        walk_idle: snapshot.walk_idle,
        animation_source: None,
        animation_sequence: None,
        animation_start: 0.0,
        animation_looping: true,
    })
}

/// Inputs for building one source mesh of an actor part.
struct PartBuild<'a> {
    /// Actor part role and model path.
    part: &'a RaceActorPart,

    /// Parsed part model owning the source mesh.
    model: Arc<Model>,

    /// Index of the source mesh in the model scene.
    mesh_index: usize,

    /// Source NIF mesh.
    mesh: &'a NifMesh,
}

/// Builds one actor mesh part, its material, texture and entity.
fn build_part(
    commands: &mut Commands,
    source: &AssetSource,
    snapshot: &ActorSnapshot,
    input: PartBuild<'_>,
    stores: &mut ActorAssetStores<'_>,
) -> Option<ActorPart> {
    let path = resolve_actor_texture_path(
        input.mesh,
        snapshot.eye_texture.as_deref(),
        input.part.kind == ActorPartKind::Face,
    );
    let image = path.and_then(|path| load_texture_handle(source, path, &mut stores.images));
    let render_material = RenderMaterial::from_nif(&input.mesh.material);
    let scene_mesh = source_scene_mesh(render_material, image.is_some());
    let material = material_from_scene(&scene_mesh, std::slice::from_ref(&image));
    let material_handle = stores.materials.add(material);
    let world = snapshot.transform.multiply(&input.mesh.world);
    let vertices = Vertex::from_mesh_with_world(input.mesh, &world);
    let bevy_mesh = mesh_from_vertices(&vertices, &input.mesh.geometry.indices, |color| color)?;
    let mesh_handle = stores.meshes.add(bevy_mesh);
    let entity = commands
        .spawn((
            Mesh3d(mesh_handle.clone()),
            MeshMaterial3d(material_handle.clone()),
            Transform::IDENTITY,
            Visibility::Visible,
        ))
        .id();
    let lower_jaw = input.part.kind == ActorPartKind::Face && is_lower_jaw_part(&input.part.model);
    let morphs = match input.part.kind {
        ActorPartKind::Head | ActorPartKind::Face => FaceMorphs::load(
            source,
            &input.part.model,
            input.mesh.geometry.positions.len(),
        ),
        ActorPartKind::Body
        | ActorPartKind::Hair
        | ActorPartKind::Equipment
        | ActorPartKind::Weapon => None,
    };

    Some(ActorPart {
        kind: input.part.kind,
        entity,
        mesh_handle,
        material_handle,
        image_handle: image,
        model: input.model,
        mesh_index: input.mesh_index,
        lower_jaw,
        morphs,
        bone: input
            .part
            .bone_attachment
            .as_ref()
            .map(|attachment| attachment.bone.clone()),
    })
}

/// Returns whether an actor part model follows the lower-jaw opening.
fn is_lower_jaw_part(model: &str) -> bool {
    let lower = model.to_ascii_lowercase();

    lower.contains("mouthhuman")
        || lower.contains("teethlowerhuman")
        || lower.contains("tonguehuman")
}

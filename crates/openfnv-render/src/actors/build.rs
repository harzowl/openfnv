//! Runtime actor snapshots and Bevy entity construction.

use std::sync::Arc;

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{FormId, TransformMatrix};
use openfnv_formats_nif::Mesh as NifMesh;
use openfnv_game::Session;
use openfnv_models::{ActorPartKind, Model, ModelCache, RaceActorPart, RaceActorPartsExt};
use openfnv_world::World;

use crate::scene::world::SceneMesh;

use super::{
    ActorAssetStores, ActorIdlePhase, ActorInstance, ActorPart, ActorPartEntity, ActorPartSource,
    ActorSceneState,
};
use crate::scene::assets::{load_texture_handle, mesh_from_vertices, resolve_actor_texture_path};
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
}

impl ActorSceneState {
    /// Rebuilds this state's actors from every enabled placement in one cell.
    pub(super) fn load_cell_actors(
        &mut self,
        commands: &mut Commands,
        assets: &GameAssets,
        session: &Session,
        cell: FormId,
        stores: &mut ActorAssetStores<'_>,
    ) {
        let source = assets.source.clone();
        let cache = assets.model_cache_handle();
        let snapshots = snapshot_cell_actors(session, cell);

        self.actors = snapshots
            .into_iter()
            .filter_map(|snapshot| spawn_actor(commands, &source, &cache, snapshot, stores))
            .collect();
    }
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
    let race = actor.relations.race?;
    let female = actor.is_female();
    let owner = world
        .form_data(reference.form())
        .map(openfnv_world::Form::id)?;
    let mut parts = RaceActorPart::for_race(world, race, female);
    let head = parts.head_model().map(str::to_string);

    if let (Some(head), Some(hair)) = (head, actor.attachments.hair)
        && let Some(part) = RaceActorPart::builder()
            .world(world)
            .hair_style(hair)
            .head_model(&head)
            .build()
    {
        parts.push(part);
    }

    let eye_texture = actor
        .attachments
        .eyes
        .and_then(|form| world.eyes_by_form(form))
        .and_then(|eyes| eyes.texture.clone());

    Some(ActorSnapshot {
        reference: owner,
        transform: reference.data().world_transform(),
        skeleton: actor.identity.model.clone(),
        parts,
        eye_texture,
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
        append_part_meshes(commands, source, &snapshot, part, cache, stores, &mut parts);
    }

    Some(ActorInstance {
        reference: snapshot.reference,
        transform: snapshot.transform,
        phase: ActorIdlePhase::new(
            f32::from(snapshot.reference.plugin_id().raw()) * 0.37
                + (snapshot.reference.object_id().raw() % 628) as f32 / 100.0,
        ),
        hierarchy,
        parts,
    })
}

/// Builds and appends every mesh of one actor part to the instance.
fn append_part_meshes(
    commands: &mut Commands,
    source: &AssetSource,
    snapshot: &ActorSnapshot,
    part: &RaceActorPart,
    cache: &ModelCache,
    stores: &mut ActorAssetStores<'_>,
    parts: &mut Vec<ActorPart>,
) {
    let Some(model) = cache.model(source, &part.model.path) else {
        tracing::warn!(model = part.model.path, "actor part model missing");

        return;
    };
    let Some(scene) = model.scene() else {
        return;
    };

    for (mesh_index, source_mesh) in scene.meshes.iter().enumerate() {
        let input = PartBuild {
            part,
            source: PartMeshSource {
                model: Arc::clone(&model),
                mesh_index,
                mesh: source_mesh,
            },
        };

        if let Some(built) = build_part(commands, source, snapshot, input, stores) {
            parts.push(built);
        }
    }
}

/// Parsed model, mesh index and source mesh for one actor part build.
struct PartMeshSource<'a> {
    /// Parsed part model owning the source mesh.
    model: Arc<Model>,

    /// Index of the source mesh in the model scene.
    mesh_index: usize,

    /// Source NIF mesh.
    mesh: &'a NifMesh,
}

/// Inputs for building one source mesh of an actor part.
struct PartBuild<'a> {
    /// Actor part role and model path.
    part: &'a RaceActorPart,

    /// Parsed model and source mesh reference.
    source: PartMeshSource<'a>,
}

/// Builds one actor mesh part, its material, texture and entity.
fn build_part(
    commands: &mut Commands,
    source: &AssetSource,
    snapshot: &ActorSnapshot,
    input: PartBuild<'_>,
    stores: &mut ActorAssetStores<'_>,
) -> Option<ActorPart> {
    let source_mesh = input.source.mesh;
    let path = resolve_actor_texture_path(
        source_mesh,
        snapshot.eye_texture.as_deref(),
        input.part.kind == ActorPartKind::Face,
    );
    let image = path.and_then(|path| load_texture_handle(source, path, &mut stores.images));
    let render_material = RenderMaterial::from_nif(&source_mesh.material);
    let scene_mesh = SceneMesh::from_material(render_material, image.is_some());
    let material = scene_mesh.world_material(std::slice::from_ref(&image));
    let material_handle = stores.materials.add(material);
    let world = snapshot.transform.multiply(&source_mesh.world);
    let vertices = Vertex::from_mesh_with_world(source_mesh, &world);
    let bevy_mesh = mesh_from_vertices(&vertices, &source_mesh.geometry.indices, |color| color)?;
    let mesh_handle = stores.meshes.add(bevy_mesh);
    let entity = commands
        .spawn((
            Mesh3d(mesh_handle.clone()),
            MeshMaterial3d(material_handle.clone()),
            Transform::IDENTITY,
            Visibility::Visible,
        ))
        .id();
    let lower_jaw =
        input.part.kind == ActorPartKind::Face && is_lower_jaw_part(&input.part.model.path);

    Some(ActorPart {
        kind: input.part.kind,
        entity: ActorPartEntity::new(entity),
        mesh_handle,
        material_handle,
        image_handle: image,
        source: ActorPartSource::new(input.source.model, input.source.mesh_index, lower_jaw),
    })
}

/// Returns whether an actor part model follows the lower-jaw opening.
fn is_lower_jaw_part(model: &str) -> bool {
    let lower = model.to_ascii_lowercase();

    lower.contains("mouthhuman")
        || lower.contains("teethlowerhuman")
        || lower.contains("tonguehuman")
}

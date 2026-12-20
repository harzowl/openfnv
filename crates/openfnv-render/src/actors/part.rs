//! Per-mesh actor part construction and material assembly.

use std::sync::Arc;

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{Direction, Position};
use openfnv_formats_nif::Mesh as NifMesh;
use openfnv_models::{ActorPartKind, Model, RaceActorPart, actor_mesh_visible};

use super::build::ActorSnapshot;
use super::facegen::{
    FaceGenCache, shape_morphed_mesh, skin_modulation_for_model, skin_modulation_for_path,
};
use super::morphs::FaceMorphs;
use super::{ActorAssetStores, ActorPart};
use crate::material::world::WorldMaterial;
use crate::scene::assets::{
    ActorTextureCache, is_eye_mesh, load_actor_texture_handle, material_from_scene,
    mesh_from_vertices, resolve_actor_texture_path, source_scene_mesh, tint_material,
};
use crate::{RenderMaterial, Vertex};

/// Inputs for building one source mesh of an actor part.
pub(super) struct PartBuild<'a> {
    /// Actor part role and model path.
    pub(super) part: &'a RaceActorPart,

    /// Parsed part model owning the source mesh.
    pub(super) model: Arc<Model>,

    /// Index of the source mesh in the model scene.
    pub(super) mesh_index: usize,

    /// Source NIF mesh.
    pub(super) mesh: &'a NifMesh,
}

/// Builds one actor mesh part, its material, texture and entity.
pub(super) fn build_part(
    commands: &mut Commands,
    source: &AssetSource,
    snapshot: &ActorSnapshot,
    input: PartBuild<'_>,
    facegen_cache: &mut FaceGenCache,
    texture_cache: &mut ActorTextureCache,
    stores: &mut ActorAssetStores<'_>,
) -> Option<ActorPart> {
    if !actor_mesh_visible(
        input.part.kind,
        input.mesh.name.as_deref(),
        snapshot.wearing_headgear,
    ) {
        return None;
    }

    let image = build_part_texture(
        source,
        snapshot,
        &input,
        facegen_cache,
        texture_cache,
        &mut stores.images,
    );
    let material_handle = build_part_material(snapshot, &input, &image, &mut stores.materials);
    let (entity, mesh_handle) =
        spawn_part_entity(commands, snapshot, &input, &material_handle, stores)?;
    let (shape_positions, shape_normals) = part_shape(source, snapshot, &input, facegen_cache);
    let morphs = part_morphs(source, &input);

    Some(ActorPart {
        kind: input.part.kind,
        entity,
        mesh_handle,
        material_handle,
        image_handle: image,
        model: input.model,
        mesh_index: input.mesh_index,
        shape_positions,
        shape_normals,
        lower_jaw: input.part.kind == ActorPartKind::Face && is_lower_jaw_part(&input.part.model),
        morphs,
        bone: input
            .part
            .bone_attachment
            .as_ref()
            .map(|attachment| attachment.bone.clone()),
    })
}

/// Selects and loads one actor part texture with its FaceGen modulation.
fn build_part_texture(
    source: &AssetSource,
    snapshot: &ActorSnapshot,
    input: &PartBuild<'_>,
    facegen_cache: &mut FaceGenCache,
    texture_cache: &mut ActorTextureCache,
    images: &mut Assets<Image>,
) -> Option<Handle<Image>> {
    let path = resolve_actor_texture_path(
        input.mesh,
        input.part.kind,
        input.part.texture.as_deref(),
        snapshot.eye_texture.as_deref(),
    )?;
    let modulation = match input.part.kind {
        ActorPartKind::Head => skin_modulation_for_model(
            source,
            &input.part.model,
            &snapshot.facegen.symmetric_texture,
            facegen_cache,
        ),
        ActorPartKind::Body => snapshot.body_facegen_model.as_deref().and_then(|model| {
            skin_modulation_for_path(
                source,
                model,
                &snapshot.facegen.symmetric_texture,
                facegen_cache,
            )
        }),
        ActorPartKind::Face
        | ActorPartKind::Hair
        | ActorPartKind::Equipment
        | ActorPartKind::Weapon => None,
    };

    load_actor_texture_handle(source, path, modulation.as_ref(), texture_cache, images)
}

/// Creates one actor part material from its NIF state and loaded texture.
fn build_part_material(
    snapshot: &ActorSnapshot,
    input: &PartBuild<'_>,
    image: &Option<Handle<Image>>,
    materials: &mut Assets<WorldMaterial>,
) -> Handle<WorldMaterial> {
    let render_material = RenderMaterial::from_nif(&input.mesh.material);
    let scene_mesh = source_scene_mesh(render_material, image.is_some());
    let mut material = material_from_scene(&scene_mesh, std::slice::from_ref(image));

    if input.part.kind == ActorPartKind::Hair {
        tint_material(&mut material, snapshot.hair_color);
    }

    materials.add(material)
}

/// Spawns one actor mesh entity and returns its entity and mesh handle.
fn spawn_part_entity(
    commands: &mut Commands,
    snapshot: &ActorSnapshot,
    input: &PartBuild<'_>,
    material_handle: &Handle<WorldMaterial>,
    stores: &mut ActorAssetStores<'_>,
) -> Option<(Entity, Handle<Mesh>)> {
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

    Some((entity, mesh_handle))
}

/// Applies FaceGen shape modes to one head or face part mesh.
fn part_shape(
    source: &AssetSource,
    snapshot: &ActorSnapshot,
    input: &PartBuild<'_>,
    facegen_cache: &mut FaceGenCache,
) -> (Option<Vec<Position>>, Option<Vec<Direction>>) {
    if !matches!(input.part.kind, ActorPartKind::Head | ActorPartKind::Face)
        || is_eye_mesh(input.mesh)
    {
        return (None, None);
    }

    shape_morphed_mesh(
        source,
        &input.part.model,
        input.mesh,
        &snapshot.facegen.symmetric_shape,
        &snapshot.facegen.asymmetric_shape,
        facegen_cache,
    )
    .map_or((None, None), |shape| {
        (Some(shape.positions), Some(shape.normals))
    })
}

/// Loads the companion speech morph sidecar for one head or face mesh.
fn part_morphs(source: &AssetSource, input: &PartBuild<'_>) -> Option<Arc<FaceMorphs>> {
    match input.part.kind {
        ActorPartKind::Head | ActorPartKind::Face => FaceMorphs::load(
            source,
            &input.part.model,
            input.mesh.geometry.positions.len(),
        ),
        ActorPartKind::Body
        | ActorPartKind::Hair
        | ActorPartKind::Equipment
        | ActorPartKind::Weapon => None,
    }
}

/// Returns whether an actor part model follows the lower-jaw opening.
fn is_lower_jaw_part(model: &str) -> bool {
    let lower = model.to_ascii_lowercase();

    lower.contains("mouthhuman")
        || lower.contains("teethlowerhuman")
        || lower.contains("tonguehuman")
}

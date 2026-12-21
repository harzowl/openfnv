//! Preview actor mesh preparation and spawning.

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use openfnv_game::Appearance;
use openfnv_models::ActorPartKind;

use super::{AppearancePreviewState, PREVIEW_LAYER, PreviewActor, PreviewStores};
use crate::material::world::WorldMaterial;
use crate::scene::assets::{load_texture_handle, resolve_actor_texture_path};
use crate::scene::world::SceneMesh;
use crate::{GameAssets, RenderMaterial, Vertex};

/// Builds and spawns one bind-pose preview actor on the preview layer.
pub(super) fn spawn_actor(
    commands: &mut Commands,
    assets: &GameAssets,
    actor: &PreviewActor,
    appearance: Appearance,
    state: &mut AppearancePreviewState,
    stores: &mut PreviewStores<'_>,
) {
    let (source, cache) = (assets.source.clone(), assets.model_cache_handle());
    let layer = RenderLayers::layer(PREVIEW_LAYER);

    for part in &actor.parts {
        let path = part.model.path.as_str();
        let Some(model) = cache.model(&source, path) else {
            tracing::warn!(model = path, "preview actor model missing");

            continue;
        };
        let Some(scene) = model.scene() else {
            continue;
        };
        let attachment = preview_attachment(part, &source, &cache);

        for source_mesh in &scene.meshes {
            let texture = load_preview_texture(&source, source_mesh, actor, part, state, stores);
            let has_texture = texture.is_some();
            let texture_slots = [texture];
            let world = attachment
                .as_ref()
                .map_or(source_mesh.world, |bone| bone.multiply(&source_mesh.world));
            let scene_mesh = preview_scene_mesh(source_mesh, &world, has_texture);
            let Some(mesh) = scene_mesh.bevy_mesh() else {
                continue;
            };
            let mesh_handle = stores.meshes.add(mesh);
            let mut material = scene_mesh.world_material(&texture_slots);

            apply_preview_tint(&mut material, part.kind, appearance);

            let material_handle = stores.materials.add(material);

            spawn_preview_entity(commands, state, &layer, mesh_handle, material_handle);
        }
    }
}

/// Loads one preview mesh texture and records the owned image handle.
fn load_preview_texture(
    source: &openfnv_assets::AssetSource,
    source_mesh: &openfnv_formats_nif::Mesh,
    actor: &PreviewActor,
    part: &openfnv_models::RaceActorPart,
    state: &mut AppearancePreviewState,
    stores: &mut PreviewStores<'_>,
) -> Option<Handle<Image>> {
    let path = resolve_actor_texture_path(
        source_mesh,
        actor.eye_texture.as_deref(),
        part.kind == ActorPartKind::Face,
    );
    let texture = path.and_then(|path| load_texture_handle(source, path, &mut stores.images));

    if let Some(handle) = &texture {
        state.images.push(handle.clone());
    }

    texture
}

/// Resolves the model-space bone matrix for a bone-attached preview part.
fn preview_attachment(
    part: &openfnv_models::RaceActorPart,
    source: &openfnv_assets::AssetSource,
    cache: &openfnv_models::ModelCache,
) -> Option<openfnv_core::TransformMatrix> {
    let attachment = part.model.bone_attachment.as_ref()?;
    let parent = cache.model(source, &attachment.model)?;

    parent.node_matrix(&attachment.bone).copied()
}

/// Spawns one prepared preview mesh and records its owned assets.
fn spawn_preview_entity(
    commands: &mut Commands,
    state: &mut AppearancePreviewState,
    layer: &RenderLayers,
    mesh: Handle<Mesh>,
    material: Handle<WorldMaterial>,
) {
    let entity = commands
        .spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::IDENTITY,
            Visibility::Visible,
            layer.clone(),
        ))
        .id();

    state.entities.push(entity);
    state.meshes.push(mesh);
    state.materials.push(material);
}

/// Applies provisional preview tinting for skin tone and hair colour.
///
/// TODO(#29): replace these tint multipliers with FaceGen `.egm`/`.egt`
/// mode evaluation and generated skin/hair textures.
fn apply_preview_tint(material: &mut WorldMaterial, kind: ActorPartKind, appearance: Appearance) {
    let tint = match kind {
        ActorPartKind::Hair => {
            let color = appearance.hair_color;

            [color.red, color.green, color.blue].map(|value| f32::from(value) / 255.0)
        }
        ActorPartKind::Head | ActorPartKind::Body => {
            let shade = 1.0 - 0.07 * f32::from(appearance.skin_tone.min(5));

            [shade, shade, shade]
        }
        ActorPartKind::Face => return,
    };
    let base = material.base_mut();
    let color = base.base_color.to_srgba();

    base.base_color = Color::srgba(
        color.red * tint[0],
        color.green * tint[1],
        color.blue * tint[2],
        color.alpha,
    );
}

/// Converts one NIF mesh into the renderer's scene-mesh form.
fn preview_scene_mesh(
    mesh: &openfnv_formats_nif::Mesh,
    world: &openfnv_core::TransformMatrix,
    textured: bool,
) -> SceneMesh {
    SceneMesh::builder()
        .vertices(Vertex::from_mesh_with_world(mesh, world))
        .indices(mesh.geometry.indices.clone())
        .material(RenderMaterial::from_nif(&mesh.material))
        .texture(textured.then_some(0))
        .build()
}

//! Preview actor mesh preparation and spawning.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::camera::visibility::RenderLayers;
use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{Seconds, TransformMatrix};
use openfnv_formats_kf::parse;
use openfnv_formats_nif::Mesh as NifMesh;
use openfnv_game::Appearance;
use openfnv_models::{
    ActorPartKind, Model, ModelCache, RaceActorPart, actor_mesh_visible, multiply,
};

use super::{AppearancePreviewState, PREVIEW_LAYER, PreviewActor, PreviewStores};
use crate::actors::rig;
use crate::material::world::WorldMaterial;
use crate::scene::assets::{
    load_texture_handle, material_from_scene, mesh_from_scene, resolve_actor_texture_path,
    tint_material,
};
use crate::scene::world::SceneMesh;
use crate::{GameAssets, RenderMaterial, Vertex};

/// Skeleton model shared by playable humanoids.
const PREVIEW_SKELETON: &str = r"Characters\_Male\skeleton.nif";

/// Default standing idle clip sampled for the preview pose.
const PREVIEW_IDLE: &str = r"Characters\_Male\locomotion\mtidle.kf";

/// Shared inputs for building one preview actor.
struct PreviewBuild<'a> {
    /// Archive source used for models and textures.
    source: &'a AssetSource,

    /// Parsed model cache shared with scene loading.
    cache: &'a ModelCache,

    /// Preview actor parts and eye texture.
    actor: &'a PreviewActor,

    /// Draft appearance used to tint materials.
    appearance: Appearance,

    /// Sampled skeleton pose for the preview idle.
    posed: Option<&'a HashMap<String, TransformMatrix>>,

    /// Inverse-bind matrix of the head skin bone for attached face parts.
    head_inverse_bind: Option<TransformMatrix>,
}

/// Owned preview entity and asset targets receiving new meshes.
struct PreviewOutput<'a, 'w> {
    /// Owned preview asset handles and entities.
    state: &'a mut AppearancePreviewState,

    /// Mesh, material and texture stores.
    stores: &'a mut PreviewStores<'w>,

    /// Render layer assigned to preview entities.
    layer: RenderLayers,
}

/// Source model mesh and optional bind-pose attachment for one spawn.
struct PreviewMeshSource<'a> {
    /// Parsed part model containing bind nodes.
    model: &'a Model,

    /// Source NIF mesh inside the part model.
    mesh: &'a NifMesh,

    /// Bind-pose bone attachment for face and hair parts.
    attachment: Option<TransformMatrix>,
}

/// Builds and spawns one posed preview actor on the preview layer.
pub(super) fn spawn_actor<'w>(
    commands: &mut Commands,
    assets: &GameAssets,
    actor: &PreviewActor,
    appearance: Appearance,
    state: &mut AppearancePreviewState,
    stores: &mut PreviewStores<'w>,
) {
    let source = Arc::clone(&assets.source);
    let cache = assets.model_cache_handle();
    let posed = preview_pose(&source, &cache);
    let head_inverse_bind = actor
        .parts
        .iter()
        .find(|part| part.kind == ActorPartKind::Head)
        .and_then(|part| cache.model(&source, &part.model))
        .and_then(|model| model.inverse_bind("Bip01 Head"));
    let build = PreviewBuild {
        source: &source,
        cache: &cache,
        actor,
        appearance,
        posed: posed.as_ref(),
        head_inverse_bind,
    };
    let mut output = PreviewOutput {
        state,
        stores,
        layer: RenderLayers::layer(PREVIEW_LAYER),
    };

    for part in &actor.parts {
        spawn_preview_part(commands, &build, part, &mut output);
    }
}

/// Spawns every mesh of one preview part.
fn spawn_preview_part(
    commands: &mut Commands,
    build: &PreviewBuild<'_>,
    part: &RaceActorPart,
    output: &mut PreviewOutput<'_, '_>,
) {
    let Some(model) = build.cache.model(build.source, &part.model) else {
        tracing::warn!(model = part.model, "preview actor model missing");

        return;
    };
    let Some(scene) = model.scene() else {
        return;
    };
    let attachment = preview_part_attachment(part, build);

    for mesh in &scene.meshes {
        if !actor_mesh_visible(part.kind, mesh.name.as_deref(), false) {
            continue;
        }

        let sources = PreviewMeshSource {
            model: &model,
            mesh,
            attachment,
        };

        spawn_preview_mesh(commands, build, part, &sources, output);
    }
}

/// Resolves the preview attachment matrix for one actor part.
fn preview_part_attachment(
    part: &RaceActorPart,
    build: &PreviewBuild<'_>,
) -> Option<TransformMatrix> {
    let mut attachment = preview_attachment(part, build.source, build.cache);

    if matches!(part.kind, ActorPartKind::Face | ActorPartKind::Hair)
        && let (Some(transform), Some(inverse)) = (&mut attachment, build.head_inverse_bind)
    {
        *transform = transform.multiply(&inverse);
    }

    attachment
}

/// Builds one preview mesh, its material and its render entity.
fn spawn_preview_mesh(
    commands: &mut Commands,
    build: &PreviewBuild<'_>,
    part: &RaceActorPart,
    sources: &PreviewMeshSource<'_>,
    output: &mut PreviewOutput<'_, '_>,
) {
    let source_mesh = sources.mesh;
    let texture_path = resolve_actor_texture_path(
        source_mesh,
        part.kind,
        part.texture.as_deref(),
        build.actor.eye_texture.as_deref(),
    );
    let texture = texture_path
        .and_then(|path| load_texture_handle(build.source, path, &mut output.stores.images));

    if let Some(handle) = &texture {
        output.state.images.push(handle.clone());
    }

    let textured = texture.is_some();
    let texture_slots = [texture];
    let vertices = preview_vertices(build, part, sources);
    let scene_mesh = preview_scene_mesh(source_mesh, vertices, textured);
    let Some(mesh) = mesh_from_scene(&scene_mesh) else {
        return;
    };
    let mesh_handle = output.stores.meshes.add(mesh);
    let mut material = material_from_scene(&scene_mesh, &texture_slots);

    apply_preview_tint(&mut material, part.kind, build.appearance);

    let material_handle = output.stores.materials.add(material);

    spawn_preview_entity(commands, output, mesh_handle, material_handle);
}

/// Selects attached or skinned vertices for one preview mesh.
fn preview_vertices(
    build: &PreviewBuild<'_>,
    part: &RaceActorPart,
    sources: &PreviewMeshSource<'_>,
) -> Vec<Vertex> {
    let source_mesh = sources.mesh;

    if part.kind == ActorPartKind::Face || part.kind == ActorPartKind::Hair {
        let posed_head = build
            .posed
            .and_then(|nodes| nodes.get("Bip01 Head"))
            .map(|world| match build.head_inverse_bind {
                Some(inverse) => multiply(world, &inverse),
                None => *world,
            });
        let transform = posed_head
            .or(sources.attachment)
            .unwrap_or(TransformMatrix::IDENTITY);

        return Vertex::from_mesh_with_world(source_mesh, &transform);
    }

    preview_skinned_vertices(sources.model, source_mesh, build.posed)
}

/// Samples the shared skeleton and default idle clip for the preview pose.
fn preview_pose(
    source: &AssetSource,
    cache: &ModelCache,
) -> Option<HashMap<String, TransformMatrix>> {
    let skeleton = cache.model(source, PREVIEW_SKELETON)?;
    let bytes = source.read_model(PREVIEW_IDLE)?;
    let sequence = parse(bytes).ok()?;
    let sampled = sequence.sample_loop(Seconds::ZERO);

    Some(rig::hierarchy_pose(skeleton.hierarchy(), &sampled))
}

/// Builds skinned model-space vertices for one head or body preview mesh.
fn preview_skinned_vertices(
    model: &Model,
    source: &NifMesh,
    posed: Option<&HashMap<String, TransformMatrix>>,
) -> Vec<Vertex> {
    let nodes = rig::posed_bind_nodes(model, posed);
    let skinned = rig::skinned_vertices(source, &source.geometry.positions, &nodes);
    let mut vertices = Vertex::from_mesh_with_world(source, &TransformMatrix::IDENTITY);

    for (index, vertex) in vertices.iter_mut().enumerate() {
        if let Some(position) = skinned.positions.get(index) {
            vertex.position = *position;
        }

        if let Some(normal) = skinned.normals.get(index) {
            vertex.normal = *normal;
        }
    }

    vertices
}

/// Resolves the model-space bone matrix for a bone-attached preview part.
fn preview_attachment(
    part: &RaceActorPart,
    source: &AssetSource,
    cache: &ModelCache,
) -> Option<TransformMatrix> {
    let attachment = part.bone_attachment.as_ref()?;
    let parent = cache.model(source, &attachment.model)?;

    parent.node_matrix(&attachment.bone).copied()
}

/// Spawns one prepared preview mesh and records its owned assets.
fn spawn_preview_entity(
    commands: &mut Commands,
    output: &mut PreviewOutput<'_, '_>,
    mesh: Handle<Mesh>,
    material: Handle<WorldMaterial>,
) {
    let entity = commands
        .spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::IDENTITY,
            Visibility::Visible,
            output.layer.clone(),
        ))
        .id();

    output.state.entities.push(entity);
    output.state.meshes.push(mesh);
    output.state.materials.push(material);
}

/// Applies provisional preview tinting for skin tone and hair colour.
///
/// TODO(#29): replace these tint multipliers with FaceGen `.egm`/`.egt`
/// mode evaluation and generated skin/hair textures.
fn apply_preview_tint(material: &mut WorldMaterial, kind: ActorPartKind, appearance: Appearance) {
    let color = match kind {
        ActorPartKind::Hair => appearance.hair_color,
        ActorPartKind::Head | ActorPartKind::Body => {
            let shade = ((1.0 - 0.07 * f32::from(appearance.skin_tone.min(5))) * 255.0) as u8;

            openfnv_core::ByteRgba::new(shade, shade, shade, 255)
        }
        ActorPartKind::Face | ActorPartKind::Equipment | ActorPartKind::Weapon => return,
    };

    tint_material(material, color);
}

/// Converts one NIF mesh and prepared vertices into the renderer scene-mesh form.
fn preview_scene_mesh(mesh: &NifMesh, vertices: Vec<Vertex>, textured: bool) -> SceneMesh {
    SceneMesh {
        vertices,
        indices: mesh.geometry.indices.clone(),
        material: RenderMaterial::from_nif(&mesh.material),
        texture: textured.then_some(0),
        terrain: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openfnv_models::race_actor_parts;
    use openfnv_test_support::{bounds_inside, point_bounds};

    #[test]
    fn preview_face_parts_align_with_the_skinned_head() {
        let Some((world, assets, _cell)) = crate::tests::retail::goodsprings_world() else {
            return;
        };
        let cache = ModelCache::default();
        let reference = world
            .reference_by_editor_id("DocMitchellREF")
            .expect("Doc reference");
        let base = world.reference_base(reference).expect("Doc base");
        let actor_base = world.actor_base_by_form(base).expect("Doc actor base");
        let race = actor_base.race.expect("Doc race");
        let parts = race_actor_parts(&world, race, actor_base.is_female());
        let head_inverse_bind = parts
            .iter()
            .find(|part| part.kind == ActorPartKind::Head)
            .and_then(|part| cache.model(&assets, &part.model))
            .and_then(|model| model.inverse_bind("Bip01 Head"));
        let posed = preview_pose(&assets, &cache);
        let preview_actor = PreviewActor {
            parts,
            eye_texture: None,
        };
        let build = PreviewBuild {
            source: &assets,
            cache: &cache,
            actor: &preview_actor,
            appearance: Appearance::default(),
            posed: posed.as_ref(),
            head_inverse_bind,
        };

        assert_preview_faces_inside_head(&build, &cache, &assets);
    }

    /// Checks every preview face mesh against the skinned head bounds.
    fn assert_preview_faces_inside_head(
        build: &PreviewBuild<'_>,
        cache: &ModelCache,
        assets: &AssetSource,
    ) {
        let head_part = build
            .actor
            .parts
            .iter()
            .find(|part| part.kind == ActorPartKind::Head)
            .expect("head part");
        let head_model = cache.model(assets, &head_part.model).expect("head model");
        let head_mesh = &head_model.scene().expect("head scene").meshes[0];
        let head_bounds = preview_mesh_bounds(build, head_part, &head_model, head_mesh, None);
        let mut checked = 0usize;

        for part in &build.actor.parts {
            if part.kind != ActorPartKind::Face {
                continue;
            }

            let model = cache.model(assets, &part.model).expect("face model");
            let scene = model.scene().expect("face scene");
            let attachment = preview_part_attachment(part, build);

            for mesh in &scene.meshes {
                let inside = preview_mesh_bounds(build, part, &model, mesh, attachment);

                assert!(
                    bounds_inside(inside, head_bounds, 1.5),
                    "preview face {} outside head bounds: {inside:?} head {head_bounds:?}",
                    part.model
                );
                checked += 1;
            }
        }

        assert!(checked >= 5, "checked {checked} preview face meshes");
    }

    /// Builds one preview mesh and returns its model-space point bounds.
    fn preview_mesh_bounds(
        build: &PreviewBuild<'_>,
        part: &RaceActorPart,
        model: &Model,
        mesh: &NifMesh,
        attachment: Option<TransformMatrix>,
    ) -> (openfnv_core::Position, openfnv_core::Position) {
        let vertices = preview_vertices(
            build,
            part,
            &PreviewMeshSource {
                model,
                mesh,
                attachment,
            },
        );

        point_bounds(vertices.into_iter().map(|vertex| vertex.position))
    }
}

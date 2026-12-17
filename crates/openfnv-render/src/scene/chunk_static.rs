//! Static model extraction and terrain helpers for scene chunks.

use std::collections::{BTreeMap, HashMap};

use openfnv_assets::AssetSource;
use openfnv_core::{FormId, Position, TransformMatrix};
use openfnv_data::RecordKind;
use openfnv_formats_dds::Dds;
use openfnv_formats_nif::Material;
use openfnv_models::ModelCache;
use openfnv_world::{CellHandle, ReferenceHandle, World};

use crate::{
    RenderMaterial, Vertex, multiply, place_scene_with_transform, placement_transform,
    reference_transform,
};

use super::fade::ModelFade;
use super::world::SceneMesh;

/// The default pipeline state for terrain and untextured meshes.
pub(in crate::scene) fn default_material() -> RenderMaterial {
    RenderMaterial::from_nif(&Material::default())
}

/// Resolves a landscape texture through its texture set.
pub(in crate::scene) fn terrain_texture(
    world: &World,
    assets: &AssetSource,
    texture: FormId,
    missing: &mut BTreeMap<String, usize>,
) -> Option<Dds> {
    let form = world.form(texture)?;
    let land = world.land_texture(form)?;
    let set_form = world.form(land.texture_set?)?;
    let set = world.texture_set(set_form)?;
    let path = set.diffuse.as_deref()?;
    let bytes = assets.read_texture(path);
    let dds = bytes.and_then(|bytes| Dds::from_bytes(bytes.to_vec()).ok());

    if dds.is_none() {
        *missing.entry(path.to_string()).or_default() += 1;
    }

    dds
}

/// Statics collected before their textures are merged into the scene.
#[derive(Default)]
pub(in crate::scene) struct Statics {
    /// Scene meshes in terrain-first order; see `SceneMesh`.
    pub(in crate::scene) meshes: Vec<SceneMesh>,

    /// Model fade data parallel to `meshes`; `None` for terrain.
    pub(in crate::scene) fades: Vec<Option<ModelFade>>,

    /// Texture sources, in first-use order.
    pub(in crate::scene) textures: Vec<Dds>,

    /// Texture path to loaded index, including cached misses.
    texture_indices: HashMap<String, Option<usize>>,

    /// Number of scene meshes that resolved a real texture.
    pub(in crate::scene) textured: usize,

    /// Models skipped because they failed to load.
    pub(in crate::scene) skipped: usize,

    /// Missing texture paths and how many draws requested them.
    pub(in crate::scene) missing_textures: BTreeMap<String, usize>,
}

impl Statics {
    /// Returns the texture index for a NIF path, adding it the first time.
    fn texture(&mut self, assets: &AssetSource, path: Option<&str>) -> Option<usize> {
        let path = path?;

        if path.is_empty() {
            return None;
        }

        if let Some(index) = self.texture_indices.get(path) {
            if index.is_none() {
                *self.missing_textures.entry(path.to_string()).or_default() += 1;
            }

            return *index;
        }

        let index = assets
            .read_archive_path(path)
            .and_then(|bytes| Dds::from_bytes(bytes.to_vec()).ok())
            .map(|dds| {
                self.textures.push(dds);

                self.textures.len() - 1
            });

        if index.is_none() {
            *self.missing_textures.entry(path.to_string()).or_default() += 1;
        }

        self.texture_indices.insert(path.to_string(), index);

        index
    }
}

/// Builds the enabled placed static references of one cell window.
pub(in crate::scene) fn build_statics(
    world: &World,
    assets: &AssetSource,
    cells: &[CellHandle],
    outside_cells: &[ReferenceHandle],
    models: &ModelCache,
) -> Statics {
    let mut result = Statics::default();
    let context = StaticContext {
        world,
        assets,
        models,
    };

    for handle in cells {
        let Some(cell) = world.cell(*handle) else {
            continue;
        };

        for handle in cell.references() {
            if !world.reference_enabled(*handle) {
                continue;
            }

            let Some(reference) = world.reference(*handle) else {
                continue;
            };

            add_reference(&context, reference, &mut result);
        }
    }

    for handle in outside_cells {
        let Some(reference) = world.reference(*handle) else {
            continue;
        };

        add_reference(&context, reference, &mut result);
    }

    result
}

/// Shared inputs for static placement and extraction.
pub(in crate::scene) struct StaticContext<'a> {
    /// World snapshot read during scene extraction.
    pub(in crate::scene) world: &'a World,

    /// Game archives.
    pub(in crate::scene) assets: &'a AssetSource,

    /// Shared parsed model cache used by scene and collision extraction.
    pub(in crate::scene) models: &'a ModelCache,
}

/// Places one reference's models into the static list.
pub(in crate::scene) fn add_reference(
    context: &StaticContext<'_>,
    reference: &openfnv_world::Reference,
    result: &mut Statics,
) {
    let Some(base) = context.world.form_data(reference.base()) else {
        return;
    };

    match base.kind() {
        RecordKind::Static | RecordKind::Door => {
            let Some(model) = context
                .world
                .static_data(reference.base())
                .and_then(|stat| stat.model.as_deref())
            else {
                return;
            };

            add_model(
                context,
                model,
                &reference_transform(reference.data()),
                result,
            );
        }
        RecordKind::StaticCollection => {
            add_collection(context, reference, result);
        }
        _ => {}
    }
}

/// Adds every part placement of a static collection.
fn add_collection(
    context: &StaticContext<'_>,
    reference: &openfnv_world::Reference,
    result: &mut Statics,
) {
    let Some(collection) = context.world.static_collection_data(reference.base()) else {
        return;
    };
    let base = reference_transform(reference.data());

    for part in &collection.parts {
        let Some(form) = context.world.form(part.base) else {
            continue;
        };
        let Some(model) = context
            .world
            .static_data(form)
            .and_then(|stat| stat.model.as_deref())
        else {
            continue;
        };

        for placement in &part.placements {
            let transform = multiply(&base, &placement_transform(placement));

            add_model(context, model, &transform, result);
        }
    }
}

/// Adds each mesh of one model and counts the model when it fails to load.
fn add_model(
    context: &StaticContext<'_>,
    model: &str,
    transform: &TransformMatrix,
    result: &mut Statics,
) {
    let Some(parsed) = context.models.model(context.assets, model) else {
        result.skipped += 1;

        return;
    };
    let Some(scene) = parsed.scene() else {
        result.skipped += 1;

        return;
    };

    let fade = ModelFade {
        center: transform.transform_point(Position::ZERO),
        radius: model_bound_radius(scene),
    };

    for placed in place_scene_with_transform(scene, transform) {
        let material = RenderMaterial::from_nif(&placed.material);
        let path = placed
            .material
            .textures
            .as_ref()
            .and_then(|set| set.paths.iter().find(|path| !path.is_empty()))
            .map(String::as_str);
        let texture = result.texture(context.assets, path);

        if texture.is_some() {
            result.textured += 1;
        }

        result.meshes.push(SceneMesh {
            vertices: Vertex::from_mesh(&placed),
            indices: placed.geometry.indices,
            material,
            texture,
        });
        result.fades.push(Some(fade));
    }
}

/// Computes a model's local root bound radius in model units.
///
/// The retail fade range uses the model root's world-bound radius before
/// reference placement, and falls back to the farthest model vertex when the
/// bound radius is negligible.
fn model_bound_radius(scene: &openfnv_formats_nif::Scene) -> f32 {
    let mut radius = 0.0f32;

    for mesh in &scene.meshes {
        let scale = row_length(mesh.world.first_row)
            .max(row_length(mesh.world.second_row))
            .max(row_length(mesh.world.third_row));
        let center = mesh.world.transform_point(mesh.geometry.bound_center);
        let center_distance =
            (center.x * center.x + center.y * center.y + center.z * center.z).sqrt();

        radius = radius.max(center_distance + mesh.geometry.bound_radius * scale);
    }

    if radius < 0.001 {
        for mesh in &scene.meshes {
            for position in &mesh.geometry.positions {
                let point = mesh.world.transform_point(*position);
                let distance = (point.x * point.x + point.y * point.y + point.z * point.z).sqrt();

                radius = radius.max(distance);
            }
        }
    }

    radius
}

/// Measures how much one affine row scales its axis.
fn row_length(row: openfnv_core::TransformRow) -> f32 {
    (row.x * row.x + row.y * row.y + row.z * row.z).sqrt()
}

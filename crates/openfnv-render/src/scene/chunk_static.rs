//! Static model extraction and terrain helpers for scene chunks.

use std::collections::{BTreeMap, HashMap};

use openfnv_assets::AssetSource;
use openfnv_core::{FormId, Position};
use openfnv_data::{Landscape, Quadrant};
use openfnv_formats_dds::Dds;
use openfnv_formats_nif::Material;
use openfnv_models::{ModelCache, ModelPlacement, WorldPlacementExt};
use openfnv_world::{Cell, CellHandle, ReferenceHandle, World};

use crate::terrain::{DEFAULT_LAND_TEXTURE_PATH, QuadrantSource, TerrainBoundarySnapshot};
use crate::{RenderMaterial, Vertex};

use super::fade::ModelFade;
use super::world::{SceneMesh, TerrainSurface};

/// The default pipeline state for terrain and untextured meshes.
pub(in crate::scene) fn default_material() -> RenderMaterial {
    RenderMaterial::from_nif(&Material::default())
}

/// Resolves one landscape texture FormID to its diffuse archive path.
pub(in crate::scene) fn terrain_texture_path(world: &World, texture: FormId) -> Option<String> {
    if texture == FormId::from_raw(0) {
        return Some(DEFAULT_LAND_TEXTURE_PATH.to_string());
    }

    let form = world.form(texture)?;
    let land = world.land_texture(form)?;
    let set_form = world.form(land.texture_set?)?;
    let set = world.texture_set(set_form)?;

    set.diffuse.clone()
}

/// Captures the west and south neighbour quadrants that own shared terrain vertices.
pub(in crate::scene) fn terrain_boundary_snapshot(
    world: &World,
    cell_data: &Cell,
) -> TerrainBoundarySnapshot {
    let (Some(space), Some(grid)) = (cell_data.worldspace(), cell_data.grid()) else {
        return TerrainBoundarySnapshot::default();
    };
    let source = |offset_x: i32, offset_y: i32, quadrant: Quadrant| {
        let handle = world.cell_in_grid(space, grid.x + offset_x, grid.y + offset_y)?;
        let landscape = world.landscape(handle)?;

        Some(QuadrantSource::from_landscape(landscape, quadrant))
    };

    TerrainBoundarySnapshot {
        west_lower: source(-1, 0, Quadrant::BottomRight),
        west_upper: source(-1, 0, Quadrant::TopRight),
        south_left: source(0, -1, Quadrant::TopLeft),
        south_right: source(0, -1, Quadrant::TopRight),
        southwest: source(-1, -1, Quadrant::TopRight),
    }
}

/// Resolves every base and alpha layer texture path needed by a cell's terrain.
pub(in crate::scene) fn terrain_texture_paths(
    world: &World,
    landscape: &Landscape,
    boundary: &TerrainBoundarySnapshot,
) -> BTreeMap<FormId, String> {
    let mut paths = BTreeMap::new();
    paths.insert(FormId::from_raw(0), DEFAULT_LAND_TEXTURE_PATH.to_string());

    for quadrant in Quadrant::ALL {
        let source = QuadrantSource::from_landscape(landscape, quadrant);

        add_source_texture_paths(world, &source, &mut paths);
    }

    for source in boundary.sources() {
        add_source_texture_paths(world, source, &mut paths);
    }

    paths
}

/// Adds one quadrant source's resolved texture paths to a map.
fn add_source_texture_paths(
    world: &World,
    source: &QuadrantSource,
    paths: &mut BTreeMap<FormId, String>,
) {
    for texture in source.textures() {
        if let Some(path) = terrain_texture_path(world, texture) {
            paths.insert(texture, path);
        }
    }
}

impl TerrainSurface {
    /// Loads one quadrant's layer textures and builds its scene surface.
    pub(in crate::scene) fn from_layers(
        layers: &[FormId],
        weights: Vec<f32>,
        texture_paths: &BTreeMap<FormId, String>,
        assets: &AssetSource,
        missing: &mut BTreeMap<String, usize>,
        loaded: &mut BTreeMap<String, Option<usize>>,
        textures: &mut Vec<Dds>,
    ) -> Self {
        let mut layer_indices = Vec::with_capacity(layers.len());

        for texture in layers {
            let Some(path) = texture_paths.get(texture) else {
                layer_indices.push(None);

                continue;
            };

            if let Some(index) = loaded.get(path) {
                if index.is_none() {
                    *missing.entry(path.clone()).or_default() += 1;
                }

                layer_indices.push(*index);

                continue;
            }

            let index = assets
                .read_texture(path)
                .and_then(|bytes| Dds::from_shared_bytes(bytes).ok())
                .map(|dds| {
                    textures.push(dds);

                    textures.len() - 1
                });

            if index.is_none() {
                *missing.entry(path.clone()).or_default() += 1;
            }

            loaded.insert(path.clone(), index);
            layer_indices.push(index);
        }

        Self {
            layers: layer_indices,
            weights,
        }
    }
}

/// Statics collected before their textures are merged into the scene.
#[derive(Default)]
pub(in crate::scene) struct Statics {
    /// Scene meshes in terrain-first order; see `SceneMesh`.
    pub(in crate::scene) meshes: Vec<SceneMesh>,

    /// Model fade data parallel to `meshes`; `None` for terrain and imposters.
    pub(in crate::scene) fades: Vec<Option<ModelFade>>,

    /// Owning imposter reference FormID parallel to `meshes`.
    pub(in crate::scene) imposters: Vec<Option<FormId>>,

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
            .and_then(|bytes| Dds::from_shared_bytes(bytes).ok())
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

impl Statics {
    /// Builds the enabled placed static references of one cell window.
    pub(in crate::scene) fn from_world(
        world: &World,
        assets: &AssetSource,
        cells: &[CellHandle],
        outside_cells: &[ReferenceHandle],
        models: &ModelCache,
    ) -> Self {
        let mut result = Self::default();
        let mut placements = Vec::new();

        for handle in cells {
            let Some(cell) = world.cell(*handle) else {
                continue;
            };

            placements.clear();

            if !world.cell_reference_placements(cell, &mut placements, &|| false) {
                continue;
            }

            for placement in &placements {
                place_model(assets, models, placement, &mut result);
            }
        }

        for handle in outside_cells {
            let Some(reference) = world.reference(*handle) else {
                continue;
            };

            add_reference_placements(
                world,
                reference,
                assets,
                models,
                &mut placements,
                &mut result,
            );
        }

        result
    }
}

/// Places one reference's captured models into the static list.
fn add_reference_placements(
    world: &World,
    reference: &openfnv_world::Reference,
    assets: &AssetSource,
    models: &ModelCache,
    placements: &mut Vec<openfnv_models::ModelPlacement>,
    result: &mut Statics,
) {
    placements.clear();
    world.reference_placements(reference, placements);

    for placement in placements.iter() {
        place_model(assets, models, placement, result);
    }
}

/// Places one model with the shared model cache and accumulates its statics.
pub(in crate::scene) fn place_model(
    assets: &AssetSource,
    models: &ModelCache,
    placement: &ModelPlacement,
    result: &mut Statics,
) {
    if placement.actor {
        return;
    }

    let Some(parsed) = models.model(assets, &placement.model) else {
        result.skipped += 1;

        return;
    };
    let Some(scene) = parsed.scene() else {
        result.skipped += 1;

        return;
    };

    let fade = ModelFade {
        center: placement.transform.transform_point(Position::ZERO),
        radius: model_bound_radius(scene),
    };
    let base = attached_transform(models, assets, placement);

    for source in &scene.meshes {
        let world = base.multiply(&source.world);
        let material = RenderMaterial::from_nif(&source.material);
        let path = source
            .material
            .textures
            .as_ref()
            .and_then(|set| set.paths.iter().find(|path| !path.is_empty()))
            .map(String::as_str);
        let texture = result.texture(assets, path);

        if texture.is_some() {
            result.textured += 1;
        }

        result.meshes.push(
            SceneMesh::builder()
                .vertices(Vertex::from_mesh_with_world(source, &world))
                .indices(source.geometry.indices.clone())
                .material(material)
                .texture(texture)
                .build(),
        );
        result.fades.push((!placement.imposter).then_some(fade));
        result
            .imposters
            .push(placement.imposter.then_some(placement.owner));
    }
}

/// Composes a placement with its skeleton bone matrix when the part is attached.
fn attached_transform(
    models: &ModelCache,
    assets: &AssetSource,
    placement: &ModelPlacement,
) -> openfnv_core::TransformMatrix {
    let Some(attachment) = &placement.bone_attachment else {
        return placement.transform;
    };
    let bone = models
        .model(assets, &attachment.model)
        .and_then(|model| model.node_matrix(&attachment.bone).copied())
        .unwrap_or(openfnv_core::TransformMatrix::IDENTITY);

    placement.transform.multiply(&bone)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_alpha_texture_uses_the_default_land_texture_path() {
        let world = World::new();

        assert_eq!(
            terrain_texture_path(&world, FormId::from_raw(0)),
            Some(DEFAULT_LAND_TEXTURE_PATH.to_string())
        );
    }
}

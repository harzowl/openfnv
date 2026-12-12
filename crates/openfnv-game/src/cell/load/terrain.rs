//! Landscape texture loading and terrain spawning for one cell.

use std::collections::BTreeSet;

use bevy::prelude::*;
use openfnv_engine::{
    ColliderHandle, ConvertedTerrain, LandscapeTextures, TerrainAssets, TerrainMaterial, to_bevy,
};
use openfnv_formats::FormId;
use openfnv_formats::asset::AssetSource;
use openfnv_formats::esm::{Landscape, LoadOrder, Plugin as EsmPlugin, Record, RecordInfo};
use openfnv_formats::nif::Vector3 as NifVector3;
use openfnv_formats::terrain::Terrain;
use tracing::{debug, warn};

use super::super::query::{self, resolve_record};
use super::super::target::CellCoord;
use super::{AssetWorld, CellOutput};

/// Resolves landscape textures and parses the cell's `LAND` record.
#[tracing::instrument(level = "debug", skip_all, fields(x = coord.x, y = coord.y))]
pub(super) fn load_landscape(
    plugin: &EsmPlugin,
    order: &LoadOrder,
    records: &[RecordInfo],
    textures: &mut LandscapeTextures,
    coord: CellCoord,
) -> Option<Landscape> {
    let Some(form_id) = query::find_landscape_form(records) else {
        debug!(
            x = coord.x,
            y = coord.y,
            "cell has no landscape record; using the worldspace default height"
        );

        return None;
    };
    let landscape = match plugin.record(form_id) {
        Ok(Some(Record::Landscape { landscape })) => landscape,
        Ok(_) => {
            warn!(form_id = ?form_id, "landscape record is missing");

            return None;
        }
        Err(error) => {
            warn!(form_id = ?form_id, %error, "landscape record could not be parsed");

            return None;
        }
    };
    let loaded = load_landscape_textures(plugin, order, &landscape, textures);
    debug!(
        x = coord.x,
        y = coord.y,
        textures = loaded,
        "landscape textures resolved for cell"
    );

    Some(landscape)
}

/// Decodes a typed landscape record, logging a failure.
pub(super) fn parse_terrain(landscape: &Landscape) -> Option<Terrain> {
    match Terrain::from_landscape(landscape) {
        Ok(terrain) => Some(terrain),
        Err(error) => {
            warn!(%error, "landscape could not be decoded");

            None
        }
    }
}

/// Marks a full-detail terrain quadrant mesh.
#[derive(Component)]
pub(super) struct TerrainMesh;

/// One terrain spawn's placement and owned asset handles.
pub(super) struct TerrainSpawn<'a> {
    /// Decoded terrain to convert.
    pub(super) terrain: &'a Terrain,

    /// Cell coordinate for placement and collision.
    pub(super) coord: CellCoord,

    /// `XCLC` force-hide flags.
    pub(super) hidden_quadrants: u32,

    /// Cell root that owns the terrain entities.
    pub(super) parent: Entity,

    /// Landscape materials created for this cell.
    pub(super) materials: &'a mut Vec<Handle<TerrainMaterial>>,

    /// Weight textures created for this cell.
    pub(super) weights: &'a mut Vec<Handle<Image>>,
}

/// Converts and spawns the four terrain quadrants at the cell centre.
#[tracing::instrument(level = "debug", skip_all, fields(x = spawn.coord.x, y = spawn.coord.y))]
pub(super) fn spawn_terrain(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    source: &AssetSource,
    spawn: TerrainSpawn<'_>,
) -> Option<ColliderHandle> {
    let collider = output
        .physics
        .add_terrain(spawn.terrain, spawn.coord.origin());

    if collider.is_none() {
        warn!("terrain has no height data for collision");
    }

    let converted = output.conversion.convert_terrain(
        spawn.terrain,
        &output.textures,
        source,
        spawn.hidden_quadrants,
        TerrainAssets {
            meshes: &mut assets.meshes,
            materials: &mut assets.terrain_materials,
            images: &mut assets.images,
        },
    );
    let centre = spawn.coord.centre();
    let translation = to_bevy(NifVector3::new(centre.x, centre.y, 0.0));
    let root = commands
        .spawn((
            Transform::from_translation(translation),
            Visibility::Inherited,
        ))
        .id();

    commands.entity(root).insert(ChildOf(spawn.parent));
    spawn_quadrants(commands, &converted, root, spawn.materials, spawn.weights);

    collider
}

/// Spawns each converted terrain quadrant under the cell terrain root.
fn spawn_quadrants(
    commands: &mut Commands,
    converted: &ConvertedTerrain,
    root: Entity,
    materials: &mut Vec<Handle<TerrainMaterial>>,
    weights: &mut Vec<Handle<Image>>,
) {
    for quadrant in &converted.quadrants {
        commands.spawn((
            Mesh3d(quadrant.mesh.clone()),
            MeshMaterial3d(quadrant.material.clone()),
            Transform::default(),
            ChildOf(root),
            TerrainMesh,
        ));
        materials.push(quadrant.material.clone());
        weights.extend(quadrant.weights.iter().cloned());
    }
}

/// Resolves the `LTEX`/`TXST` landscape textures used by a cell.
///
/// Returns the number of paths inserted into the converter's table. Missing
/// records are logged and skipped so one bad texture cannot stop the cell.
pub(crate) fn load_landscape_textures(
    plugin: &EsmPlugin,
    order: &LoadOrder,
    landscape: &Landscape,
    textures: &mut LandscapeTextures,
) -> usize {
    let layers = landscape_layers(landscape);
    let mut loaded = 0;

    for texture in layers {
        if let Some(path) = landscape_texture_path(plugin, order, texture) {
            textures.insert(texture, path);
            loaded += 1;
        }
    }

    loaded
}

/// Returns the non-null landscape texture IDs used by a cell.
///
/// FormID 0 is the null layer: the quadrant has no texture assigned, so it is
/// not a missing `LTEX` record and must not be resolved or warned about.
fn landscape_layers(landscape: &Landscape) -> BTreeSet<FormId> {
    landscape
        .base_textures
        .iter()
        .map(|layer| layer.texture)
        .chain(
            landscape
                .alpha_layers
                .iter()
                .map(|layer| layer.texture.texture),
        )
        .filter(|texture| texture.raw() != 0)
        .collect()
}

/// Resolves one `LTEX` through its `TXST` to a base image path.
fn landscape_texture_path(
    plugin: &EsmPlugin,
    order: &LoadOrder,
    texture: FormId,
) -> Option<String> {
    let (ltex_plugin, ltex_id) = resolve_record(order, plugin, texture)?;
    let ltex = match ltex_plugin.record(ltex_id) {
        Ok(Some(Record::LandscapeTexture {
            landscape_texture: ltex,
        })) => ltex,
        Ok(_) => {
            warn!(form_id = ?texture, "landscape texture record is missing");
            return None;
        }
        Err(error) => {
            warn!(form_id = ?texture, %error, "landscape texture record could not be parsed");
            return None;
        }
    };
    let Some(texture_set) = ltex.texture_set else {
        warn!(form_id = ?texture, "landscape texture has no texture set");
        return None;
    };
    let (txst_plugin, txst_id) = resolve_record(order, ltex_plugin, texture_set)?;
    let texture_set = match txst_plugin.record(txst_id) {
        Ok(Some(Record::TextureSet { texture_set })) => texture_set,
        Ok(_) => {
            warn!(form_id = ?texture_set, "texture set record is missing");
            return None;
        }
        Err(error) => {
            warn!(form_id = ?texture_set, %error, "texture set record could not be parsed");
            return None;
        }
    };

    texture_set
        .base_image
        .as_ref()
        .map(|image| image.as_str().to_string())
}

#[cfg(test)]
mod tests {
    use openfnv_formats::FormId;
    use openfnv_formats::esm::{
        Landscape, LandscapeAlphaLayer, LandscapeData, LandscapeLayer, RecordFlags,
    };

    use super::landscape_layers;

    fn layer(texture: u32) -> LandscapeLayer {
        LandscapeLayer {
            texture: FormId::from_raw(texture),
            quadrant: 0,
            layer: 0,
        }
    }

    #[test]
    fn null_landscape_layers_are_ignored() {
        let landscape = Landscape {
            form_id: FormId::from_raw(1),
            flags: RecordFlags::default(),
            data: LandscapeData::from_raw(0),
            vertex_heights: None,
            vertex_normals: None,
            vertex_colors: None,
            base_textures: vec![layer(0), layer(5)],
            alpha_layers: vec![LandscapeAlphaLayer {
                texture: layer(0),
                vertex_weights: None,
            }],
        };

        let layers = landscape_layers(&landscape);

        assert_eq!(layers.len(), 1);
        assert!(layers.contains(&FormId::from_raw(5)));
    }
}

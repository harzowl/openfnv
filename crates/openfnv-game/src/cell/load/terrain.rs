//! Landscape texture loading and terrain spawning for one cell.

use bevy::prelude::*;
use openfnv_engine::{ColliderHandle, ConvertedTerrain, LandscapeTextures, to_bevy};
use openfnv_formats::asset::AssetSource;
use openfnv_formats::esm::{Landscape, LoadOrder, Plugin as EsmPlugin, Record, RecordInfo};
use openfnv_formats::nif::Vector3 as NifVector3;
use openfnv_formats::terrain::Terrain;
use tracing::{debug, warn};

use super::super::query;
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
        warn!(x = coord.x, y = coord.y, "cell has no landscape record");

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
    let loaded = query::load_landscape_textures(plugin, order, &landscape, textures);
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

/// Converts and spawns the four terrain quadrants at the cell centre.
#[tracing::instrument(level = "debug", skip_all, fields(x = coord.x, y = coord.y))]
pub(super) fn spawn_terrain(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    source: &AssetSource,
    terrain: &Terrain,
    coord: CellCoord,
    parent: Entity,
) -> Option<ColliderHandle> {
    let collider = output.physics.add_terrain(terrain, coord.origin());

    if collider.is_none() {
        warn!("terrain has no height data for collision");
    }

    let converted = output.conversion.convert_terrain(
        terrain,
        &output.textures,
        source,
        &mut assets.meshes,
        &mut assets.materials,
        &mut assets.images,
    );
    let centre = coord.centre();
    let translation = to_bevy(NifVector3::new(centre.x, centre.y, 0.0));
    let root = commands
        .spawn((
            Transform::from_translation(translation),
            Visibility::Inherited,
        ))
        .id();

    commands.entity(root).insert(ChildOf(parent));
    spawn_quadrants(commands, &converted, root);

    collider
}

/// Spawns each converted terrain quadrant under the cell terrain root.
fn spawn_quadrants(commands: &mut Commands, converted: &ConvertedTerrain, root: Entity) {
    for quadrant in &converted.quadrants {
        commands.spawn((
            Mesh3d(quadrant.mesh.clone()),
            MeshMaterial3d(quadrant.material.clone()),
            Transform::default(),
            ChildOf(root),
        ));
    }
}

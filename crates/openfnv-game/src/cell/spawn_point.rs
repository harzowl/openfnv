//! Terrain sampling and the player spawn position for one cell.

use bevy::prelude::Vec3;
use openfnv_engine::to_bevy;
use openfnv_formats::esm::{LoadOrder, Plugin, Record, RecordInfo, Signature};
use openfnv_formats::nif::Vector3 as NifVector3;
use openfnv_formats::terrain::{GRID_SIDE, GridPoint, Terrain};

use super::query;
use super::target::CellCoord;
use crate::{MovementConfig, PlayerSpawn};

/// Ground height used when a cell has no decoded landscape.
const FALLBACK_GROUND_HEIGHT: f32 = 0.0;

/// Writes the player spawn from the terrain height near the cell centre.
pub(crate) fn place_spawn(
    spawn: &mut PlayerSpawn,
    movement: &MovementConfig,
    terrain: &Option<Terrain>,
    coord: CellCoord,
) {
    let ground = terrain
        .as_ref()
        .and_then(terrain_height)
        .unwrap_or(FALLBACK_GROUND_HEIGHT);

    spawn.position = spawn_position(coord, ground, movement);
}

/// Writes the player spawn at an interior marker, or at the cell origin.
///
/// Interior cells place their references at arbitrary offsets. A configured
/// target spawns at the cell's `XMarkerHeading` or `XMarker` when one exists,
/// which is the anchor the console uses for a teleport.
pub(crate) fn place_interior_spawn(
    spawn: &mut PlayerSpawn,
    movement: &MovementConfig,
    marker: Option<Vec3>,
) {
    let base = marker.unwrap_or(Vec3::ZERO);
    spawn.position = base + Vec3::Y * (movement.capsule_radius + movement.capsule_half_height);
}

/// Finds the first interior spawn marker in a cell's reference list.
pub(crate) fn interior_marker(
    plugin: &Plugin,
    order: &LoadOrder,
    records: &[RecordInfo],
) -> Option<Vec3> {
    let mut fallback = None;

    for info in records
        .iter()
        .filter(|info| info.signature == Signature::REFR)
    {
        let Some(reference) = query::parse_reference(plugin, info) else {
            continue;
        };
        let Some(base) = reference.base else {
            continue;
        };
        let Some(placement) = reference.placement else {
            continue;
        };
        let Some((base_plugin, base_id)) = query::resolve_record(order, plugin, base) else {
            continue;
        };
        let record = match base_plugin.record(base_id) {
            Ok(Some(record)) => record,
            _ => continue,
        };
        let editor_id = match &record {
            Record::Static { static_record } => static_record.editor_id.as_deref(),
            Record::MovableStatic { movable_static } => movable_static.editor_id.as_deref(),
            _ => None,
        };
        let position = to_bevy(NifVector3::new(
            placement.position.x,
            placement.position.y,
            placement.position.z,
        ));

        match editor_id {
            Some("XMarkerHeading") => return Some(position),
            Some("XMarker") => fallback = fallback.or(Some(position)),
            _ => {}
        }
    }

    fallback
}

/// Returns the terrain height at the sample nearest the cell centre.
pub(crate) fn terrain_height(terrain: &Terrain) -> Option<f32> {
    // The 33x33 grid puts sample 16 exactly on the 4096-unit cell centre.
    terrain.height_at(GridPoint::new(GRID_SIDE / 2, GRID_SIDE / 2))
}

/// Builds the capsule centre at a ground height in Bevy space.
///
/// The cell centre is a game-space XY point and the height is game-space Z.
/// The axis seam converts the pair once, and the capsule's bottom sitting on
/// the ground means one radius plus one cylindrical half height above it.
pub(crate) fn spawn_position(
    coord: CellCoord,
    ground_height: f32,
    movement: &MovementConfig,
) -> Vec3 {
    let centre = coord.centre();
    let capsule = ground_height + movement.capsule_radius + movement.capsule_half_height;

    to_bevy(NifVector3::new(centre.x, centre.y, capsule))
}

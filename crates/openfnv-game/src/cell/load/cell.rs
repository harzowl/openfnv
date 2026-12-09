//! Loading one exterior cell's terrain and references.

use std::collections::BTreeSet;

use bevy::prelude::*;
use openfnv_engine::{ColliderHandle, LandscapeTextures};
use openfnv_formats::FormId;
use openfnv_formats::asset::AssetSource;
use openfnv_formats::esm::{Landscape, LoadOrder, Plugin as EsmPlugin, RecordInfo};
use openfnv_formats::terrain::Terrain;

use super::super::query;
use super::super::target::CellCoord;
use super::model::{CellCounts, ReferenceFilter, ReferencePass, spawn_references};
use super::stream::LoadedCell;
use super::terrain::{load_landscape, parse_terrain, spawn_terrain};
use super::{AssetWorld, CellOutput, LoadSources};

/// Loads one cell's terrain and static references.
#[tracing::instrument(
    level = "debug",
    skip_all,
    fields(x = cell.coord.x, y = cell.coord.y)
)]
pub(super) fn load_cell(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    cell: &query::LocatedCell,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    persistent_root: Entity,
    persistent_seen: &mut BTreeSet<FormId>,
) -> (Option<Terrain>, CellCounts, LoadedCell) {
    let root = commands
        .spawn((Transform::default(), Visibility::Inherited))
        .id();
    let records = query::cell_records(sources.plugin, cell.form_id);
    let (terrain, textures) = load_cell_landscape(
        sources.plugin,
        sources.order,
        &records,
        &mut output.textures,
        cell.coord,
    );
    let mut colliders: Vec<ColliderHandle> = spawn_cell_terrain(
        commands,
        output,
        assets,
        sources.source,
        terrain.as_ref(),
        cell.coord,
        root,
    )
    .into_iter()
    .collect();
    let roots = CellRoots {
        temporary: root,
        persistent: persistent_root,
    };
    let (counts, mut reference_colliders) = spawn_cell_references(
        commands,
        sources,
        &records,
        output,
        assets,
        roots,
        persistent_seen,
    );
    colliders.append(&mut reference_colliders);
    let loaded = LoadedCell {
        root,
        colliders,
        textures,
        editor_id: cell.editor_id.clone(),
    };

    (terrain, counts, loaded)
}

/// Loads a cell's landscape, terrain, and texture set.
fn load_cell_landscape(
    plugin: &EsmPlugin,
    order: &LoadOrder,
    records: &[RecordInfo],
    textures: &mut LandscapeTextures,
    coord: CellCoord,
) -> (Option<Terrain>, BTreeSet<FormId>) {
    let landscape = load_landscape(plugin, order, records, textures, coord);
    let terrain = landscape.as_ref().and_then(parse_terrain);
    let ids = landscape
        .as_ref()
        .map(landscape_textures)
        .unwrap_or_default();

    (terrain, ids)
}

/// Spawns a cell's terrain and returns its collider.
fn spawn_cell_terrain(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    source: &AssetSource,
    terrain: Option<&Terrain>,
    coord: CellCoord,
    root: Entity,
) -> Option<ColliderHandle> {
    let terrain = terrain?;

    spawn_terrain(commands, output, assets, source, terrain, coord, root)
}

/// The temporary and persistent roots for one cell's references.
struct CellRoots {
    /// Parent of references unloaded with the cell.
    temporary: Entity,

    /// Parent of references that outlive the cell.
    persistent: Entity,
}

/// Spawns both reference passes and returns the temporary colliders.
fn spawn_cell_references(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    records: &[RecordInfo],
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    roots: CellRoots,
    persistent_seen: &mut BTreeSet<FormId>,
) -> (CellCounts, Vec<ColliderHandle>) {
    let mut colliders = Vec::new();
    let mut counts = spawn_references(
        commands,
        output,
        assets,
        &mut colliders,
        persistent_seen,
        ReferencePass {
            sources,
            records,
            filter: ReferenceFilter::Temporary,
            parent: roots.temporary,
        },
    );
    let mut persistent_colliders = Vec::new();
    let persistent = spawn_references(
        commands,
        output,
        assets,
        &mut persistent_colliders,
        persistent_seen,
        ReferencePass {
            sources,
            records,
            filter: ReferenceFilter::Persistent,
            parent: roots.persistent,
        },
    );
    counts.static_references += persistent.static_references;
    counts.colliders += persistent.colliders;

    (counts, colliders)
}

/// Collects the landscape texture FormIDs one cell uses.
fn landscape_textures(landscape: &Landscape) -> BTreeSet<FormId> {
    let base = landscape.base_textures.iter().map(|layer| layer.texture);
    let alpha = landscape
        .alpha_layers
        .iter()
        .map(|layer| layer.texture.texture);

    base.chain(alpha).collect()
}

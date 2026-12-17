//! Retail worldspace terrain LOD loading and streaming.

mod extract;
mod material;
mod model;
mod objects;
mod settings;
mod stream;
mod tree;

use std::sync::Arc;

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{
    CancelToken, FormId, JobOutcome, JobPolicy, JobResponse, JobService, WindowError,
};
use openfnv_models::ModelCache;
use openfnv_settings::Lod;
use openfnv_world::World;

use crate::settings::RenderSettings;
use crate::{GameAssets, SessionHost};

use extract::{LodChunkCache, PreparedLodChunk, prepared_lod_node};
use material::TerrainLodMaterialPlugin;
use objects::{
    ObjectBlockCache, ObjectBlockRequest, PreparedObjectBlock, prepared_object_block,
    select_object_blocks,
};
use settings::{DlodSettings, lod_worldspace};
use stream::{
    ObjectLodStream, TerrainLodNoise, TerrainLodStream, load_terrain_lod_noise, poll_terrain_lod,
    stream_object_lod, stream_terrain_lod,
};
use tree::{LodNodeKey, LodView, select_nodes};

/// One requested terrain LOD quadtree view.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct TerrainLodRequest {
    /// Root worldspace FormID, or `None` for interiors and missing settings.
    worldspace: Option<FormId>,

    /// Worldspace editor ID used to build LOD asset paths.
    worldspace_name: String,

    /// Selected leaf nodes in deterministic traversal order.
    nodes: Vec<LodNodeKey>,

    /// Selected distant-object blocks in deterministic traversal order.
    blocks: Vec<ObjectBlockRequest>,
}

/// One prepared terrain LOD window returned by the worker.
pub(crate) struct TerrainLodWindow {
    /// Prepared chunks in selected node order.
    pub(crate) chunks: Vec<Arc<PreparedLodChunk>>,

    /// Prepared distant-object blocks in selected order.
    pub(crate) blocks: Vec<Arc<PreparedObjectBlock>>,
}

/// Background worker for terrain LOD chunks.
#[derive(Resource)]
pub(crate) struct TerrainLodService {
    /// Bounded latest-request-wins job state.
    jobs: JobService<TerrainLodRequest, TerrainLodRequest, TerrainLodWindow, WindowError>,
}

#[bon::bon]
impl TerrainLodService {
    /// Starts the worker with the shared archives and model cache.
    #[builder]
    pub(crate) fn new(
        handles: crate::scene::worker::SessionHandles,

        #[builder(default)] policy: JobPolicy,
    ) -> std::io::Result<Self> {
        let crate::scene::worker::SessionHandles {
            world: _,
            assets,
            models,
        } = handles;
        let mut cache = LodChunkCache::default();
        let mut object_cache = ObjectBlockCache::default();
        let jobs = JobService::builder()
            .thread_name("openfnv-terrain-lod")
            .policy(policy)
            .worker(move |request: &TerrainLodRequest, cancel: &CancelToken| {
                build_lod_window(
                    &assets,
                    &models,
                    &mut cache,
                    &mut object_cache,
                    request,
                    cancel,
                )
            })
            .build()?;

        Ok(Self { jobs })
    }

    /// Submits one view unless the selected node set is unchanged.
    fn request(&mut self, request: TerrainLodRequest) {
        self.jobs.submit_if_changed(request.clone(), request);
    }

    /// Returns the latest accepted request generation.
    fn generation(&self) -> u64 {
        self.jobs.generation()
    }

    /// Polls one current-generation result.
    fn poll(&mut self) -> Option<JobResponse<TerrainLodRequest, TerrainLodWindow, WindowError>> {
        self.jobs.poll()
    }
}

impl crate::scene::worker::SessionWorker for TerrainLodService {
    const LABEL: &'static str = "terrain lod";

    fn start(handles: crate::scene::worker::SessionHandles) -> std::io::Result<Self> {
        Self::builder().handles(handles).build()
    }
}

/// Latest terrain LOD quadtree view and cached worldspace settings.
#[derive(Resource, Default)]
pub(crate) struct TerrainLodViewState {
    /// Worldspace owning the loaded LOD settings.
    worldspace: Option<FormId>,

    /// Worldspace editor ID for asset path building.
    worldspace_name: String,

    /// Parsed settings, or `None` when this worldspace has no LOD file.
    settings: Option<DlodSettings>,

    /// View inputs used by the quadtree and material updates.
    view: LodView,

    /// Selected leaf nodes for the current view.
    nodes: Vec<LodNodeKey>,

    /// Selected distant-object blocks for the current view.
    blocks: Vec<ObjectBlockRequest>,
}

/// Install worldspace terrain LOD loading and streaming.
pub(crate) struct TerrainLodPlugin;

impl Plugin for TerrainLodPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TerrainLodViewState>()
            .init_resource::<TerrainLodStream>()
            .init_resource::<ObjectLodStream>()
            .init_resource::<TerrainLodNoise>()
            .add_plugins(TerrainLodMaterialPlugin)
            .add_systems(
                Startup,
                (
                    crate::scene::worker::start_session_worker::<TerrainLodService>,
                    load_terrain_lod_noise,
                ),
            )
            .add_systems(
                PostUpdate,
                (
                    request_terrain_lod,
                    poll_terrain_lod,
                    stream_terrain_lod,
                    stream_object_lod,
                )
                    .chain(),
            );
    }
}

/// Selects and requests the retail LOD quadtree around the player.
fn request_terrain_lod(
    host: Option<Res<SessionHost>>,
    assets: Option<Res<GameAssets>>,
    render_settings: Option<Res<RenderSettings>>,
    mut view_state: ResMut<TerrainLodViewState>,
    service: Option<ResMut<TerrainLodService>>,
) {
    let (grid_size, lod) = render_settings
        .as_deref()
        .map_or((5, Lod::default()), |settings| {
            (settings.cell_radius() * 2 + 1, *settings.lod())
        });
    let request = match (host, assets) {
        (Some(host), Some(assets)) => host
            .session
            .as_ref()
            .zip(host.pose())
            .map(|(session, pose)| {
                let world = session.world();

                update_lod_view(
                    &world,
                    &assets.source,
                    &mut view_state,
                    session.cell(),
                    pose.transform.position,
                    grid_size,
                    lod,
                )
            })
            .unwrap_or_else(|| {
                *view_state = TerrainLodViewState::default();

                TerrainLodRequest::default()
            }),
        _ => {
            *view_state = TerrainLodViewState::default();

            TerrainLodRequest::default()
        }
    };

    if let Some(mut service) = service {
        service.request(request);
    }
}

/// Resets the cached view and returns an empty request.
fn clear_lod_view(state: &mut TerrainLodViewState) -> TerrainLodRequest {
    *state = TerrainLodViewState::default();

    TerrainLodRequest::default()
}

/// Resolves the root LOD worldspace, its editor ID and the current cell.
fn lod_cell_context(
    world: &World,
    cell: openfnv_world::CellHandle,
) -> Option<(FormId, String, i32, i32)> {
    let cell_data = world.cell(cell)?;
    let worldspace = cell_data.worldspace()?;
    let grid = cell_data.grid()?;
    let root = lod_worldspace(world, worldspace);
    let root_id = world.form_data(root).map(openfnv_world::Form::id)?;
    let name = world
        .worldspace_data(root)
        .and_then(|data| data.named.editor_id.clone())?;

    Some((root_id, name, grid.x, grid.y))
}

/// Loads worldspace settings when the owning root worldspace changes.
fn load_lod_settings(
    state: &mut TerrainLodViewState,
    assets: &AssetSource,
    root_id: FormId,
    worldspace_name: &str,
) {
    if state.worldspace == Some(root_id) {
        return;
    }

    state.worldspace = Some(root_id);
    state.worldspace_name = worldspace_name.to_string();
    state.settings = DlodSettings::load(assets, worldspace_name);
}

/// Builds one LOD request from the worldspace and player position.
fn update_lod_view(
    world: &World,
    assets: &AssetSource,
    state: &mut TerrainLodViewState,
    cell: openfnv_world::CellHandle,
    position: openfnv_core::Position,
    grid_size: i32,
    lod: Lod,
) -> TerrainLodRequest {
    let Some((root_id, worldspace_name, cell_x, cell_y)) = lod_cell_context(world, cell) else {
        return clear_lod_view(state);
    };
    load_lod_settings(state, assets, root_id, &worldspace_name);

    let Some(settings) = state.settings.as_ref() else {
        state.nodes.clear();

        return TerrainLodRequest::default();
    };
    let view = LodView {
        x: position.x,
        y: position.y,
        cell_x,
        cell_y,
        grid_size,
        split_distance_mult: lod.split_distance_multiplier,
        morph_start_distance_mult: lod.morph_start_distance_multiplier,
        morph_end_distance_mult: lod.morph_end_distance_multiplier,
    };
    let nodes = select_nodes(settings, view);
    let blocks = select_object_blocks(settings, &lod, position.x, position.y);
    state.view = view;
    state.nodes = nodes.clone();
    state.blocks = blocks.clone();

    TerrainLodRequest {
        worldspace: Some(root_id),
        worldspace_name,
        nodes,
        blocks,
    }
}

/// Prepares one request's distant-object blocks, returning `None` when
/// cancelled.
fn prepare_object_blocks(
    assets: &AssetSource,
    cache: &mut ObjectBlockCache,
    worldspace: FormId,
    worldspace_name: &str,
    requests: &[ObjectBlockRequest],
    cancel: &CancelToken,
) -> Option<Vec<Arc<PreparedObjectBlock>>> {
    let mut blocks = Vec::with_capacity(requests.len());

    for block_request in requests {
        if cancel.is_cancelled() {
            return None;
        }

        blocks.push(prepared_object_block(
            assets,
            cache,
            worldspace,
            worldspace_name,
            *block_request,
        ));
    }

    Some(blocks)
}

/// Counts prepared meshes and textures for one LOD window trace.
struct LodWindowCounts {
    /// Prepared terrain meshes.
    meshes: usize,

    /// Prepared diffuse and normal textures.
    textures: usize,
}

/// Prepares one request's nodes, returning `None` when cancelled.
fn prepare_lod_chunks(
    assets: &AssetSource,
    cache: &mut LodChunkCache,
    request: &TerrainLodRequest,
    worldspace: FormId,
    cancel: &CancelToken,
) -> Option<(Vec<Arc<PreparedLodChunk>>, LodWindowCounts)> {
    let mut chunks = Vec::with_capacity(request.nodes.len());
    let mut counts = LodWindowCounts {
        meshes: 0,
        textures: 0,
    };

    for node in &request.nodes {
        if cancel.is_cancelled() {
            return None;
        }

        let prepared =
            prepared_lod_node(assets, cache, worldspace, &request.worldspace_name, *node);

        if cancel.is_cancelled() {
            return None;
        }

        if prepared.mesh.is_some() {
            counts.meshes += 1;
        }

        if prepared.diffuse.is_some() {
            counts.textures += 1;
        }

        if prepared.normal.is_some() {
            counts.textures += 1;
        }

        chunks.push(prepared);
    }

    Some((chunks, counts))
}

/// Builds every selected terrain LOD chunk, reusing cached nodes.
fn build_lod_window(
    assets: &AssetSource,
    models: &ModelCache,
    cache: &mut LodChunkCache,
    object_cache: &mut ObjectBlockCache,
    request: &TerrainLodRequest,
    cancel: &CancelToken,
) -> JobOutcome<TerrainLodWindow, WindowError> {
    let Some(worldspace) = request.worldspace else {
        return JobOutcome::Completed {
            value: TerrainLodWindow {
                chunks: Vec::new(),
                blocks: Vec::new(),
            },
        };
    };
    let span = tracing::trace_span!(
        "build_terrain_lod",
        worldspace = worldspace.raw(),
        worldspace_name = request.worldspace_name.as_str(),
        nodes = request.nodes.len(),
        textures = tracing::field::Empty,
        chunks = tracing::field::Empty,
        meshes = tracing::field::Empty
    );
    let _enter = span.enter();
    let Some((chunks, counts)) = prepare_lod_chunks(assets, cache, request, worldspace, cancel)
    else {
        return JobOutcome::Cancelled;
    };
    let Some(blocks) = prepare_object_blocks(
        assets,
        object_cache,
        worldspace,
        &request.worldspace_name,
        &request.blocks,
        cancel,
    ) else {
        return JobOutcome::Cancelled;
    };

    openfnv_models::trace_window_cache_metrics(assets, models, cache.metrics());
    span.record("textures", counts.textures);
    span.record("chunks", chunks.len());
    span.record("meshes", counts.meshes);
    tracing::info!(
        worldspace = worldspace.raw(),
        nodes = request.nodes.len(),
        chunks = chunks.len(),
        blocks = blocks.len(),
        meshes = counts.meshes,
        textures = counts.textures,
        "terrain lod prepared"
    );

    JobOutcome::Completed {
        value: TerrainLodWindow { chunks, blocks },
    }
}

#[cfg(test)]
mod tests;

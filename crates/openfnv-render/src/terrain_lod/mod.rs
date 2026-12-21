//! Retail worldspace terrain LOD loading and streaming.

mod extract;
mod material;
mod model;
mod objects;
mod settings;
mod stream;
mod tree;
mod view;

use std::sync::Arc;

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{
    CancelToken, FormId, JobOutcome, JobPolicy, JobResponse, JobService, WindowError,
};
use openfnv_models::ModelCache;
pub(crate) use view::TerrainLodViewState;
use view::request_terrain_lod;

use extract::{LodChunkCache, PreparedLodChunk, prepared_lod_node};
use material::TerrainLodMaterialPlugin;
use objects::{ObjectBlockCache, ObjectBlockRequest, PreparedObjectBlock, prepared_object_block};
use stream::{
    ObjectLodStream, TerrainLodNoise, TerrainLodStream, load_terrain_lod_noise, poll_terrain_lod,
    stream_object_lod, stream_terrain_lod,
};
use tree::LodNodeKey;

/// Cheap metadata echoed with one terrain LOD response.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct TerrainLodKey {
    /// Root worldspace FormID, or `None` for an empty view.
    pub(crate) worldspace: Option<FormId>,

    /// Number of selected leaf nodes.
    pub(crate) nodes: usize,

    /// Number of selected distant-object blocks.
    pub(crate) blocks: usize,
}

/// One requested terrain LOD quadtree view.
#[derive(Debug, PartialEq, Eq, Default)]
pub(crate) struct TerrainLodRequest {
    /// Root worldspace FormID, or `None` for interiors and missing settings.
    worldspace: Option<FormId>,

    /// Worldspace editor ID used to build LOD asset paths.
    worldspace_name: String,

    /// Selected leaf nodes in deterministic traversal order.
    nodes: Vec<LodNodeKey>,

    /// Selected distant-object blocks in nearest-first deterministic order.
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
    jobs: JobService<TerrainLodKey, TerrainLodRequest, TerrainLodWindow, WindowError>,
}

#[bon::bon]
impl TerrainLodService {
    /// Starts the worker with the shared archives and model cache.
    #[builder(start_fn = builder, finish_fn = build)]
    pub(crate) fn spawn(
        handles: crate::scene::worker::SessionHandles,

        #[builder(default = JobPolicy::default())] policy: JobPolicy,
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

    /// Submits one view without cloning its node and block lists.
    fn request(&mut self, request: TerrainLodRequest) {
        let key = TerrainLodKey {
            worldspace: request.worldspace,
            nodes: request.nodes.len(),
            blocks: request.blocks.len(),
        };
        let _generation = self.jobs.submit(key, request);
    }

    /// Returns the latest accepted request generation.
    fn generation(&self) -> u64 {
        self.jobs.generation()
    }

    /// Polls one current-generation result.
    fn poll(&mut self) -> Option<JobResponse<TerrainLodKey, TerrainLodWindow, WindowError>> {
        self.jobs.poll()
    }
}

impl crate::scene::worker::SessionWorker for TerrainLodService {
    const LABEL: &'static str = "terrain lod";

    fn start(handles: crate::scene::worker::SessionHandles) -> std::io::Result<Self> {
        Self::builder().handles(handles).build()
    }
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
                Update,
                crate::scene::worker::start_session_worker::<TerrainLodService>,
            )
            .add_systems(
                PostUpdate,
                (
                    request_terrain_lod,
                    poll_terrain_lod,
                    stream_terrain_lod,
                    stream_object_lod,
                )
                    .chain()
                    .after(crate::scene::stream::SceneStreamSet),
            );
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

/// Prepared terrain LOD chunks with their asset counts.
struct PreparedLodChunks {
    /// Prepared chunks in requested node order.
    chunks: Vec<Arc<PreparedLodChunk>>,

    /// Prepared mesh and texture counts for the window trace.
    counts: LodWindowCounts,
}

/// Prepares one request's nodes, returning `None` when cancelled.
fn prepare_lod_chunks(
    assets: &AssetSource,
    cache: &mut LodChunkCache,
    request: &TerrainLodRequest,
    worldspace: FormId,
    cancel: &CancelToken,
) -> Option<PreparedLodChunks> {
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

    Some(PreparedLodChunks { chunks, counts })
}

/// Records prepared asset counts on the trace span and emits the completion log.
fn record_prepared_lod_window(
    span: &tracing::Span,
    worldspace: FormId,
    request: &TerrainLodRequest,
    chunks: &[Arc<PreparedLodChunk>],
    counts: &LodWindowCounts,
    blocks: &[Arc<PreparedObjectBlock>],
) {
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
    let Some(PreparedLodChunks { chunks, counts }) =
        prepare_lod_chunks(assets, cache, request, worldspace, cancel)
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
    models.trace_window_cache_metrics(assets, cache.metrics());
    record_prepared_lod_window(&span, worldspace, request, &chunks, &counts, &blocks);

    JobOutcome::Completed {
        value: TerrainLodWindow { chunks, blocks },
    }
}

#[cfg(test)]
mod tests;

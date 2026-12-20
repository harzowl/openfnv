#![deny(unsafe_code)]

//! Shared bounded model cache, transform placement and static collision extraction.
//!
//! Rendering and physics both consume NIF models through this crate so each
//! model is parsed once per shared cache and collision geometry does not depend
//! on the Bevy renderer.

pub mod actor;
mod appearance;
mod cache;
pub mod collision;
mod equipment;
mod focus;
mod placement;
pub mod transform;

pub use actor::{
    BoneRotation, SkinnedVertices, pose_hierarchy_locals, pose_part_nodes, rotate_posed_nodes,
    skin_mesh_positions, skin_mesh_positions_and_normals, skin_mesh_vertices,
};
pub use appearance::{
    actor_facegen_values, actor_hair_color, actor_mesh_visible, actor_render_parts,
    race_body_facegen_model,
};
pub use cache::{Model, ModelCache, ModelCacheMetrics};
pub use collision::shapes::{LocalColliders, LocalShape};
pub use collision::{
    ColliderShape, CollisionCache, CollisionCacheMetrics, CollisionChunkSnapshot,
    CollisionWindowSnapshot, StaticCollider, colliders_for_reference, colliders_from_placements,
    snapshot_colliders_in_window, static_colliders, static_colliders_around,
    static_colliders_around_cached, static_colliders_around_cancellable,
};
pub use equipment::{
    WornEquipment, actor_equipment, actor_equipment_parts, equipment_for_items,
    equipment_parts_for_items,
};
pub use focus::{ActorHeadFocus, actor_base_head_focus};
pub use openfnv_formats_nif::FurnitureMarker;
pub use placement::{
    ActorPartKind, BoneAttachment, ModelPlacement, RaceActorPart, actor_head_model,
    cell_reference_placements, hair_actor_part, race_actor_models, race_actor_parts,
    reference_placements,
};
pub use transform::{
    PlacedMesh, multiply, place_mesh, place_scene, place_scene_with_transform, placement_transform,
    pose_rotation, pose_transform, reference_transform,
};

/// Snapshot of a scene or collider chunk cache shared by trace reporting.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChunkCacheMetrics {
    /// Chunks currently retained.
    pub entries: usize,

    /// Configured maximum retained chunks.
    pub max_entries: usize,

    /// Chunk lookups served from the cache.
    pub hits: u64,

    /// Chunk lookups that built or extracted a chunk.
    pub misses: u64,

    /// Oldest chunks evicted to stay within the bound.
    pub evictions: u64,
}

impl From<CollisionCacheMetrics> for ChunkCacheMetrics {
    fn from(value: CollisionCacheMetrics) -> Self {
        Self {
            entries: value.entries,
            max_entries: value.max_entries,
            hits: value.hits,
            misses: value.misses,
            evictions: value.evictions,
        }
    }
}

/// Emits one trace event with chunk, asset and model cache residency counters.
pub fn trace_window_cache_metrics(
    assets: &openfnv_assets::AssetSource,
    models: &ModelCache,
    chunks: ChunkCacheMetrics,
) {
    let assets = assets.cache_metrics();
    let models = models.metrics();

    tracing::trace!(
        target: "openfnv_models",
        chunk_entries = chunks.entries,
        chunk_max_entries = chunks.max_entries,
        chunk_hits = chunks.hits,
        chunk_misses = chunks.misses,
        chunk_evictions = chunks.evictions,
        asset_entries = assets.entries,
        asset_bytes = assets.bytes,
        asset_max_entries = assets.max_entries,
        asset_max_bytes = assets.max_bytes,
        asset_hits = assets.hits,
        asset_misses = assets.misses,
        asset_evictions = assets.evictions,
        asset_coalesced = assets.coalesced,
        asset_missing = assets.missing,
        asset_read_errors = assets.read_errors,
        model_entries = models.entries,
        model_max_entries = models.max_entries,
        model_hits = models.hits,
        model_misses = models.misses,
        model_evictions = models.evictions,
        model_coalesced = models.coalesced,
        "cache residency"
    );
}

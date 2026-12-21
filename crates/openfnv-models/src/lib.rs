#![deny(unsafe_code)]

//! Shared bounded model cache, transform placement and static collision extraction.
//!
//! Rendering and physics both consume NIF models through this crate so each
//! model is parsed once per shared cache and collision geometry does not depend
//! on the Bevy renderer.

pub mod actor;
mod cache;
pub mod collision;
mod placement;
pub mod transform;

pub use actor::{BoneRotation, SkinnedVertices, pose_part_nodes};
pub use cache::{Model, ModelCache, ModelCacheMetrics};
pub use collision::shapes::{LocalCollider, LocalColliders, LocalShape};
pub use collision::{
    ColliderShape, CollisionCache, CollisionCacheMetrics, CollisionChunkSnapshot,
    CollisionWindowSnapshot, StaticCollider, WorldCollisionExt,
};
pub use placement::{
    ActorPartKind, BoneAttachment, ModelPlacement, RaceActorPart, RaceActorPartsExt,
    WorldPlacementExt,
};
pub use transform::PlacedMesh;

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

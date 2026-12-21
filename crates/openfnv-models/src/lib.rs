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

pub use actor::{BoneName, BoneRotation, SkinnedVertices, pose_part_nodes};
pub use cache::{CacheStats, CoalescedLoads, Model, ModelCache, ModelCacheMetrics};
pub use collision::shapes::{LocalCollider, LocalColliders, LocalShape};
pub use collision::{
    ColliderShape, CollisionCache, CollisionCacheMetrics, CollisionChunkSnapshot,
    CollisionWindowSnapshot, StaticCollider, WorldCollisionExt,
};
pub use placement::{
    ActorPartKind, ActorPartModel, BoneAttachment, ModelPlacement, PlacedModel, RaceActorPart,
    RaceActorPartsExt, WorldPlacementExt,
};
pub use transform::PlacedMesh;

/// Snapshot of a scene or collider chunk cache shared by trace reporting.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ChunkCacheMetrics {
    /// Shared cache bounds, residency and lookup counters.
    pub stats: CacheStats,
}

impl From<CollisionCacheMetrics> for ChunkCacheMetrics {
    fn from(value: CollisionCacheMetrics) -> Self {
        Self { stats: value.stats }
    }
}

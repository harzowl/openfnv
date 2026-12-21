//! Terrain LOD chunk records, entities and fade state.

use bevy::prelude::*;

use super::super::material::TerrainLodMaterial;
use super::super::tree::{LodNodeKey, TextureCorner};

/// Spawned entity handle for one terrain LOD chunk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct LodChunkEntity {
    /// Bevy entity handle.
    pub(super) entity: Entity,
}

impl LodChunkEntity {
    /// Wraps a spawned chunk entity handle.
    pub(super) const fn new(entity: Entity) -> Self {
        Self { entity }
    }

    /// Returns the Bevy entity handle.
    pub(super) const fn entity(self) -> Entity {
        self.entity
    }
}

/// Runtime visibility and parent-texture state for one spawned LOD chunk.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct LodChunkState {
    /// Whether the entity is currently visible.
    pub(super) visible: bool,

    /// Whether this material currently has parent texture handles bound.
    pub(super) parent_textures_active: bool,
}

impl LodChunkState {
    /// Records whether the chunk entity is visible.
    pub(super) fn set_visible(&mut self, visible: bool) {
        self.visible = visible;
    }

    /// Returns whether the chunk entity is visible.
    pub(super) const fn is_visible(self) -> bool {
        self.visible
    }

    /// Records whether parent texture handles are bound.
    pub(super) fn set_parent_textures_active(&mut self, active: bool) {
        self.parent_textures_active = active;
    }

    /// Returns whether parent texture handles are bound.
    pub(super) const fn parent_textures_active(self) -> bool {
        self.parent_textures_active
    }
}

/// Wall-clock start time of one chunk texture fade.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct FadeStartTime {
    /// Start time in seconds.
    pub(super) seconds: f32,
}

impl FadeStartTime {
    /// Captures the fade start time.
    pub(super) const fn new(seconds: f32) -> Self {
        Self { seconds }
    }

    /// Returns the elapsed seconds since the fade began.
    pub(super) fn elapsed(self, now: f32) -> f32 {
        (now - self.seconds).max(0.0)
    }
}

/// One spawned distant-land chunk and its asset handles.
pub(super) struct SpawnedLodChunk {
    /// Quadtree node represented by this entity.
    pub(super) node: LodNodeKey,

    /// Mesh entity.
    pub(super) entity: LodChunkEntity,

    /// Mesh asset handle.
    pub(super) mesh: Handle<Mesh>,

    /// Material asset handle.
    pub(super) material: Handle<TerrainLodMaterial>,

    /// Diffuse texture handle owned by this chunk.
    pub(super) diffuse: Option<Handle<Image>>,

    /// Normal texture handle owned by this chunk.
    pub(super) normal: Option<Handle<Image>>,

    /// Runtime visibility and parent-texture state.
    pub(super) state: LodChunkState,

    /// Active fade from this node's parent chunk, when one is running.
    pub(super) fade: Option<FadeState>,
}

/// One quarter's fade from its parent chunk's textures.
pub(super) struct FadeState {
    /// Wall-clock start time in seconds.
    pub(super) since: FadeStartTime,

    /// Corner of this quarter in its parent's texture.
    pub(super) offset: TextureCorner,

    /// Parent diffuse map sampled while the quarter fades in.
    pub(super) parent_diffuse: Option<Handle<Image>>,

    /// Parent normal map sampled while the quarter fades in.
    pub(super) parent_normal: Option<Handle<Image>>,
}

/// A hidden chunk waiting for budgeted entity/asset release.
pub(super) struct RetiredLodChunk {
    /// Entity to despawn.
    pub(super) entity: LodChunkEntity,

    /// Mesh asset to remove.
    pub(super) mesh: Handle<Mesh>,

    /// Material asset to remove.
    pub(super) material: Handle<TerrainLodMaterial>,

    /// Texture handles released after the fade linger time.
    pub(super) images: Vec<Handle<Image>>,
}

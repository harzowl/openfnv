//! Chunk parent entity handle for hiding scene chunks as one unit.

use bevy::prelude::Entity;

/// Parent entity used to hide one scene chunk as a unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ChunkRoot {
    /// Chunk parent entity handle.
    entity: Entity,
}

impl ChunkRoot {
    /// Wraps the chunk parent entity.
    #[must_use]
    pub(crate) const fn new(entity: Entity) -> Self {
        Self { entity }
    }

    /// Returns the chunk parent entity handle.
    #[must_use]
    pub(crate) const fn entity(self) -> Entity {
        self.entity
    }
}

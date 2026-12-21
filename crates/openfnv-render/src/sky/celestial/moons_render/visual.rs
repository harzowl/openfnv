//! Spawned moon visual owners and their entities, materials and readiness state.

use bevy::prelude::*;

use crate::sky::dome::billboard::SkyBillboardMaterial;

/// Spawned moon phase and shadow materials with shadow texture readiness.
pub(super) struct MoonMaterials {
    /// Material handles for the moon phase and shadow quads.
    pub(super) handles: MoonMaterialHandles,

    /// Whether the shared shadow texture decoded and bound successfully.
    pub(super) shadow_ready: MoonShadowReady,
}

/// Spawned entities for one moon.
pub(super) struct MoonEntities {
    /// Root entity carrying the orbital transform.
    pub(super) root: Entity,

    /// Moon phase quad entity.
    pub(super) moon: Entity,

    /// Shadow quad entity.
    pub(super) shadow: Entity,
}

impl MoonEntities {
    /// Builds the root, phase quad and shadow quad entity set.
    pub(super) const fn new(root: Entity, moon: Entity, shadow: Entity) -> Self {
        Self { root, moon, shadow }
    }

    /// Despawns the moon root and its child quads.
    pub(super) fn despawn(self, commands: &mut Commands) {
        commands.entity(self.root).despawn_children();
        commands.entity(self.root).despawn();
    }
}

/// Billboard material handles for one moon.
pub(super) struct MoonMaterialHandles {
    /// Material applied to the moon phase quad.
    pub(super) moon: Handle<SkyBillboardMaterial>,

    /// Material applied to the moon's shadow quad.
    ///
    /// Uses the shared shadow texture and is kept separate from the phase
    /// material because its opacity follows a different curve.
    pub(super) shadow: Handle<SkyBillboardMaterial>,
}

/// Whether the shared moon shadow texture decoded and is bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct MoonShadowReady {
    /// Readiness flag for the shared shadow texture.
    ready: bool,
}

impl MoonShadowReady {
    /// Builds the shadow texture readiness flag.
    pub(super) const fn new(ready: bool) -> Self {
        Self { ready }
    }

    /// Returns whether the shadow texture is bound.
    pub(super) const fn is_ready(self) -> bool {
        self.ready
    }

    /// Records whether the shadow texture bound successfully.
    pub(super) const fn set_ready(&mut self, ready: bool) {
        self.ready = ready;
    }
}

/// Spawned entities and materials for one moon.
pub(super) struct MoonVisual {
    /// Root, phase quad and shadow quad entities.
    pub(super) entities: MoonEntities,

    /// Phase texture path currently bound.
    pub(super) phase_texture: Option<&'static str>,

    /// Material handles and shared shadow texture readiness.
    pub(super) materials: MoonMaterials,
}

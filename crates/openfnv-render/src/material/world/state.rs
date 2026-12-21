//! Policy, specialization key and runtime fade state for world materials.

use bevy::pbr::StandardMaterial;
use bevy::prelude::*;
use bevy::render::render_resource::AsBindGroup;

use super::CoverageMode;
use crate::state::Compare;

/// Alpha blend and cutout behavior from the NIF material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WorldAlphaBehavior {
    /// Whether surviving fragments blend with their output alpha.
    pub(crate) blend: bool,

    /// Comparison used by the NIF alpha test, when enabled.
    pub(crate) alpha_test: Option<Compare>,
}

/// The NIF alpha behavior that determines pipeline state and shader branches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WorldAlphaPolicy {
    /// NIF alpha blend and cutout behavior.
    pub(crate) behavior: WorldAlphaBehavior,

    /// Coverage behavior allowed for this material by its NIF state.
    pub(crate) coverage: CoverageMode,
}

/// Inner material bind group data and effective alpha blending flag.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct WorldMaterialBinding {
    /// Key for the inner standard material's bind group and texture flags.
    pub(super) base: <StandardMaterial as AsBindGroup>::Data,

    /// Whether surviving fragments blend with their output alpha.
    pub(super) blend: bool,
}

/// Data carried by the material specialization key.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct WorldMaterialKey {
    /// Inner material binding and effective alpha blend flag.
    pub(super) binding: WorldMaterialBinding,

    /// Comparison used by the NIF alpha test, when enabled.
    pub(super) alpha_test: Option<Compare>,

    /// Coverage mode currently enabled by renderer settings.
    pub(super) coverage: CoverageMode,
}

/// Coverage policy and currently enabled coverage mode for one material.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Reflect)]
pub(super) struct CoverageSetting {
    /// Coverage behavior allowed for this material by its NIF state.
    pub(super) policy: CoverageMode,

    /// Coverage mode currently enabled by renderer settings.
    pub(super) active: CoverageMode,
}

impl CoverageSetting {
    /// Starts with coverage disabled and the given allowed policy.
    pub(super) const fn new(policy: CoverageMode) -> Self {
        Self {
            policy,
            active: CoverageMode::Off,
        }
    }

    /// Applies the renderer setting and returns whether the active mode changed.
    pub(super) fn set_enabled(&mut self, enabled: bool) -> bool {
        let active = if enabled {
            self.policy
        } else {
            CoverageMode::Off
        };

        if self.active == active {
            return false;
        }

        self.active = active;

        true
    }

    /// Returns the currently enabled coverage mode.
    pub(super) const fn active(self) -> CoverageMode {
        self.active
    }

    /// Returns whether transparency multisampling coverage is active.
    pub(super) const fn uses_coverage(self) -> bool {
        !matches!(self.active, CoverageMode::Off)
    }
}

/// Base alpha and per-node handover fade levels for one material.
#[derive(Clone, Copy, Debug, Reflect)]
pub(super) struct AlphaFadeLevels {
    /// Cached display-space alpha from the base colour, before fade scaling.
    base_alpha: f32,

    /// Per-node fade multiplier applied to the material alpha.
    pub(super) fade_alpha: f32,

    /// Per-chunk handover fade multiplier applied to the material alpha.
    pub(super) chunk_fade_alpha: f32,
}

impl AlphaFadeLevels {
    /// Starts with the base colour alpha and no fade multipliers applied.
    pub(super) const fn new(base_alpha: f32) -> Self {
        Self {
            base_alpha,
            fade_alpha: 1.0,
            chunk_fade_alpha: 1.0,
        }
    }

    /// Replaces the cached base colour alpha.
    pub(super) fn set_base(&mut self, alpha: f32) {
        self.base_alpha = alpha;
    }

    /// Updates the node fade multiplier and returns whether it changed.
    pub(super) fn set_fade(&mut self, alpha: f32) -> bool {
        let alpha = alpha.clamp(0.0, 1.0);

        if (self.fade_alpha - alpha).abs() <= f32::EPSILON {
            return false;
        }

        self.fade_alpha = alpha;

        true
    }

    /// Updates the chunk handover fade multiplier and returns whether it changed.
    pub(super) fn set_chunk_fade(&mut self, alpha: f32) -> bool {
        let alpha = alpha.clamp(0.0, 1.0);

        if (self.chunk_fade_alpha - alpha).abs() <= f32::EPSILON {
            return false;
        }

        self.chunk_fade_alpha = alpha;

        true
    }

    /// Returns the combined base and fade alpha multiplier.
    pub(super) fn combined(self) -> f32 {
        self.base_alpha * self.fade_alpha * self.chunk_fade_alpha
    }

    /// Returns whether either runtime fade multiplier reduces the alpha.
    pub(super) fn fades(self) -> bool {
        self.fade_alpha < 1.0 || self.chunk_fade_alpha < 1.0
    }
}

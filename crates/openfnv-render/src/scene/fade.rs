//! Retail `BSFadeNode` draw distances and visibility fades for scene models.

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use openfnv_core::Position;
use openfnv_data::CellGrid;
use openfnv_settings::Lod;

use crate::SessionHost;
use crate::material::world::WorldMaterial;
use crate::render::eye_position;
use crate::settings::RenderSettings;

/// Bound radius below which `BSFadeNode` snaps between visible and hidden.
const SNAP_RADIUS: f32 = 600.0;

/// Margin subtracted from half the loaded cell window in a model's range cap.
const LOADED_AREA_MARGIN: f32 = 2048.0;

/// Largest change to a fading node's alpha in one frame.
const MAX_FADE_STEP: f32 = 0.1;

/// Scale used when a model has a non-positive fade multiplier.
const UNSCALED_DISTANCE: f32 = 0.2;

/// Seconds for a building or object chunk/block to fade in on handover.
pub(crate) const HANDOVER_FADE_IN_SECONDS: f32 = 0.35;

/// Seconds for a building or object chunk/block to fade out on handover.
pub(crate) const HANDOVER_FADE_OUT_SECONDS: f32 = 0.5;

/// Quantized alpha steps written to materials so fading does not rewrite every frame.
const MATERIAL_ALPHA_STEPS: f32 = 32.0;

/// Linear timed alpha transition shared by chunk, block and imposter handovers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct AlphaFade {
    /// Normalized opacity written to the material alpha, in `0..=1`.
    alpha: f32,

    /// Target alpha in `0..=1`.
    target: f32,

    /// Whether an alpha change is still in progress.
    active: bool,

    /// Quantized step last handed to materials.
    written_step: u8,
}

impl AlphaFade {
    /// Starts completely hidden and idle.
    #[must_use]
    pub(crate) const fn hidden() -> Self {
        Self {
            alpha: 0.0,
            target: 0.0,
            active: false,
            written_step: 0,
        }
    }

    /// Starts fully opaque and idle.
    #[cfg(test)]
    #[must_use]
    pub(crate) const fn opaque() -> Self {
        Self {
            alpha: 1.0,
            target: 1.0,
            active: false,
            written_step: MATERIAL_ALPHA_STEPS as u8,
        }
    }

    /// Returns a quantized material alpha when it differs from the last write.
    pub(crate) fn take_material_alpha(&mut self) -> Option<f32> {
        let step = (self.alpha * MATERIAL_ALPHA_STEPS).round() as u8;

        if step == self.written_step {
            return None;
        }

        self.written_step = step;

        Some(f32::from(step) / MATERIAL_ALPHA_STEPS)
    }

    /// Returns normalized opacity in `0..=1`.
    #[must_use]
    pub(crate) const fn alpha(self) -> f32 {
        self.alpha
    }

    /// Returns whether a transition is still running.
    #[must_use]
    pub(crate) const fn is_active(self) -> bool {
        self.active
    }

    /// Returns whether a fade-out has reached zero.
    #[must_use]
    pub(crate) const fn is_hidden(self) -> bool {
        self.alpha <= f32::EPSILON && !self.active
    }

    /// Changes the target when it differs from the current target.
    pub(crate) fn set_target(&mut self, target: f32) {
        let target = target.clamp(0.0, 1.0);

        if (self.target - target).abs() <= f32::EPSILON {
            return;
        }

        self.target = target;
        self.active = (self.alpha - target).abs() > f32::EPSILON;
    }

    /// Advances the transition and returns whether alpha changed.
    pub(crate) fn advance(&mut self, delta_seconds: f32) -> bool {
        if !self.active {
            return false;
        }

        let delta = delta_seconds.max(0.0);

        if delta <= 0.0 {
            return false;
        }

        let before = self.alpha;
        let seconds = if self.target > self.alpha {
            HANDOVER_FADE_IN_SECONDS
        } else {
            HANDOVER_FADE_OUT_SECONDS
        };
        let step = delta / seconds;

        if self.target > self.alpha {
            self.alpha = (self.alpha + step).min(self.target);
        } else {
            self.alpha = (self.alpha - step).max(self.target);
        }

        if (self.alpha - self.target).abs() <= f32::EPSILON {
            self.alpha = self.target;
            self.active = false;
        }

        (self.alpha - before).abs() > f32::EPSILON
    }
}

/// One model's world position and local bound radius for fade calculation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ModelFade {
    /// Model placement origin in game units.
    pub(crate) center: Position,

    /// Model-local world-bound radius, not including reference scale.
    pub(crate) radius: f32,
}

/// Per-entity `BSFadeNode` fade state.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(crate) struct SceneFade {
    /// Model placement origin in game units.
    pub(crate) center: Position,

    /// Model-local world-bound radius.
    pub(crate) radius: f32,

    /// Category fade multiplier (`fLODFadeOutMultObjects` and siblings).
    pub(crate) multiplier: f32,

    /// Current fade alpha in `0..=1`.
    pub(crate) current: f32,

    /// Whether the node has reached full fade-in.
    pub(crate) faded_in: bool,

    /// Whether the node has received its first visibility update.
    pub(crate) initialized: bool,

    /// Alpha last written to the entity's material.
    pub(crate) applied_alpha: f32,

    /// Visibility last written to the entity.
    pub(crate) visible: bool,
}

impl SceneFade {
    /// Starts a fade node unhidden only after its first visibility test.
    ///
    /// The first update snaps directly to visible or hidden like a newly seen
    /// retail `BSFadeNode`; only later distance changes fade over time.
    #[must_use]
    pub(crate) fn new(model: ModelFade, multiplier: f32) -> Self {
        Self {
            center: model.center,
            radius: model.radius,
            multiplier,
            current: 0.0,
            faded_in: false,
            initialized: false,
            applied_alpha: 1.0,
            visible: false,
        }
    }
}

/// Near and far fade distances for one scene model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FadeRange {
    /// Distance where the model starts fading out.
    pub(crate) near: f32,

    /// Distance where the model becomes fully hidden.
    pub(crate) far: f32,
}

impl FadeRange {
    /// Builds a fade distance range.
    #[must_use]
    pub(crate) const fn new(near: f32, far: f32) -> Self {
        Self { near, far }
    }

    /// Computes the retail fade distances for a model bound radius.
    pub(crate) fn from_radius(radius: f32, grid_size: i32, lod: &Lod) -> Self {
        let loaded_half = grid_size as f32 * CellGrid::world_size().value() * 0.5;
        let limit = loaded_half - (radius + LOADED_AREA_MARGIN);
        let scaled = radius * lod.bound_radius_multiplier;
        let range = if radius != 0.0 && scaled < limit {
            scaled
        } else {
            limit
        };
        let mut near = range * lod.fade_out_percent;
        let mut far = range;

        if near < lod.minimum_near_distance {
            near = lod.minimum_near_distance;

            if far < lod.minimum_near_distance * 2.0 {
                far = lod.minimum_near_distance * 2.0;
            }
        }

        Self::new(
            near * lod.fade_distance_multiplier,
            far * lod.fade_distance_multiplier,
        )
    }
}

/// Returns the target fade alpha from 1 at the near distance to 0 at the far.
pub(crate) fn target_fade(
    center: Position,
    radius: f32,
    multiplier: f32,
    camera: Position,
    grid_size: i32,
    lod: &Lod,
) -> f32 {
    let range = FadeRange::from_radius(radius, grid_size, lod);
    let dx = center.x - camera.x;
    let dy = center.y - camera.y;
    let dz = center.z - camera.z;
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    let scaled = if multiplier > 0.0 {
        distance / multiplier
    } else {
        distance * UNSCALED_DISTANCE
    };

    if scaled <= range.near {
        return 1.0;
    }

    if scaled >= range.far {
        return 0.0;
    }

    1.0 - (scaled - range.near) / (range.far - range.near)
}

/// Returns whether a snapped fade node is visible with threshold hysteresis.
fn snaps_visible(target: f32, faded_in: bool, lod: &Lod) -> bool {
    target > lod.fade_in_threshold || (faded_in && target > lod.fade_out_threshold)
}

/// Writes one snapped visibility into a fade node.
fn snap_fade(fade: &mut SceneFade, visible: bool) {
    fade.current = if visible { 1.0 } else { 0.0 };
    fade.faded_in = visible;
}

impl SceneFade {
    /// Advances this node's fade state for a frame delta.
    pub(crate) fn advance(
        &mut self,
        camera: Position,
        grid_size: i32,
        lod: &Lod,
        delta_seconds: f32,
    ) {
        let target = target_fade(
            self.center,
            self.radius,
            self.multiplier,
            camera,
            grid_size,
            lod,
        );

        if !self.initialized {
            self.initialized = true;
            snap_fade(self, snaps_visible(target, self.faded_in, lod));

            return;
        }

        if self.radius < SNAP_RADIUS {
            snap_fade(self, snaps_visible(target, self.faded_in, lod));

            return;
        }

        let fade_in = delta_seconds.max(0.0) / lod.fade_in_seconds.max(f32::EPSILON);
        let fade_out = delta_seconds.max(0.0) / lod.fade_out_seconds.max(f32::EPSILON);
        let partial = self.current > 0.0 && self.current < 1.0;

        if target > lod.fade_in_threshold && (!self.faded_in || partial) {
            self.current = (self.current + fade_in.min(MAX_FADE_STEP)).min(1.0);

            if self.current >= 1.0 {
                self.faded_in = true;
            }
        } else if target < lod.fade_out_threshold && (self.faded_in || partial) {
            self.current = (self.current - fade_out.min(MAX_FADE_STEP)).max(0.0);

            if self.current <= 0.0 {
                self.faded_in = false;
            }
        }
    }
}

/// Components read and updated by scene fade processing.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct SceneFadeComponents {
    /// Per-entity fade state and applied alpha tracking.
    fade: &'static mut SceneFade,

    /// Entity visibility mirroring the current fade alpha.
    visibility: &'static mut Visibility,

    /// World material whose alpha follows the fade.
    material: &'static MeshMaterial3d<WorldMaterial>,
}

/// Updates scene model visibility and fade alpha from the camera pose.
pub(crate) fn update_scene_fades(
    host: Option<Res<SessionHost>>,
    settings: Option<Res<RenderSettings>>,
    time: Res<Time>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut fades: Query<SceneFadeComponents>,
) {
    let (Some(host), Some(settings)) = (host, settings) else {
        return;
    };
    let Some(pose) = host.pose() else {
        return;
    };
    let camera = eye_position(&pose);
    let grid_size = settings.cell_radius() * 2 + 1;
    let lod = settings.lod();
    let delta = time.delta_secs();

    for mut item in &mut fades {
        item.fade.advance(camera, grid_size, lod, delta);

        if (item.fade.current - item.fade.applied_alpha).abs() > f32::EPSILON {
            if let Some(mut asset) = materials.get_mut(item.material.0.id()) {
                asset.set_fade_alpha(item.fade.current);
            }

            item.fade.applied_alpha = item.fade.current;
        }

        let visible = item.fade.current > 0.0;

        if visible != item.fade.visible {
            *item.visibility = fade_visibility(visible);
            item.fade.visible = visible;
        }
    }
}

/// Maps fade visibility to the child component value.
///
/// Visible fade children must stay `Inherited` so hiding their chunk root also
/// hides them; `Visibility::Visible` would bypass the root and leave retired
/// chunks' statics drawn while their replacement loads.
pub(crate) fn fade_visibility(visible: bool) -> Visibility {
    if visible {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

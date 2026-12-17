//! Retail `BSFadeNode` draw distances and visibility fades for scene models.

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

    /// Alpha last written to the entity's material.
    pub(crate) applied_alpha: f32,

    /// Visibility last written to the entity.
    pub(crate) visible: bool,
}

impl SceneFade {
    /// Starts a fade node unhidden only after its first visibility test.
    #[must_use]
    pub(crate) fn new(model: ModelFade, multiplier: f32) -> Self {
        Self {
            center: model.center,
            radius: model.radius,
            multiplier,
            current: 0.0,
            faded_in: false,
            applied_alpha: 1.0,
            visible: false,
        }
    }
}

/// Computes the retail near and far fade distances for a model bound radius.
pub(crate) fn fade_range(radius: f32, grid_size: i32, lod: &Lod) -> (f32, f32) {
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

    (
        near * lod.fade_distance_multiplier,
        far * lod.fade_distance_multiplier,
    )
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
    let (near, far) = fade_range(radius, grid_size, lod);
    let dx = center.x - camera.x;
    let dy = center.y - camera.y;
    let dz = center.z - camera.z;
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    let scaled = if multiplier > 0.0 {
        distance / multiplier
    } else {
        distance * UNSCALED_DISTANCE
    };

    if scaled <= near {
        return 1.0;
    }

    if scaled >= far {
        return 0.0;
    }

    1.0 - (scaled - near) / (far - near)
}

/// Advances one node's fade state for a frame delta.
pub(crate) fn advance_fade(
    fade: &mut SceneFade,
    camera: Position,
    grid_size: i32,
    lod: &Lod,
    delta_seconds: f32,
) {
    let target = target_fade(
        fade.center,
        fade.radius,
        fade.multiplier,
        camera,
        grid_size,
        lod,
    );

    if fade.radius < SNAP_RADIUS {
        let visible =
            target > lod.fade_in_threshold || (fade.faded_in && target > lod.fade_out_threshold);
        fade.current = if visible { 1.0 } else { 0.0 };
        fade.faded_in = visible;

        return;
    }

    let fade_in = delta_seconds.max(0.0) / lod.fade_in_seconds.max(f32::EPSILON);
    let fade_out = delta_seconds.max(0.0) / lod.fade_out_seconds.max(f32::EPSILON);
    let partial = fade.current > 0.0 && fade.current < 1.0;

    if target > lod.fade_in_threshold && (!fade.faded_in || partial) {
        fade.current = (fade.current + fade_in.min(MAX_FADE_STEP)).min(1.0);

        if fade.current >= 1.0 {
            fade.faded_in = true;
        }
    } else if target < lod.fade_out_threshold && (fade.faded_in || partial) {
        fade.current = (fade.current - fade_out.min(MAX_FADE_STEP)).max(0.0);

        if fade.current <= 0.0 {
            fade.faded_in = false;
        }
    }
}

/// Updates scene model visibility and fade alpha from the camera pose.
pub(crate) fn update_scene_fades(
    host: Option<Res<SessionHost>>,
    settings: Option<Res<RenderSettings>>,
    time: Res<Time>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut fades: Query<(
        &mut SceneFade,
        &mut Visibility,
        &MeshMaterial3d<WorldMaterial>,
    )>,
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

    for (mut fade, mut visibility, material) in &mut fades {
        advance_fade(&mut fade, camera, grid_size, lod, delta);

        if (fade.current - fade.applied_alpha).abs() > f32::EPSILON {
            if let Some(mut asset) = materials.get_mut(material.0.id()) {
                asset.set_fade_alpha(fade.current);
            }

            fade.applied_alpha = fade.current;
        }

        let visible = fade.current > 0.0;

        if visible != fade.visible {
            *visibility = if visible {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
            fade.visible = visible;
        }
    }
}

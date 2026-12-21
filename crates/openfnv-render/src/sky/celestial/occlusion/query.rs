//! Main-world sun occlusion query state and geometry.

use std::sync::{Arc, Mutex};

use bevy::prelude::*;

use super::SUN_QUERY_SCALE_DIVISOR;
use super::SUN_QUERY_SLOT;
use super::tracker::SunOcclusionTracker;
use crate::scene::assets::to_bevy;
use crate::sky::SkyLook;
use crate::sky::dome::SKY_RADIUS;

/// Main-world tracker for issued and completed sun occlusion queries.
#[derive(Resource)]
pub(crate) struct SunOcclusionState {
    /// Retail-style per-slot query state and accumulated occlusion fraction.
    tracker: SunOcclusionTracker,

    /// World transform for the next query, consumed during extraction.
    request: Option<Mat4>,

    /// Pixel count written back by the render world.
    pub(super) completed: Arc<Mutex<Option<u32>>>,
}

impl Default for SunOcclusionState {
    fn default() -> Self {
        Self {
            tracker: SunOcclusionTracker::new(),
            request: None,
            completed: Arc::new(Mutex::new(None)),
        }
    }
}

impl SunOcclusionState {
    /// Returns the last settled occlusion fraction, where one is fully occluded.
    #[must_use]
    pub(crate) fn visibility(&self) -> f32 {
        self.tracker.visibility()
    }

    /// Polls completed results, aggregates settled slots, and issues one query.
    pub(crate) fn update_frame(&mut self, query: Option<Mat4>) {
        let completed = self.completed.lock().ok().and_then(|mut slot| slot.take());
        self.tracker.update_queries(completed);

        if let Some(matrix) = query
            && self.tracker.issue(SUN_QUERY_SLOT)
        {
            self.request = Some(matrix);
        }
    }

    /// Takes the world transform waiting for extraction.
    pub(super) fn take_request(&mut self) -> Option<Mat4> {
        self.request.take()
    }
}

impl SkyLook {
    /// Builds the camera-facing query quad transform at the sun billboard.
    ///
    /// The visible sun base billboard uses a unit quad scaled by the retail base
    /// size converted to the sky radius; the query divides that local scale by 25.
    #[must_use]
    pub(crate) fn sun_query_matrix(&self, camera: &Transform) -> Option<Mat4> {
        if self.interior {
            return None;
        }

        let raw = to_bevy(self.sun_look.billboard);
        let distance = raw.length();

        if distance <= f32::EPSILON {
            return None;
        }

        let scale = SKY_RADIUS / distance;
        let half = self.sun_look.base_size * scale / SUN_QUERY_SCALE_DIVISOR;

        if !half.is_finite() || half <= 0.0 {
            return None;
        }

        Some(Mat4::from_scale_rotation_translation(
            Vec3::splat(half),
            camera.rotation,
            camera.translation + raw * scale,
        ))
    }
}

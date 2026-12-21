//! Retail GPU sun occlusion query and its three-slot result accumulator.
//!
//! The reference renderer scales the sun base geometry by `1 / 25`, draws it
//! through the active camera as an occlusion-query pass against the scene
//! depth buffer, and counts the samples that pass the depth test. One up to 1500-pixel count maps
//! to `1 - count / 1500`; zero or fewer than ten covered pixels count as full
//! occlusion. A query issued by one frame is polled by later frames, with the
//! three result slots aggregated until every pending slot settles.

mod gpu;
mod query;
mod tracker;

pub(crate) use query::SunOcclusionState;

use std::sync::{Arc, Mutex};

use bevy::core_pipeline::schedule::{Core3d, Core3dSystems};
use bevy::prelude::*;
use bevy::render::{ExtractSchedule, Render, RenderApp, RenderStartup, RenderSystems};

/// Retail divisor applied to the sun base geometry scale for occlusion tests.
const SUN_QUERY_SCALE_DIVISOR: f32 = 25.0;

/// Retail upper bound on the sun occlusion query pixel count.
const SUN_QUERY_PIXEL_CAP: u32 = 1500;

/// Visible pixel counts below this threshold count as full occlusion.
const SUN_QUERY_MIN_VISIBLE_PIXELS: u32 = 10;

/// Retail query slot used by the main world pass.
const SUN_QUERY_SLOT: usize = 1;

/// Size of the `mat4x4<f32>` query uniform in bytes.
const UNIFORM_SIZE: u64 = 64;

/// Size of the resolved occlusion query result and its readback in bytes.
const COUNTER_SIZE: u64 = 8;

/// Sentinel pixel count used when query execution fails.
const FAILED_QUERY_PIXEL_COUNT: u32 = u32::MAX;

/// Share of the GPU readback between the render world and the main world.
#[derive(Resource, Clone)]
pub(super) struct SunOcclusionResultSlot {
    /// Pixel count written back by the GPU callback.
    slot: Arc<Mutex<Option<u32>>>,
}

impl SunOcclusionResultSlot {
    /// Creates an empty result slot awaiting the first readback.
    fn new() -> Self {
        Self {
            slot: Arc::new(Mutex::new(None)),
        }
    }

    /// Returns another handle to the same shared result slot.
    fn shared(&self) -> Self {
        Self {
            slot: Arc::clone(&self.slot),
        }
    }

    /// Takes the completed pixel count, if the GPU callback published one.
    fn take(&self) -> Option<u32> {
        self.slot.lock().ok().and_then(|mut slot| slot.take())
    }

    /// Publishes a completed pixel count to the main world.
    fn publish(&self, count: u32) {
        if let Ok(mut slot) = self.slot.lock() {
            *slot = Some(count);
        }
    }
}

/// Registers the sun query main-world state and render-world pass.
pub(crate) struct SunOcclusionPlugin;

impl Plugin for SunOcclusionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SunOcclusionState>();

        let result = app.world().resource::<SunOcclusionState>().result.shared();
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app.insert_resource(result);
        render_app.add_systems(RenderStartup, gpu::init_sun_occlusion_gpu);
        render_app.add_systems(
            ExtractSchedule,
            gpu::extract_sun_occlusion.ambiguous_with_all(),
        );
        render_app.add_systems(
            Core3d,
            gpu::render_sun_occlusion_query.in_set(Core3dSystems::EarlyPostProcess),
        );
        render_app.add_systems(
            Render,
            gpu::map_sun_occlusion_readback.in_set(RenderSystems::Cleanup),
        );
    }
}

#[cfg(test)]
mod tests;

//! Dispatch of one queued LOD request.

use bevy::prelude::*;

use super::LodRequest;
use super::surface;
use crate::cell::load::terrain_lod::SpawnResources;

/// Spawns one queued request.
pub(super) fn spawn(
    commands: &mut Commands,
    resources: SpawnResources<'_, '_>,
    request: LodRequest,
) -> bool {
    surface::spawn_lod(commands, resources, request.fade_in, request)
}

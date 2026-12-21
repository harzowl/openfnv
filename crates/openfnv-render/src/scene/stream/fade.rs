//! Full-detail chunk handover fades over the object LOD underlay.

use bevy::prelude::*;

use super::{ChunkStream, SpawnedChunk, SpawnedMaterial};
use crate::material::world::WorldMaterial;

impl ChunkStream {
    /// Advances building/object fades and retires finished fading chunks.
    pub(crate) fn update_fades(
        &mut self,
        commands: &mut Commands,
        delta_seconds: f32,
        materials: &mut Assets<WorldMaterial>,
    ) {
        for chunk in self.current.values_mut() {
            if chunk.fade.is_active() {
                chunk.fade.advance(delta_seconds);
            }

            if let Some(alpha) = chunk.fade.take_material_alpha() {
                apply_chunk_fade(chunk, alpha, materials);
            }
        }

        let fading = std::mem::take(&mut self.fading);

        for mut chunk in fading {
            chunk.fade.advance(delta_seconds);

            if let Some(alpha) = chunk.fade.take_material_alpha() {
                apply_chunk_fade(&chunk, alpha, materials);
            }

            if chunk.fade.is_hidden() {
                commands
                    .entity(chunk.root.entity())
                    .insert(Visibility::Hidden);
                self.retiring.push(chunk);
            } else {
                self.fading.push(chunk);
            }
        }
    }
}

/// Starts a leaving chunk's fade-out over the object LOD underlay.
pub(super) fn start_fade_out(mut chunk: SpawnedChunk, fading: &mut Vec<SpawnedChunk>) {
    chunk.fade.set_target(0.0);
    fading.push(chunk);
}

/// Writes one chunk's handover alpha into its world materials.
fn apply_chunk_fade(chunk: &SpawnedChunk, alpha: f32, materials: &mut Assets<WorldMaterial>) {
    for material in &chunk.materials {
        if let SpawnedMaterial::World { handle } = material
            && let Some(mut asset) = materials.get_mut(handle.id())
        {
            asset.set_chunk_fade_alpha(alpha);
        }
    }
}

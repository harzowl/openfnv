//! Per-frame handover fades for distant-object blocks.

use bevy::prelude::*;

use super::ObjectLodStream;
use crate::material::world::WorldMaterial;
use crate::scene::fade::AlphaFade;

impl ObjectLodStream {
    /// Advances fading current and retiring block materials.
    pub(super) fn update_fades(
        &mut self,
        delta_seconds: f32,
        materials: &mut Assets<WorldMaterial>,
    ) {
        for block in self.current.values_mut() {
            advance_block_fade(
                &mut block.record.fade,
                &block.record.materials,
                delta_seconds,
                materials,
            );
        }

        for block in &mut self.retiring {
            advance_block_fade(
                &mut block.record.fade,
                &block.record.materials,
                delta_seconds,
                materials,
            );
        }
    }

    /// Returns a current block's fade alpha for tests.
    #[cfg(test)]
    pub(crate) fn block_fade_alpha(&self, key: super::ObjectBlockKey) -> Option<f32> {
        self.current
            .get(&key)
            .map(|block| block.record.fade.alpha())
    }

    /// Returns the number of blocks waiting to be released for tests.
    #[cfg(test)]
    pub(crate) fn retiring_len(&self) -> usize {
        self.retiring.len()
    }
}

/// Advances one block's fade and writes its material alphas when changed.
fn advance_block_fade(
    fade: &mut AlphaFade,
    material_handles: &[Handle<WorldMaterial>],
    delta_seconds: f32,
    materials: &mut Assets<WorldMaterial>,
) {
    if fade.is_active() {
        fade.advance(delta_seconds);
    }

    let Some(alpha) = fade.take_material_alpha() else {
        return;
    };

    for handle in material_handles {
        if let Some(mut asset) = materials.get_mut(handle.id()) {
            asset.set_fade_alpha(alpha);
        }
    }
}

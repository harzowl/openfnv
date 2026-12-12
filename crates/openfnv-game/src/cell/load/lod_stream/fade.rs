//! LOD object crossfades.

use bevy::prelude::*;

use super::super::lod;

/// Runs the LOD crossfade once replacements are ready.
pub(crate) fn fade_lod(
    mut commands: Commands,
    time: Res<Time>,
    mut transition: ResMut<lod::LodTransition>,
    pending: Res<lod::LodPending>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut chunks: Query<(Entity, &mut lod::LodFade, &MeshMaterial3d<StandardMaterial>)>,
) {
    let delta = time.delta_secs();

    if !start_transition(&mut transition, &pending, &mut chunks, delta) {
        return;
    }

    transition.progress = (transition.progress + delta / lod::LOD_FADE_SECONDS).min(1.0);
    apply_fade(
        &mut commands,
        transition.progress,
        &mut chunks,
        &mut materials,
    );

    if transition.progress >= 1.0 {
        for entity in std::mem::take(&mut transition.deferred) {
            if let Ok((_, mut fade, _)) = chunks.get_mut(entity) {
                fade.state = lod::LodFadeState::Leaving;
            }
        }

        transition.active = false;
    }
}

/// Starts the next crossfade when replacements are ready or the wait is over.
fn start_transition(
    transition: &mut lod::LodTransition,
    pending: &lod::LodPending,
    chunks: &mut Query<(Entity, &mut lod::LodFade, &MeshMaterial3d<StandardMaterial>)>,
    delta: f32,
) -> bool {
    if transition.active {
        return true;
    }

    let waiting = chunks
        .iter_mut()
        .any(|(_, fade, _)| fade.state != lod::LodFadeState::Active);

    if !waiting {
        transition.waited = 0.0;

        return false;
    }

    transition.waited += delta;

    if !pending.is_empty() && transition.waited < lod::LOD_FADE_WAIT {
        return false;
    }

    transition.active = true;
    transition.progress = 0.0;
    transition.waited = 0.0;

    for (_, mut fade, _) in chunks.iter_mut() {
        if fade.state != lod::LodFadeState::Active {
            fade.participating = true;
        }
    }

    true
}

/// Advances every chunk's material alpha for one crossfade progress.
fn apply_fade(
    commands: &mut Commands,
    progress: f32,
    chunks: &mut Query<(Entity, &mut lod::LodFade, &MeshMaterial3d<StandardMaterial>)>,
    materials: &mut Assets<StandardMaterial>,
) {
    for (entity, mut fade, material) in chunks.iter_mut() {
        if fade.state == lod::LodFadeState::Active || !fade.participating {
            continue;
        }

        let alpha = fade.original_alpha * fade_alpha(fade.state, progress);

        if let Some(mut asset) = materials.get_mut(&material.0) {
            asset.alpha_mode = AlphaMode::Blend;
            asset.base_color.set_alpha(alpha);
        }

        if progress < 1.0 {
            continue;
        }

        restore_material(
            materials,
            &material.0,
            fade.original_mode,
            fade.original_alpha,
        );

        match fade.state {
            lod::LodFadeState::Leaving => commands.entity(entity).despawn(),
            lod::LodFadeState::Entering => {
                fade.state = lod::LodFadeState::Active;
                fade.participating = false;
            }
            lod::LodFadeState::Active => {}
        }
    }
}

/// Restores one chunk material's original alpha settings.
fn restore_material(
    materials: &mut Assets<StandardMaterial>,
    handle: &Handle<StandardMaterial>,
    mode: AlphaMode,
    alpha: f32,
) {
    if let Some(mut material) = materials.get_mut(handle) {
        material.alpha_mode = mode;
        material.base_color.set_alpha(alpha);
    }
}

/// The material alpha one fade state uses at a crossfade progress.
fn fade_alpha(state: lod::LodFadeState, progress: f32) -> f32 {
    match state {
        lod::LodFadeState::Active => 1.0,
        lod::LodFadeState::Entering => progress,
        lod::LodFadeState::Leaving => 1.0 - progress,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entering_and_leaving_alpha_covers_every_pixel() {
        for progress in [0.0, 0.03, 0.25, 0.5, 0.75, 0.97, 1.0] {
            let entering = fade_alpha(lod::LodFadeState::Entering, progress);
            let leaving = fade_alpha(lod::LodFadeState::Leaving, progress);

            assert!(
                (entering + leaving - 1.0).abs() < 0.001,
                "progress {progress}"
            );
        }
    }
}

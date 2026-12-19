//! Publishes skeleton-derived speaker head bounds for the dialogue camera.

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{FormId, Position};
use openfnv_game::{DialogueFocusTarget, Session};
use openfnv_models::ModelCache;

use crate::{GameAssets, SessionHost};

/// Computes one speaker reference's world head bound from its skeleton and head mesh.
pub(crate) fn focus_target_for_speaker(
    session: &Session,
    assets: &AssetSource,
    cache: &ModelCache,
    speaker: FormId,
) -> Option<DialogueFocusTarget> {
    let (focus, scale) = session.with_world(|world| {
        let base = world.reference_base(speaker)?;
        let scale = world.reference_base_scale(speaker).unwrap_or(1.0);
        let focus = openfnv_models::actor_base_head_focus(world, cache, assets, base)?;

        Some((focus, scale))
    })?;
    let transform = session.actor_world_transform(speaker)?;
    let rotated = transform
        .rotation
        .matrix()
        .apply_position(focus.center.scaled(scale));
    let center = Position::new(
        transform.position.x + rotated.x,
        transform.position.y + rotated.y,
        transform.position.z + rotated.z,
    );

    Some(DialogueFocusTarget {
        speaker,
        center,
        radius: focus.radius * scale,
    })
}

/// Updates the session's dialogue focus target from the active speaker.
pub(crate) fn update(mut host: Option<ResMut<SessionHost>>, assets: Option<Res<GameAssets>>) {
    let Some(host) = host.as_deref_mut() else {
        return;
    };
    let Some(session) = host.session.as_mut() else {
        return;
    };
    let target = session.dialogue_focus_speaker().and_then(|speaker| {
        let assets = assets.as_deref()?;
        let cache = assets.model_cache_handle();

        focus_target_for_speaker(session, &assets.source, &cache, speaker)
    });

    session.set_dialogue_focus_target(target);
}

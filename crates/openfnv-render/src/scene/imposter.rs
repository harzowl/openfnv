//! Region-controlled visibility for imposter reference meshes.

use bevy::prelude::*;
use openfnv_core::FormId;

use crate::SessionHost;
use crate::material::world::WorldMaterial;
use crate::scene::fade::{AlphaFade, fade_visibility};

/// One spawned mesh whose visibility follows its imposter reference's region.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(crate) struct SceneImposter {
    /// FormID of the imposter reference that owns the mesh.
    reference: FormId,

    /// Short handover fade between hidden and region active.
    fade: AlphaFade,

    /// Visibility last written to the child entity.
    visible: bool,
}

impl SceneImposter {
    /// Starts hidden until the first active-region update.
    #[must_use]
    pub(crate) const fn new(reference: FormId) -> Self {
        Self {
            reference,
            fade: AlphaFade::hidden(),
            visible: false,
        }
    }
}

/// Fades imposter meshes while their reference is in an active region.
pub(crate) fn update_scene_imposters(
    host: Option<Res<SessionHost>>,
    time: Res<Time>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut imposters: Query<(
        &mut SceneImposter,
        &mut Visibility,
        Option<&MeshMaterial3d<WorldMaterial>>,
    )>,
) {
    let session = host.as_ref().and_then(|host| host.session.as_ref());
    let delta = time.delta_secs();

    for (mut imposter, mut visibility, material) in &mut imposters {
        let active = session.is_some_and(|session| session.is_imposter_active(imposter.reference));
        imposter.fade.set_target(if active { 1.0 } else { 0.0 });
        imposter.fade.advance(delta);

        if let Some(alpha) = imposter.fade.take_material_alpha()
            && let Some(material) = material
            && let Some(mut asset) = materials.get_mut(material.0.id())
        {
            asset.set_fade_alpha(alpha);
        }

        let visible = imposter.fade.alpha() > 0.0;

        if visible != imposter.visible {
            *visibility = fade_visibility(visible);
            imposter.visible = visible;
        }
    }
}

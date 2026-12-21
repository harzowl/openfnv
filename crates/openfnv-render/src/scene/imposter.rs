//! Region-controlled visibility for imposter reference meshes.

use bevy::ecs::query::QueryData;
use bevy::prelude::*;
use openfnv_core::FormId;

use crate::SessionHost;
use crate::material::world::WorldMaterial;
use crate::scene::fade::{AlphaFade, fade_visibility};

/// Visibility last written for one imposter child entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ImposterVisibility {
    /// Whether the child entity was last shown.
    visible: bool,
}

impl ImposterVisibility {
    /// Builds a hidden initial visibility state.
    const fn hidden() -> Self {
        Self { visible: false }
    }

    /// Records the new visibility and returns whether it changed.
    fn update(&mut self, visible: bool) -> bool {
        if self.visible == visible {
            return false;
        }

        self.visible = visible;

        true
    }
}

/// One spawned mesh whose visibility follows its imposter reference's region.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub(crate) struct SceneImposter {
    /// FormID of the imposter reference that owns the mesh.
    reference: FormId,

    /// Short handover fade between hidden and region active.
    fade: AlphaFade,

    /// Visibility last written to the child entity.
    visibility: ImposterVisibility,
}

impl SceneImposter {
    /// Starts hidden until the first active-region update.
    #[must_use]
    pub(crate) const fn new(reference: FormId) -> Self {
        Self {
            reference,
            fade: AlphaFade::hidden(),
            visibility: ImposterVisibility::hidden(),
        }
    }
}

/// Visibility component of one imposter child entity.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct ImposterVisibilityQuery {
    /// Entity visibility mirroring the imposter fade alpha.
    visibility: &'static mut Visibility,
}

/// Components read and updated by imposter fade processing.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct SceneImposterComponents {
    /// Per-entity imposter reference and fade state.
    imposter: &'static mut SceneImposter,

    /// Entity visibility mirroring the imposter fade alpha.
    visibility: ImposterVisibilityQuery,

    /// Optional world material whose alpha follows the fade.
    material: Option<&'static MeshMaterial3d<WorldMaterial>>,
}

/// Fades imposter meshes while their reference is in an active region.
pub(crate) fn update_scene_imposters(
    host: Option<Res<SessionHost>>,
    time: Res<Time>,
    mut materials: ResMut<Assets<WorldMaterial>>,
    mut imposters: Query<SceneImposterComponents>,
) {
    let session = host.as_ref().and_then(|host| host.session.as_ref());
    let delta = time.delta_secs();

    for mut item in &mut imposters {
        let active =
            session.is_some_and(|session| session.is_imposter_active(item.imposter.reference));
        item.imposter
            .fade
            .set_target(if active { 1.0 } else { 0.0 });
        item.imposter.fade.advance(delta);

        if let Some(alpha) = item.imposter.fade.take_material_alpha()
            && let Some(material) = item.material
            && let Some(mut asset) = materials.get_mut(material.0.id())
        {
            asset.set_fade_alpha(alpha);
        }

        let visible = item.imposter.fade.alpha() > 0.0;

        if item.imposter.visibility.update(visible) {
            *item.visibility.visibility = fade_visibility(visible);
        }
    }
}

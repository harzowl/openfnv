//! Spawn and update the retail cloud layers.

use std::collections::HashMap;

use bevy::mesh::Mesh;
use bevy::pbr::MeshMaterial3d;
use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_formats_nif::Scene;

use crate::scene::assets::mesh_from_vertices;
use crate::sky::SkyLook;
use crate::sky::atmosphere::cloud_scroll::CloudScrollSpeed;
use crate::sky::atmosphere::color::CloudLayer;
use crate::sky::clouds::cloud::SkyCloudMaterial;
use crate::sky::dome::{sky_texture, sky_vertices};

/// Cloud layers the retail cloud model carries.
const CLOUD_LAYERS: usize = 4;

/// Sort and depth bias for the first cloud layer.
const CLOUD_DEPTH_BIAS: f32 = -1_000_000.0;

/// Bias step between consecutive cloud layers.
///
/// This exceeds the vertical offset between layer bounds, so model order is
/// kept at every camera pitch.
const CLOUD_DEPTH_STEP: f32 = 100_000.0;

/// Marker for one spawned cloud layer entity.
#[derive(Component)]
pub(crate) struct CloudLayerMarker;

/// Spawned cloud layer entity, hidden when no base texture is available.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CloudEntity {
    /// Layer entity handle.
    entity: Entity,
}

impl CloudEntity {
    /// Wraps a spawned cloud layer entity.
    #[must_use]
    pub(crate) const fn new(entity: Entity) -> Self {
        Self { entity }
    }

    /// Returns the spawned cloud layer entity.
    #[must_use]
    pub(crate) const fn entity(self) -> Entity {
        self.entity
    }
}

/// UV scroll offset in turns, wrapped to the unit interval.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct CloudScroll {
    /// Current offset in turns.
    offset: f32,
}

impl CloudScroll {
    /// Returns the wrapped UV offset in turns.
    #[must_use]
    pub(crate) const fn offset(self) -> f32 {
        self.offset
    }

    /// Advances the offset by one weather-driven scroll step.
    pub(crate) fn advance(&mut self, speed: CloudScrollSpeed, delta: f32) {
        self.offset = (self.offset + speed.offset(delta)).rem_euclid(1.0);
    }
}

/// One cloud layer and its per-frame scroll state.
pub(crate) struct CloudDome {
    /// Spawned layer entity, hidden when no base texture is available.
    pub(crate) entity: CloudEntity,

    /// Layer material.
    pub(crate) material: Handle<SkyCloudMaterial>,

    /// Texture from the NIF, used when the weather names none.
    default_texture: Option<String>,

    /// Texture currently bound as the base layer.
    base_texture: Option<String>,

    /// UV scroll offset in turns, wrapped to one.
    scroll: CloudScroll,
}

/// Texture paths selected for one cloud layer this frame.
struct CloudTextures {
    /// Base texture path bound underneath the incoming layer.
    base: Option<String>,

    /// Incoming texture path bound over the base, when transitioning.
    transition: Option<String>,

    /// Blend share of the incoming texture.
    blend: f32,
}

impl CloudDome {
    /// Spawns the four cloud layers in model order.
    pub(crate) fn spawn_layers(
        scene: &Scene,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<SkyCloudMaterial>,
        scale: f32,
        root: Entity,
    ) -> Vec<Self> {
        let mut layers = Vec::new();

        for (index, source) in scene.meshes.iter().take(CLOUD_LAYERS).enumerate() {
            let vertices = sky_vertices(source, scale);
            let Some(bevy_mesh) =
                mesh_from_vertices(&vertices, &source.geometry.indices, |color| {
                    openfnv_core::Rgba::white_with_alpha(color.alpha)
                })
            else {
                continue;
            };
            let mesh = meshes.add(bevy_mesh);
            let default_texture = source
                .material
                .sky
                .as_ref()
                .map(|sky| sky.texture.as_str())
                .filter(|texture| !texture.is_empty())
                .map(str::to_string);
            let depth_bias = CLOUD_DEPTH_BIAS + index as f32 * CLOUD_DEPTH_STEP;
            let material = materials.add(SkyCloudMaterial::new(depth_bias));

            let entity = commands
                .spawn((
                    Mesh3d(mesh),
                    MeshMaterial3d(material.clone()),
                    Transform::IDENTITY,
                    Visibility::Hidden,
                    ChildOf(root),
                    CloudLayerMarker,
                ))
                .id();
            layers.push(Self {
                entity: CloudEntity::new(entity),
                material,
                base_texture: default_texture.clone(),
                default_texture,
                scroll: CloudScroll::default(),
            });
        }

        layers
    }
}

/// Advances each cloud layer's vertical UV scroll by its weather speed.
pub(crate) fn scroll_clouds(
    clouds: &mut [CloudDome],
    look: &SkyLook,
    delta: f32,
    materials: &mut Assets<SkyCloudMaterial>,
) {
    for (cloud, layer) in clouds.iter_mut().zip(cloud_layers(look)) {
        cloud.scroll.advance(layer.speed, delta);

        update_cloud_material(materials, &cloud.material, |material| {
            material.set_scroll(cloud.scroll.offset());
        });
    }
}

/// Rebuilds each cloud layer's colour and texture from the weather record.
pub(crate) fn apply_cloud_materials(
    source: &AssetSource,
    images: &mut Assets<Image>,
    materials: &mut Assets<SkyCloudMaterial>,
    visibility: &mut Query<&mut Visibility, With<CloudLayerMarker>>,
    clouds: &mut [CloudDome],
    textures: &mut HashMap<String, Handle<Image>>,
    look: &SkyLook,
) {
    for (cloud, layer) in clouds.iter_mut().zip(cloud_layers(look)) {
        let mut loader = |path: &str| sky_texture(source, images, textures, path);
        let resolved = resolve_cloud_textures(&mut loader, cloud, layer);
        let visible = cloud_layer_visible(look.mode.interior, resolved.base.is_some());

        update_cloud_material(materials, &cloud.material, |material| {
            material.set_tint(layer.color);
            material.set_sky_brightness(look.image_space.lighting.sky_brightness);
            material.base_color_texture = resolved.base;
            material.transition_texture = resolved.transition;
            material.set_transition(resolved.blend);
        });

        if let Ok(mut visibility) = visibility.get_mut(cloud.entity.entity()) {
            *visibility = if visible {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }
}

/// Borrows the four cloud layers in model order.
fn cloud_layers(look: &SkyLook) -> impl Iterator<Item = &CloudLayer> + '_ {
    [
        &look.clouds.first_layer,
        &look.clouds.second_layer,
        &look.clouds.third_layer,
        &look.clouds.fourth_layer,
    ]
    .into_iter()
}

/// Returns whether a cloud layer should draw for the current sky look.
fn cloud_layer_visible(interior: bool, has_texture: bool) -> bool {
    !interior && has_texture
}

/// Loaded textures for one cloud layer after fallback selection.
struct LoadedCloudTextures {
    /// Effective base texture, if one could be loaded.
    base: Option<Handle<Image>>,

    /// Incoming transition texture, if one could be loaded.
    transition: Option<Handle<Image>>,

    /// Effective transition blend share.
    blend: f32,
}

/// Loads one cloud layer's base and transition textures.
///
/// A missing weather texture leaves the current base in place; without any
/// loadable base texture the layer stays hidden instead of drawing a white
/// fallback.
fn resolve_cloud_textures(
    load: &mut impl FnMut(&str) -> Option<Handle<Image>>,
    cloud: &mut CloudDome,
    layer: &CloudLayer,
) -> LoadedCloudTextures {
    let paths = desired_cloud_textures(
        cloud.base_texture.as_deref(),
        cloud.default_texture.as_deref(),
        layer,
    );
    let desired_base = paths.base.as_deref().and_then(&mut *load);
    let transition = paths.transition.as_deref().and_then(&mut *load);
    let blend = if transition.is_some() {
        paths.blend
    } else {
        0.0
    };
    let loaded = |base, transition, blend| LoadedCloudTextures {
        base,
        transition,
        blend,
    };

    if desired_base.is_some() && blend <= 0.0 {
        cloud.base_texture.clone_from(&paths.base);

        return loaded(desired_base, transition, blend);
    }

    if blend > 0.0 {
        return loaded(desired_base, transition, blend);
    }

    let fallback = cloud
        .base_texture
        .as_deref()
        .or(cloud.default_texture.as_deref())
        .and_then(&mut *load);

    loaded(fallback.or(desired_base), transition, blend)
}

/// Runs one update on a cloud material when the asset still exists.
fn update_cloud_material(
    materials: &mut Assets<SkyCloudMaterial>,
    handle: &Handle<SkyCloudMaterial>,
    update: impl FnOnce(&mut SkyCloudMaterial),
) {
    if let Some(mut material) = materials.get_mut(handle) {
        update(&mut material);
    }
}

/// Returns the desired base and incoming texture paths for this frame.
///
/// A weather transition keeps the current base path and overlays the incoming
/// weather path. Without a transition the incoming weather path becomes the
/// desired base, or the current base is kept when the weather names none.
fn desired_cloud_textures(
    base_texture: Option<&str>,
    default_texture: Option<&str>,
    layer: &CloudLayer,
) -> CloudTextures {
    let current = base_texture.or(default_texture).map(str::to_string);

    if let Some(blend) = layer.texture_blend
        && layer.texture.is_some()
    {
        return CloudTextures {
            base: current,
            transition: layer.texture.clone(),
            blend: blend.clamp(0.0, 1.0),
        };
    }

    CloudTextures {
        base: layer.texture.clone().or(current),
        transition: None,
        blend: 0.0,
    }
}

#[cfg(test)]
mod tests;

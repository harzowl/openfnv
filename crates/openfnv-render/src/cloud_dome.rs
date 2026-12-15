//! Spawn and update the retail cloud layers.

use std::collections::HashMap;

use bevy::mesh::Mesh;
use bevy::pbr::MeshMaterial3d;
use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_formats_nif::Scene;

use crate::scene_assets::mesh_from_vertices;
use crate::sky::SkyLook;
use crate::sky_cloud::SkyCloudMaterial;
use crate::sky_color::CloudLayer;
use crate::sky_dome::{sky_texture, sky_vertices};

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

/// One cloud layer and its per-frame scroll state.
pub(crate) struct CloudDome {
    /// Spawned layer entity, hidden when no base texture is available.
    pub(crate) entity: Entity,

    /// Layer material.
    pub(crate) material: Handle<SkyCloudMaterial>,

    /// Texture from the NIF, used when the weather names none.
    default_texture: Option<String>,

    /// Texture currently bound as the base layer.
    base_texture: Option<String>,

    /// UV scroll offset in turns, wrapped to one.
    scroll: f32,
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

/// Spawns the four cloud layers in model order.
pub(crate) fn spawn_clouds(
    scene: &Scene,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<SkyCloudMaterial>,
    scale: f32,
    root: Entity,
) -> Vec<CloudDome> {
    let mut layers = Vec::new();

    for (index, source) in scene.meshes.iter().take(CLOUD_LAYERS).enumerate() {
        let vertices = sky_vertices(source, scale);
        let Some(bevy_mesh) = mesh_from_vertices(&vertices, &source.geometry.indices, |color| {
            [1.0, 1.0, 1.0, color[3]]
        }) else {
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
        layers.push(CloudDome {
            entity,
            material,
            base_texture: default_texture.clone(),
            default_texture,
            scroll: 0.0,
        });
    }

    layers
}

/// Advances each cloud layer's vertical UV scroll by its weather speed.
pub(crate) fn scroll_clouds(
    clouds: &mut [CloudDome],
    look: &SkyLook,
    delta: f32,
    materials: &mut Assets<SkyCloudMaterial>,
) {
    for (cloud, layer) in clouds.iter_mut().zip(&look.clouds) {
        cloud.scroll = (cloud.scroll + layer.speed * delta).rem_euclid(1.0);

        update_cloud_material(materials, &cloud.material, |material| {
            material.set_scroll(cloud.scroll);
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
    for (cloud, layer) in clouds.iter_mut().zip(&look.clouds) {
        let mut loader = |path: &str| sky_texture(source, images, textures, path);
        let resolved = resolve_cloud_textures(&mut loader, cloud, layer);
        let visible = resolved.base.is_some();

        update_cloud_material(materials, &cloud.material, |material| {
            material.set_tint(layer.color);
            material.set_sky_brightness(look.image_space.sky_brightness);
            material.base_color_texture = resolved.base;
            material.transition_texture = resolved.transition;
            material.set_transition(resolved.blend);
        });

        if let Ok(mut visibility) = visibility.get_mut(cloud.entity) {
            *visibility = if visible {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
    }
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
mod tests {
    use super::*;

    fn layer(texture: Option<&str>, texture_blend: Option<f32>) -> CloudLayer {
        CloudLayer {
            texture: texture.map(str::to_string),
            texture_blend,
            ..CloudLayer::default()
        }
    }

    #[test]
    fn cloud_textures_crossfade_and_commit() {
        let initial = desired_cloud_textures(
            Some("sky\\nif.dds"),
            Some("sky\\nif.dds"),
            &layer(Some("sky\\a.dds"), None),
        );
        assert_eq!(initial.base.as_deref(), Some("sky\\a.dds"));
        assert_eq!(initial.transition, None);

        let fading = desired_cloud_textures(
            Some("sky\\a.dds"),
            Some("sky\\nif.dds"),
            &layer(Some("sky\\b.dds"), Some(0.25)),
        );
        assert_eq!(fading.base.as_deref(), Some("sky\\a.dds"));
        assert_eq!(fading.transition.as_deref(), Some("sky\\b.dds"));
        assert!((fading.blend - 0.25).abs() < 1e-6);

        let blank = desired_cloud_textures(
            Some("sky\\a.dds"),
            Some("sky\\nif.dds"),
            &layer(None, Some(0.5)),
        );
        assert_eq!(blank.base.as_deref(), Some("sky\\a.dds"));
        assert_eq!(blank.transition, None);
        assert_eq!(blank.blend, 0.0);

        let done = desired_cloud_textures(
            Some("sky\\a.dds"),
            Some("sky\\nif.dds"),
            &layer(Some("sky\\b.dds"), None),
        );
        assert_eq!(done.base.as_deref(), Some("sky\\b.dds"));
        assert_eq!(done.transition, None);
        assert_eq!(done.blend, 0.0);

        let untextured =
            desired_cloud_textures(Some("sky\\b.dds"), Some("sky\\nif.dds"), &layer(None, None));
        assert_eq!(untextured.base.as_deref(), Some("sky\\b.dds"));
    }

    fn cloud(base: Option<&str>, default: Option<&str>) -> CloudDome {
        CloudDome {
            entity: Entity::PLACEHOLDER,
            material: Handle::default(),
            default_texture: default.map(str::to_string),
            base_texture: base.map(str::to_string),
            scroll: 0.0,
        }
    }

    fn resolve_missing(incoming: &CloudLayer) -> (LoadedCloudTextures, CloudDome) {
        let mut layer_cloud = cloud(Some("sky\\old.dds"), Some("sky\\old.dds"));
        let handle = Handle::default();
        let mut load = |path: &str| (path == "sky\\old.dds").then(|| handle.clone());
        let resolved = resolve_cloud_textures(&mut load, &mut layer_cloud, incoming);

        (resolved, layer_cloud)
    }

    #[test]
    fn missing_weather_texture_keeps_current_base() {
        let (resolved, layer_cloud) = resolve_missing(&layer(Some("sky\\missing.dds"), None));

        assert!(resolved.base.is_some());
        assert_eq!(resolved.transition, None);
        assert_eq!(resolved.blend, 0.0);
        assert_eq!(layer_cloud.base_texture.as_deref(), Some("sky\\old.dds"));
    }

    #[test]
    fn missing_transition_texture_keeps_base_without_blend() {
        let (resolved, _) = resolve_missing(&layer(Some("sky\\missing.dds"), Some(0.5)));

        assert!(resolved.base.is_some());
        assert_eq!(resolved.transition, None);
        assert_eq!(resolved.blend, 0.0);
    }

    #[test]
    fn textureless_layer_has_no_base() {
        let mut layer_cloud = cloud(None, None);
        let mut load = |_path: &str| -> Option<Handle<Image>> { None };
        let resolved = resolve_cloud_textures(&mut load, &mut layer_cloud, &layer(None, None));

        assert_eq!(resolved.base, None);
        assert_eq!(resolved.transition, None);
        assert_eq!(resolved.blend, 0.0);
    }
}

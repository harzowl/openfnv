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

/// One cloud layer and its per-frame scroll state.
pub(crate) struct CloudDome {
    /// Layer material.
    pub(crate) material: Handle<SkyCloudMaterial>,

    /// Texture from the NIF, used when the weather names none.
    default_texture: Option<String>,

    /// Texture currently bound as the base layer.
    base_texture: Option<String>,

    /// Incoming weather texture while a transition is active.
    transition_texture: Option<String>,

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

        commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
            Transform::IDENTITY,
            Visibility::Visible,
            ChildOf(root),
        ));
        layers.push(CloudDome {
            material,
            base_texture: default_texture.clone(),
            default_texture,
            transition_texture: None,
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
    clouds: &mut [CloudDome],
    textures: &mut HashMap<String, Handle<Image>>,
    look: &SkyLook,
) {
    for (cloud, layer) in clouds.iter_mut().zip(&look.clouds) {
        let paths = advance_cloud_textures(cloud, layer);
        let base = paths
            .base
            .as_deref()
            .and_then(|path| sky_texture(source, images, textures, path));
        let transition = paths
            .transition
            .as_deref()
            .and_then(|path| sky_texture(source, images, textures, path));
        let blend = if transition.is_some() {
            paths.blend
        } else {
            0.0
        };

        update_cloud_material(materials, &cloud.material, |material| {
            material.set_tint(layer.color);
            material.set_sky_brightness(look.image_space.sky_brightness);
            material.base_color_texture = base;
            material.transition_texture = transition;
            material.set_transition(blend);
        });
    }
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

/// Advances one cloud layer's base and incoming texture paths.
fn advance_cloud_textures(cloud: &mut CloudDome, layer: &CloudLayer) -> CloudTextures {
    advance_cloud_paths(
        &mut cloud.base_texture,
        &mut cloud.transition_texture,
        cloud.default_texture.as_deref(),
        layer,
    )
}

/// Advances one layer's base and incoming texture paths for its current look.
fn advance_cloud_paths(
    base_texture: &mut Option<String>,
    transition_texture: &mut Option<String>,
    default_texture: Option<&str>,
    layer: &CloudLayer,
) -> CloudTextures {
    if let Some(blend) = layer.texture_blend {
        *transition_texture = layer.texture.clone();

        let transition = transition_texture.clone();
        let blend = if transition.is_some() {
            blend.clamp(0.0, 1.0)
        } else {
            0.0
        };

        return CloudTextures {
            base: base_texture
                .clone()
                .or_else(|| default_texture.map(str::to_string)),
            transition,
            blend,
        };
    }

    if let Some(path) = transition_texture.take() {
        *base_texture = Some(path);
    } else if let Some(path) = &layer.texture {
        *base_texture = Some(path.clone());
    }

    CloudTextures {
        base: base_texture
            .clone()
            .or_else(|| default_texture.map(str::to_string)),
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
        let mut base = Some("sky\\nif.dds".to_string());
        let mut transition = None;
        let default = Some("sky\\nif.dds");

        let initial = advance_cloud_paths(
            &mut base,
            &mut transition,
            default,
            &layer(Some("sky\\a.dds"), None),
        );
        assert_eq!(initial.base.as_deref(), Some("sky\\a.dds"));
        assert_eq!(initial.transition, None);

        let fading = advance_cloud_paths(
            &mut base,
            &mut transition,
            default,
            &layer(Some("sky\\b.dds"), Some(0.25)),
        );
        assert_eq!(fading.base.as_deref(), Some("sky\\a.dds"));
        assert_eq!(fading.transition.as_deref(), Some("sky\\b.dds"));
        assert!((fading.blend - 0.25).abs() < 1e-6);

        let blank =
            advance_cloud_paths(&mut base, &mut transition, default, &layer(None, Some(0.5)));
        assert_eq!(blank.base.as_deref(), Some("sky\\a.dds"));
        assert_eq!(blank.transition, None);
        assert_eq!(blank.blend, 0.0);

        let again = advance_cloud_paths(
            &mut base,
            &mut transition,
            default,
            &layer(Some("sky\\b.dds"), Some(0.75)),
        );
        assert_eq!(again.transition.as_deref(), Some("sky\\b.dds"));

        let done = advance_cloud_paths(
            &mut base,
            &mut transition,
            default,
            &layer(Some("sky\\b.dds"), None),
        );
        assert_eq!(done.base.as_deref(), Some("sky\\b.dds"));
        assert_eq!(done.transition, None);
        assert_eq!(done.blend, 0.0);

        let untextured =
            advance_cloud_paths(&mut base, &mut transition, default, &layer(None, None));
        assert_eq!(untextured.base.as_deref(), Some("sky\\b.dds"));
    }
}

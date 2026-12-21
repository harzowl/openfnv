//! Shared noise loading, per-frame material updates and terrain LOD systems.

use crate::math::shader_vec4;
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_core::FormId;

use openfnv_settings::Lod;

use super::{ObjectLodStream, RETIRED_IMAGE_LINGER_PADDING_SECONDS, TerrainLodStream};
use crate::GameAssets;
use crate::render::SkyLookFrame;
use crate::scene::assets::image_from_dds_linear;
use crate::settings::RenderSettings;
use crate::sky::SkyLook;
use crate::terrain_lod::material::{TerrainLodMaterial, TerrainLodUniform};
use crate::terrain_lod::settings::{HIGH_DETAIL_INSET, LOD_NOISE_TEXTURE};
use crate::terrain_lod::tree::{LodView, TextureCorner};
use crate::terrain_lod::{TerrainLodService, TerrainLodViewState};

/// Shared distant-land noise map handle once loaded.
#[derive(Resource, Default)]
pub(crate) struct TerrainLodNoise {
    /// Uploaded noise map handle.
    handle: Option<Handle<Image>>,

    /// Whether loading has been attempted, including a missing archive file.
    attempted: bool,
}

/// Loads the shared distant-land noise map once.
pub(crate) fn load_terrain_lod_noise(
    assets: Option<Res<GameAssets>>,
    mut images: ResMut<Assets<Image>>,
    mut noise: ResMut<TerrainLodNoise>,
) {
    if noise.attempted {
        return;
    }

    noise.attempted = true;

    let Some(assets) = assets else {
        return;
    };
    let Some(bytes) = assets.source.read_archive_path(LOD_NOISE_TEXTURE) else {
        tracing::warn!(
            texture = LOD_NOISE_TEXTURE,
            "terrain lod noise texture missing"
        );

        return;
    };
    let Some(dds) = openfnv_formats_dds::Dds::from_shared_bytes(bytes).ok() else {
        tracing::warn!(
            texture = LOD_NOISE_TEXTURE,
            "terrain lod noise texture invalid"
        );

        return;
    };

    if let Some(image) = image_from_dds_linear(&dds) {
        noise.handle = Some(images.add(image));
    }
}

impl TerrainLodStream {
    /// Updates per-frame uniforms, morph factors and texture fades.
    fn update_materials(
        &mut self,
        materials: &mut Assets<TerrainLodMaterial>,
        view: &TerrainLodViewState,
        look: &SkyLook,
        noise: Option<&Handle<Image>>,
        now: f32,
        lod: &Lod,
    ) {
        if self.applied_noise.as_ref() != noise {
            for chunk in self.spawned.values() {
                if let Some(mut material) = materials.get_mut(&chunk.material) {
                    material.set_noise(noise.cloned());
                }
            }

            self.applied_noise = noise.cloned();
        }

        let ambient = crate::math::vec4_rgb(
            look.sky.ambient.red,
            look.sky.ambient.green,
            look.sky.ambient.blue,
        );
        let sunlight = look.sunlight();
        let sunlight = crate::math::vec4_rgb(sunlight.red, sunlight.green, sunlight.blue);
        let light_direction = look.sun_look.light;
        let sun_direction =
            crate::math::vec4_xyz(light_direction.x, light_direction.y, light_direction.z);
        let high_detail = view.view.high_detail_uniform(lod.terrain.land_drop_amount);
        let fade_seconds =
            (lod.terrain.terrain_texture_fade_millis as f32 / 1000.0).max(f32::EPSILON);

        for chunk in self.spawned.values_mut() {
            let morph = view
                .settings
                .as_ref()
                .map_or(1.0, |settings| settings.morph_factor(chunk.node, view.view));
            let (parent_offset, fade, clear_parent) = if let Some(fade_state) = chunk.fade.as_mut()
            {
                let elapsed = fade_state.since.elapsed(now);

                if elapsed >= fade_seconds {
                    (fade_state.offset, 1.0, true)
                } else {
                    (
                        fade_state.offset,
                        (elapsed / fade_seconds).clamp(0.0, 1.0),
                        false,
                    )
                }
            } else {
                (TextureCorner::ZERO, 1.0, false)
            };

            if clear_parent {
                chunk.fade = None;
            }

            if chunk.state.parent_textures_active() && chunk.fade.is_none() {
                if let Some(mut material) = materials.get_mut(&chunk.material) {
                    material.set_parent_textures(None, None);
                }

                chunk.state.set_parent_textures_active(false);
            } else if let Some(fade_state) = chunk.fade.as_ref()
                && !chunk.state.parent_textures_active()
            {
                if let Some(mut material) = materials.get_mut(&chunk.material) {
                    material.set_parent_textures(
                        fade_state.parent_diffuse.clone(),
                        fade_state.parent_normal.clone(),
                    );
                }

                chunk.state.set_parent_textures_active(true);
            }

            let uniform = TerrainLodUniform {
                ambient,
                sunlight,
                sun_direction,
                high_detail,
                chunk: shader_vec4(morph, parent_offset.x, parent_offset.y, fade),
            };

            if materials
                .get(&chunk.material)
                .is_some_and(|material| material.uniform() != uniform)
                && let Some(mut material) = materials.get_mut(&chunk.material)
            {
                material.set_uniform(uniform);
            }
        }
    }
}

impl LodView {
    /// Computes the retail `HighDetailRange` uniform for the loaded cell window.
    pub(crate) fn high_detail_uniform(self, land_drop_amount: f32) -> Vec4 {
        let cell_x = f64::from(self.cell_x) + 0.5;
        let cell_y = f64::from(self.cell_y) + 0.5;
        let cell_size = f64::from(openfnv_data::CellGrid::world_size().value());
        let center_x = (cell_x * cell_size) as f32;
        let center_y = (cell_y * cell_size) as f32;
        let half = (f64::from(self.grid_size) * cell_size * 0.5) as f32 - HIGH_DETAIL_INSET;

        shader_vec4(center_x, center_y, half.max(0.0), land_drop_amount)
    }
}

/// Polls completed terrain LOD windows and installs the latest target.
pub(crate) fn poll_terrain_lod(
    mut commands: Commands,
    mut service: Option<ResMut<TerrainLodService>>,
    mut stream: ResMut<TerrainLodStream>,
    mut objects: ResMut<ObjectLodStream>,
) {
    let Some(service) = service.as_deref_mut() else {
        return;
    };
    let latest = service.generation();
    let responses: Vec<_> = std::iter::from_fn(|| service.poll()).collect();

    for response in responses {
        if response.generation != latest {
            continue;
        }

        let window = match response.result {
            Ok(window) => window,
            Err(error) => {
                tracing::warn!(%error, "terrain lod build failed");
                continue;
            }
        };

        let chunks = window.chunks.len();
        let blocks = window.blocks.len();
        let entering = stream.set_target(&mut commands, response.key.worldspace, window.chunks);
        objects.set_target(&mut commands, response.key.worldspace, window.blocks);
        tracing::debug!(
            worldspace = response.key.worldspace.map_or(0, FormId::raw),
            nodes = response.key.nodes,
            chunks,
            blocks,
            entering,
            "terrain lod streaming started"
        );
    }
}

/// Mesh, material, image and live settings touched while streaming terrain LOD.
#[derive(SystemParam)]
pub(crate) struct TerrainLodAssets<'w> {
    /// Terrain meshes.
    pub(crate) meshes: ResMut<'w, Assets<Mesh>>,

    /// Terrain LOD materials.
    pub(crate) materials: ResMut<'w, Assets<TerrainLodMaterial>>,

    /// Terrain LOD textures.
    pub(crate) images: ResMut<'w, Assets<Image>>,

    /// Live renderer settings supplying terrain LOD toggles and tuning.
    pub(crate) settings: Option<Res<'w, RenderSettings>>,
}

/// Returns live terrain LOD tuning, or schema defaults when renderer settings are absent.
fn terrain_lod_settings(settings: Option<&RenderSettings>) -> Lod {
    settings
        .map(RenderSettings::lod)
        .copied()
        .unwrap_or_default()
}

/// Spawns, morphs, fades and retires terrain LOD chunks each frame.
pub(crate) fn stream_terrain_lod(
    mut commands: Commands,
    time: Res<Time>,
    sky_frame: Res<SkyLookFrame>,
    view: Res<TerrainLodViewState>,
    noise: Res<TerrainLodNoise>,
    mut stream: ResMut<TerrainLodStream>,
    mut assets: TerrainLodAssets,
) {
    let now = time.elapsed_secs();
    let noise_handle = noise.handle.clone();
    let lod = terrain_lod_settings(assets.settings.as_deref());
    let fade_seconds = (lod.terrain.terrain_texture_fade_millis as f32 / 1000.0).max(f32::EPSILON);

    stream.spawn_pending(
        &mut commands,
        &mut assets.meshes,
        &mut assets.materials,
        &mut assets.images,
        noise_handle.clone(),
    );
    stream.apply_target(
        &mut commands,
        view.settings.as_ref(),
        now,
        lod.terrain.keep_low_detail_terrain,
    );

    let look = sky_frame.look_or_neutral();
    stream.update_materials(
        &mut assets.materials,
        &view,
        look,
        noise_handle.as_ref(),
        now,
        &lod,
    );
    stream.retire_pending(
        &mut commands,
        &mut assets.meshes,
        &mut assets.materials,
        &mut assets.images,
        now,
        fade_seconds + RETIRED_IMAGE_LINGER_PADDING_SECONDS,
    );
}

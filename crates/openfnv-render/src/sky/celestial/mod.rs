//! Retail camera-facing sun disc and glare billboards.

pub(crate) mod moons;
pub(crate) mod moons_render;
pub(crate) mod occlusion;
pub(crate) mod stars;
pub(crate) mod sun;

use std::collections::HashMap;

use bevy::ecs::query::{QueryData, QueryFilter};
use bevy::mesh::{Indices, Mesh};
use bevy::pbr::MeshMaterial3d;
use bevy::prelude::*;
use openfnv_assets::AssetSource;

use crate::color::retail_color_alpha;
use crate::render::PlayerCamera;
use crate::scene::assets::to_bevy;
use crate::sky::SkyLook;
use crate::sky::celestial::occlusion::SunOcclusionState;
use crate::sky::dome::billboard::{SkyBillboardMaterial, SkyBlendMode};
use crate::sky::dome::{SKY_RADIUS, SkyDomeState, sky_texture};

/// Transparent sort bias between the atmosphere and the first cloud layer.
const SUN_BASE_DEPTH_BIAS: f32 = -1_500_000.0;

/// Transparent sort bias after the last cloud layer and before world effects.
const SUN_GLARE_DEPTH_BIAS: f32 = -500_000.0;

/// Exponent applied to the unoccluded fraction when scaling the glare.
///
/// The retail value squares the unoccluded fraction.
const GLARE_OCCLUSION_EXPONENT: f32 = 2.0;

/// Marks one camera-facing sun billboard entity.
#[derive(Component)]
pub(crate) struct SunBillboard;

/// The sun base and glare entities and materials.
pub(crate) struct SunBillboards {
    /// Base disc entity.
    base: Entity,

    /// Additive glare entity.
    glare: Entity,

    /// Base disc material.
    base_material: Handle<SkyBillboardMaterial>,

    /// Additive glare material.
    glare_material: Handle<SkyBillboardMaterial>,

    /// Whether the base texture decoded and is bound.
    base_texture: bool,

    /// Whether the glare texture decoded and is bound.
    glare_texture: bool,

    /// Current occlusion-smoothed glare scale; zero means culled.
    glare_scale: f32,
}

impl SunBillboards {
    /// Spawns the sun base and glare quads under the camera-relative sky root.
    pub(crate) fn spawn(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<SkyBillboardMaterial>,
        root: Entity,
    ) -> Self {
        let mesh = meshes.add(unit_quad());
        let transparent = Color::linear_rgba(0.0, 0.0, 0.0, 0.0);
        let base_material = materials.add(SkyBillboardMaterial::without_texture(
            transparent,
            SkyBlendMode::Alpha,
            SUN_BASE_DEPTH_BIAS,
        ));
        let glare_material = materials.add(SkyBillboardMaterial::without_texture(
            transparent,
            SkyBlendMode::DisplayAdditive,
            SUN_GLARE_DEPTH_BIAS,
        ));
        let base = spawn_billboard(commands, &mesh, &base_material, root);
        let glare = spawn_billboard(commands, &mesh, &glare_material, root);

        Self {
            base,
            glare,
            base_material,
            glare_material,
            base_texture: false,
            glare_texture: false,
            glare_scale: 0.0,
        }
    }
}

/// Spawns one hidden billboard entity under the sky root.
fn spawn_billboard(
    commands: &mut Commands,
    mesh: &Handle<Mesh>,
    material: &Handle<SkyBillboardMaterial>,
    root: Entity,
) -> Entity {
    commands
        .spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::IDENTITY,
            Visibility::Hidden,
            ChildOf(root),
            SunBillboard,
        ))
        .id()
}

/// Builds the four-vertex quad with the retail sun texture orientation.
fn unit_quad() -> Mesh {
    let mut mesh = crate::scene::assets::triangle_mesh_shell();
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-1.0f32, 1.0, 0.0],
            [-1.0, -1.0, 0.0],
            [1.0, 1.0, 0.0],
            [1.0, -1.0, 0.0],
        ],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 0.0, 1.0]; 4]);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0f32, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32; 4]; 4]);
    mesh.insert_indices(Indices::U32(vec![0, 1, 2, 2, 1, 3]));

    mesh
}

/// Binds the climate sun textures and blended tint to both billboard materials.
pub(crate) fn apply_sun_materials(
    source: &AssetSource,
    images: &mut Assets<Image>,
    materials: &mut Assets<SkyBillboardMaterial>,
    textures: &mut HashMap<String, Handle<Image>>,
    sun: &mut Option<SunBillboards>,
    look: &SkyLook,
    hdr: bool,
) {
    let Some(sun) = sun.as_mut() else {
        return;
    };
    let base_texture = look
        .sun_look
        .base_texture
        .as_deref()
        .and_then(|path| sky_texture(source, images, textures, path));
    let glare_texture = look
        .sun_look
        .glare_texture
        .as_deref()
        .map(|path| crate::sky::celestial::sun::resolve_glare_texture(path, hdr))
        .and_then(|path| sky_texture(source, images, textures, &path));

    sun.base_texture = base_texture.is_some();
    sun.glare_texture = glare_texture.is_some();

    let brightness = look.image_space.sky_brightness;

    if let Some(mut material) = materials.get_mut(&sun.base_material) {
        material.set_base_color(tint(look, look.sun_look.disc_alpha));
        material.set_sky_brightness(brightness);
        material.base_color_texture = base_texture;
    }

    if let Some(mut material) = materials.get_mut(&sun.glare_material) {
        material.set_base_color(tint(look, look.sun_look.glare_alpha));
        material.set_sky_brightness(brightness);
        material.base_color_texture = glare_texture;
    }
}

/// Builds one colour from the weather sun tint and an alpha.
fn tint(look: &SkyLook, alpha: f32) -> Color {
    retail_color_alpha(look.sun_look.color, alpha)
}

/// Selects the player camera transform while excluding sun billboards.
#[derive(QueryFilter)]
pub(crate) struct PlayerCameraWithoutSunBillboard {
    /// Requires the entity to carry [`PlayerCamera`].
    with_player_camera: With<PlayerCamera>,

    /// Excludes entities carrying [`SunBillboard`].
    without_sun_billboard: Without<SunBillboard>,
}

/// Query of the active camera transform.
type SunCameraQuery<'w, 's> = Query<'w, 's, &'static Transform, PlayerCameraWithoutSunBillboard>;

/// Advances the glare scale each frame from occlusion and updates both billboards.
pub(crate) fn update_sun_billboards(
    time: Res<Time>,
    mut dome: ResMut<SkyDomeState>,
    mut occlusion_state: Option<ResMut<SunOcclusionState>>,
    camera: SunCameraQuery<'_, '_>,
    mut billboards: BillboardQuery,
) {
    let Ok(camera) = camera.single() else {
        return;
    };
    let delta = time.delta_secs();
    let SkyDomeState {
        sun: Some(sun),
        last: Some(look),
        ..
    } = &mut *dome
    else {
        return;
    };
    let (occlusion, query) = if look.interior {
        (0.0, None)
    } else {
        let occlusion = occlusion_state
            .as_deref()
            .map_or(0.0, SunOcclusionState::visibility);

        (occlusion, look.sun_query_matrix(camera))
    };
    let next = advance_glare(sun, look, occlusion, delta);

    place_sun_billboards(sun, look, next, camera.rotation, &mut billboards);

    if let Some(state) = occlusion_state.as_deref_mut() {
        state.update_frame(query);
    }
}

/// Advances the stored glare scale for one frame and returns the new scale.
fn advance_glare(
    sun: &mut SunBillboards,
    look: &SkyLook,
    occlusion: f32,
    delta: f32,
) -> Option<f32> {
    let step = look.sun_look.reduce_glare_speed * delta;
    let next = next_glare_scale(
        sun.glare_scale,
        occlusion,
        step,
        look.sun_look.minimum_glare_scale,
    );
    sun.glare_scale = next.unwrap_or(0.0);

    next
}

/// Positions and shows or hides the sun base and glare billboards.
fn place_sun_billboards(
    sun: &SunBillboards,
    look: &SkyLook,
    glare_scale: Option<f32>,
    rotation: Quat,
    billboards: &mut BillboardQuery,
) {
    let raw = to_bevy(look.sun_look.billboard);
    let distance = raw.length();

    if look.interior || distance <= f32::EPSILON {
        hide_billboard(billboards, sun.base);
        hide_billboard(billboards, sun.glare);

        return;
    }

    let scale = SKY_RADIUS / distance;
    let center = raw * scale;
    let base_visible = look.sun_look.disc_alpha > 0.0 && sun.base_texture;
    let glare_visible =
        glare_scale.is_some() && look.sun_look.glare_alpha > 0.0 && sun.glare_texture;
    let base_size = look.sun_look.base_size * scale;
    let glare_size = look.sun_look.glare_size * scale * sun.glare_scale;

    place_billboard(
        billboards,
        sun.base,
        center,
        rotation,
        base_size,
        base_visible,
    );
    place_billboard(
        billboards,
        sun.glare,
        center,
        rotation,
        glare_size,
        glare_visible,
    );
}

/// Transform and visibility components of one sun billboard entity.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct BillboardComponents {
    /// World transform placing and scaling the billboard quad.
    transform: &'static mut Transform,

    /// Visibility toggled from sun occlusion and texture state.
    visibility: &'static mut Visibility,
}

/// Selects sun billboard entities while excluding the player camera.
#[derive(QueryFilter)]
pub(crate) struct BillboardFilter {
    /// Requires the entity to carry [`SunBillboard`].
    with_sun_billboard: With<SunBillboard>,

    /// Excludes the [`PlayerCamera`] entity.
    without_player_camera: Without<PlayerCamera>,
}

/// Query of the two sun billboard entities.
pub(crate) type BillboardQuery<'w, 's> = Query<'w, 's, BillboardComponents, BillboardFilter>;

/// Writes one billboard transform and visibility.
fn place_billboard(
    billboards: &mut BillboardQuery,
    entity: Entity,
    center: Vec3,
    rotation: Quat,
    scale: f32,
    visible: bool,
) {
    let Ok(mut billboard) = billboards.get_mut(entity) else {
        return;
    };
    billboard.transform.translation = center;
    billboard.transform.rotation = rotation;

    if scale > 0.0 {
        billboard.transform.scale = Vec3::splat(scale);
    }

    *billboard.visibility = if visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
}

/// Hides one billboard entity.
fn hide_billboard(billboards: &mut BillboardQuery, entity: Entity) {
    if let Ok(mut billboard) = billboards.get_mut(entity) {
        *billboard.visibility = Visibility::Hidden;
    }
}

/// Maps an occlusion fraction to a glare scale, or `None` when the glare is culled.
///
/// Unoccluded glare approaches one at `step` per update; occlusion below the
/// minimum scale culls it and resets the stored scale.
pub(crate) fn next_glare_scale(
    current: f32,
    occlusion: f32,
    step: f32,
    minimum: f32,
) -> Option<f32> {
    let target = (1.0 - occlusion).powf(GLARE_OCCLUSION_EXPONENT);

    if target < minimum {
        let next = current - step;

        (next >= minimum).then_some(next)
    } else if current + step >= target || current >= target {
        Some(target)
    } else {
        Some(current + step)
    }
}

#[cfg(test)]
mod tests;

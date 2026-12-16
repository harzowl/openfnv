//! Retail camera-facing sun disc and glare billboards.

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, Mesh, PrimitiveTopology};
use bevy::pbr::MeshMaterial3d;
use bevy::prelude::*;
use openfnv_assets::AssetSource;

use crate::SessionHost;
use crate::color::retail_color_alpha;
use crate::render::PlayerCamera;
use crate::scene_assets::to_bevy;
use crate::sky::SkyLook;
use crate::sky_billboard::{SkyBillboardMaterial, SkyBlendMode};
use crate::sky_dome::{SKY_RADIUS, SkyDomeState, sky_texture};

/// Transparent sort bias between the atmosphere and the first cloud layer.
const SUN_BASE_DEPTH_BIAS: f32 = -1_500_000.0;

/// Transparent sort bias after the last cloud layer and before world effects.
const SUN_GLARE_DEPTH_BIAS: f32 = -500_000.0;

/// Exponent applied to the unoccluded fraction when scaling the glare.
///
/// Assumption to compare with retail: occlusion is a single binary
/// eye-to-sun ray and this exponent squares the unoccluded fraction; the
/// retail occlusion sampling shape has not been compared.
// TODO(#366): compare glare occlusion sampling against retail.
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

/// Spawns the sun base and glare quads under the camera-relative sky root.
pub(crate) fn spawn_sun_billboards(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<SkyBillboardMaterial>,
    root: Entity,
) -> SunBillboards {
    let mesh = meshes.add(unit_quad());
    let transparent = Color::linear_rgba(0.0, 0.0, 0.0, 0.0);
    let base_material = materials.add(SkyBillboardMaterial::new(
        transparent,
        None,
        SkyBlendMode::Alpha,
        SUN_BASE_DEPTH_BIAS,
    ));
    let glare_material = materials.add(SkyBillboardMaterial::new(
        transparent,
        None,
        SkyBlendMode::DisplayAdditive,
        SUN_GLARE_DEPTH_BIAS,
    ));
    let base = spawn_billboard(commands, &mesh, &base_material, root);
    let glare = spawn_billboard(commands, &mesh, &glare_material, root);

    SunBillboards {
        base,
        glare,
        base_material,
        glare_material,
        base_texture: false,
        glare_texture: false,
        glare_scale: 0.0,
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
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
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
        .map(|path| crate::sun::resolve_glare_texture(path, hdr))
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

/// Advances the glare scale each frame from occlusion and updates both billboards.
pub(crate) fn update_sun_billboards(
    host: Option<Res<SessionHost>>,
    time: Res<Time>,
    mut dome: ResMut<SkyDomeState>,
    camera: Query<&Transform, (With<PlayerCamera>, Without<SunBillboard>)>,
    mut billboards: BillboardQuery,
) {
    let Some(host) = host else {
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
    let occluded = !look.interior
        && host
            .session
            .as_ref()
            .is_some_and(|session| session.sun_occluded(look.sun_look.billboard));
    let next = advance_glare(sun, look, occluded, delta);
    let Ok(camera) = camera.single() else {
        return;
    };

    place_sun_billboards(sun, look, next, camera.rotation, &mut billboards);
}

/// Advances the stored glare scale for one frame and returns the new scale.
fn advance_glare(
    sun: &mut SunBillboards,
    look: &SkyLook,
    occluded: bool,
    delta: f32,
) -> Option<f32> {
    let occlusion = if occluded { 1.0 } else { 0.0 };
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
    let raw = Vec3::from_array(to_bevy(look.sun_look.billboard));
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

/// Query of the two sun billboard entities.
pub(crate) type BillboardQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Visibility),
    (With<SunBillboard>, Without<PlayerCamera>),
>;

/// Writes one billboard transform and visibility.
fn place_billboard(
    billboards: &mut BillboardQuery,
    entity: Entity,
    center: Vec3,
    rotation: Quat,
    scale: f32,
    visible: bool,
) {
    let Ok((mut transform, mut visibility)) = billboards.get_mut(entity) else {
        return;
    };
    transform.translation = center;
    transform.rotation = rotation;

    if scale > 0.0 {
        transform.scale = Vec3::splat(scale);
    }

    *visibility = if visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
}

/// Hides one billboard entity.
fn hide_billboard(billboards: &mut BillboardQuery, entity: Entity) {
    if let Ok((_, mut visibility)) = billboards.get_mut(entity) {
        *visibility = Visibility::Hidden;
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
mod tests {
    use super::*;

    #[test]
    fn glare_scale_ramps_and_culls_smoothly() {
        assert!((next_glare_scale(0.0, 0.0, 0.1, 0.25).expect("ramp") - 0.1).abs() < 1e-6);
        assert!((next_glare_scale(0.95, 0.0, 0.1, 0.25).expect("clamp") - 1.0).abs() < 1e-6);
        assert!((next_glare_scale(0.4, 1.0, 0.1, 0.25).expect("fade") - 0.3).abs() < 1e-6);
        assert_eq!(next_glare_scale(0.3, 1.0, 0.1, 0.25), None);
        assert_eq!(next_glare_scale(0.2, 1.0, 0.1, 0.25), None);
    }
}

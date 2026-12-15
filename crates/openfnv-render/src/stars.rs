//! Climate night-sky stars: fade schedule, tint, rotation and dome rendering.

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::ecs::system::SystemParam;
use bevy::mesh::Mesh;
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_data::Climate;
use openfnv_world::World;

use crate::SessionHost;
use crate::color::retail_color_scaled_alpha;
use crate::render::{GameAssets, active_look};
use crate::scene_assets::{mesh_from_vertices, to_bevy};
use crate::sky::SkyLook;
use crate::sky_dome::{SKY_RADIUS, SkyDome, sky_material, sky_texture};
use crate::sun::Timing;
use crate::world_scene::load_scene;

/// Default climate night-sky model when the `CLMT` record carries no `MODL`.
pub(crate) const DEFAULT_STARS_MODEL: &str = "Sky\\Stars.nif";

/// Engine default for `fStarsRotateDays` when the setting is absent.
pub(crate) const DEFAULT_ROTATE_DAYS: f32 = 4.0;

/// Depth bias placing stars after the atmosphere and before clouds and sun.
const STAR_DEPTH_BIAS: f32 = -1_800_000.0;

/// Resolved star fade, tint, model and rotation for one frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct StarsLook {
    /// Climate night-sky model path, or `None` when the climate names none.
    pub model: Option<String>,

    /// Weather star tint in normalized RGB.
    pub tint: [f32; 3],

    /// Fade alpha, zero during the daytime colour window.
    pub alpha: f32,

    /// Normalized game-space rotation axis.
    pub axis: [f32; 3],

    /// Rotation angle around `axis` in radians.
    pub angle: f32,
}

impl StarsLook {
    /// Resolves the star layer for a climate, tint, hour and day count.
    #[must_use]
    pub(crate) fn resolve(
        world: &World,
        climate: &Climate,
        tint: [f32; 3],
        hour: f32,
        days_passed: u32,
        timing: Timing,
        extension: f32,
    ) -> Self {
        let model = climate
            .stars_model
            .as_deref()
            .filter(|path| !path.is_empty())
            .map_or_else(|| DEFAULT_STARS_MODEL.to_string(), str::to_string);
        let (axis, angle) = rotation(world, hour, days_passed);

        Self {
            model: Some(model),
            tint,
            alpha: fade_alpha(hour, timing, extension),
            axis,
            angle,
        }
    }
}

/// Returns the star alpha ramp across sunset and sunrise.
#[must_use]
pub(crate) fn fade_alpha(hour: f32, timing: Timing, extension: f32) -> f32 {
    let sunset_end = (timing.sunset_end + extension).min(23.99);
    let sunrise_begin = (timing.sunrise_begin - extension).max(0.0);
    let begin_fade_in = sunset_end - (sunset_end - timing.sunset_begin) * 0.5;
    let end_fade_out = timing.sunrise_end - (timing.sunrise_end - sunrise_begin) * 0.5;

    if hour > sunrise_begin && hour < end_fade_out {
        (end_fade_out - hour) / (end_fade_out - sunrise_begin)
    } else if hour >= end_fade_out && hour <= begin_fade_in {
        0.0
    } else if hour > begin_fade_in && hour < sunset_end {
        (hour - begin_fade_in) / (sunset_end - begin_fade_in)
    } else {
        1.0
    }
}

/// Reads the configured star rotation axis and returns its normalized form and angle.
#[must_use]
pub(crate) fn rotation(world: &World, hour: f32, days_passed: u32) -> ([f32; 3], f32) {
    let setting = |name: &str, fallback: f32| world.game_setting_float(name).unwrap_or(fallback);
    let axis = [
        setting("fStarsRotateXAxis", 0.0),
        setting("fStarsRotateYAxis", 0.0),
        setting("fStarsRotateZAxis", 1.0),
    ];
    let length = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let axis = if length > f32::EPSILON {
        [axis[0] / length, axis[1] / length, axis[2] / length]
    } else {
        [0.0, 0.0, 1.0]
    };
    let period = setting("fStarsRotateDays", DEFAULT_ROTATE_DAYS);
    let angle = if period > f32::EPSILON {
        let elapsed = days_passed as f32 + hour / 24.0;
        (elapsed % period) * TAU / period
    } else {
        0.0
    };

    (axis, angle)
}

/// Resource tracking the spawned climate star layers.
#[derive(Resource, Default)]
pub(crate) struct StarsState {
    /// Model path currently spawned.
    model: Option<String>,

    /// Root entity under the camera-relative sky root.
    root: Option<Entity>,

    /// Shared additive material for all star meshes.
    material: Option<Handle<StandardMaterial>>,

    /// Decoded star textures keyed by archive path.
    textures: HashMap<String, Handle<Image>>,
}

/// Bevy resources used while building or updating star meshes.
#[derive(SystemParam)]
pub(crate) struct StarsRenderAssets<'w, 's> {
    /// Spawns star roots and mesh children.
    pub(crate) commands: Commands<'w, 's>,

    /// Mesh storage for star geometry.
    pub(crate) meshes: ResMut<'w, Assets<Mesh>>,

    /// Image storage for the star texture.
    pub(crate) images: ResMut<'w, Assets<Image>>,

    /// Material storage for the additive star material.
    pub(crate) materials: ResMut<'w, Assets<StandardMaterial>>,

    /// Material storage for the moon and shadow sky billboards.
    pub(crate) sky_billboards: ResMut<'w, Assets<crate::sky_billboard::SkyBillboardMaterial>>,

    /// Game archive source.
    pub(crate) assets: Option<Res<'w, GameAssets>>,
}

/// Marker for the rotating star layer root.
#[derive(Component)]
pub(crate) struct StarsRoot;

/// Updates the stars model, fade alpha, tint and rotation each frame.
pub(crate) fn update_stars(
    host: Option<Res<SessionHost>>,
    mut render: StarsRenderAssets,
    mut state: ResMut<StarsState>,
    sky: Query<Entity, With<SkyDome>>,
    mut roots: Query<(&mut Transform, &mut Visibility), With<StarsRoot>>,
) {
    let Some(host) = host else {
        return;
    };
    let look = active_look(&host).unwrap_or_else(SkyLook::neutral);
    update_stars_look(
        &mut render,
        &mut state,
        sky.single().ok(),
        &mut roots,
        &look.stars_look,
        look.image_space.sky_brightness,
        look.interior,
    );
}

/// Applies one frame's star look, spawning or replacing the model when needed.
fn update_stars_look(
    render: &mut StarsRenderAssets,
    state: &mut StarsState,
    sky_root: Option<Entity>,
    roots: &mut Query<(&mut Transform, &mut Visibility), With<StarsRoot>>,
    look: &StarsLook,
    sky_brightness: f32,
    interior: bool,
) {
    if interior || look.model.is_none() {
        hide_root(state.root, roots);

        return;
    }

    let source = render.assets.as_deref().map(|assets| assets.source.clone());
    let (Some(model), Some(source), Some(sky_root)) = (look.model.as_deref(), source, sky_root)
    else {
        return;
    };

    if state.model.as_deref() != Some(model) {
        despawn_stars(&mut render.commands, state);
        spawn_stars(render, state, &source, sky_root, model);
    }

    let Some(root) = state.root else {
        return;
    };
    let Ok((mut transform, mut visibility)) = roots.get_mut(root) else {
        return;
    };

    *visibility = if look.alpha > 0.0 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    transform.rotation = Quat::from_axis_angle(
        Vec3::from_array(to_bevy(look.axis)).normalize_or_zero(),
        look.angle,
    );

    if let Some(material) = state.material.as_ref()
        && let Some(mut material) = render.materials.get_mut(material)
    {
        material.base_color = retail_color_scaled_alpha(look.tint, look.alpha, sky_brightness);
    }
}

/// Hides the current star root when it exists.
fn hide_root(
    root: Option<Entity>,
    roots: &mut Query<(&mut Transform, &mut Visibility), With<StarsRoot>>,
) {
    if let Some(root) = root
        && let Ok((_, mut visibility)) = roots.get_mut(root)
    {
        *visibility = Visibility::Hidden;
    }
}

/// Despawns the previous star root and its mesh children.
fn despawn_stars(commands: &mut Commands, state: &mut StarsState) {
    if let Some(root) = state.root.take() {
        commands.entity(root).despawn_children();
        commands.entity(root).despawn();
    }

    state.model = None;
    state.material = None;
}

/// Loads one climate star model into the dome root.
fn spawn_stars(
    render: &mut StarsRenderAssets,
    state: &mut StarsState,
    source: &AssetSource,
    sky_root: Entity,
    model: &str,
) {
    let Some(scene) = load_scene(source, model) else {
        tracing::warn!(model, "stars model missing");

        return;
    };
    let radius = crate::sky_dome::scene_radius(&scene);

    if radius <= 0.0 {
        tracing::warn!(model, "stars model has no radius");

        return;
    }

    let scale = SKY_RADIUS / radius;
    let material = render.materials.add(sky_material(
        Color::linear_rgba(1.0, 1.0, 1.0, 0.0),
        None,
        STAR_DEPTH_BIAS,
        AlphaMode::Add,
    ));
    let root = render
        .commands
        .spawn((
            Transform::IDENTITY,
            Visibility::Hidden,
            ChildOf(sky_root),
            StarsRoot,
        ))
        .id();

    if !spawn_star_meshes(render, state, &scene, scale, &material, root) {
        render.commands.entity(root).despawn();

        return;
    }

    state.model = Some(model.to_string());
    state.material = Some(material);
    state.root = Some(root);
}

/// Builds and parents every mesh in a star scene.
fn spawn_star_meshes(
    render: &mut StarsRenderAssets,
    state: &mut StarsState,
    scene: &openfnv_formats_nif::Scene,
    scale: f32,
    material: &Handle<StandardMaterial>,
    root: Entity,
) -> bool {
    let mut spawned = false;

    for source_mesh in &scene.meshes {
        let mut vertices = crate::Vertex::from_mesh(source_mesh);

        for vertex in &mut vertices {
            vertex.position = vertex.position.map(|channel| channel * scale);
            vertex.color = [1.0, 1.0, 1.0, 1.0];
        }

        let Some(bevy_mesh) =
            mesh_from_vertices(&vertices, &source_mesh.geometry.indices, |color| color)
        else {
            continue;
        };
        let mesh = render.meshes.add(bevy_mesh);
        let texture = star_texture(render, state, source_mesh);

        if let Some(mut material) = render.materials.get_mut(material) {
            material.base_color_texture = texture;
        }

        render.commands.spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
            Transform::IDENTITY,
            ChildOf(root),
        ));
        spawned = true;
    }

    spawned
}

/// Decodes the star model's sky texture path.
fn star_texture(
    render: &mut StarsRenderAssets,
    state: &mut StarsState,
    source_mesh: &openfnv_formats_nif::Mesh,
) -> Option<Handle<Image>> {
    let path = source_mesh
        .material
        .sky
        .as_ref()
        .map(|sky| sky.texture.as_str())
        .filter(|path| !path.is_empty())?;
    let source = render.assets.as_deref()?.source.clone();

    sky_texture(&source, &mut render.images, &mut state.textures, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stars_fade_in_after_sunset_midpoint_and_out_before_sunrise_midpoint() {
        let timing = Timing::from_climate(&Climate::default());

        assert_eq!(fade_alpha(12.0, timing, 0.5), 0.0);
        assert_eq!(fade_alpha(18.0, timing, 0.5), 0.0);
        assert_eq!(fade_alpha(19.25, timing, 0.5), 0.0);
        assert!((fade_alpha(19.875, timing, 0.5) - 0.5).abs() < 1e-6);
        assert_eq!(fade_alpha(21.0, timing, 0.5), 1.0);
        assert_eq!(fade_alpha(3.0, timing, 0.5), 1.0);
        assert!((fade_alpha(6.125, timing, 0.5) - 0.5).abs() < 1e-6);
        assert_eq!(fade_alpha(6.75, timing, 0.5), 0.0);
        assert_eq!(fade_alpha(7.0, timing, 0.5), 0.0);
    }

    #[test]
    fn stars_rotation_uses_configured_axis_and_period() {
        let world = World::new();
        let (axis, angle) = rotation(&world, 0.0, 2);

        assert_eq!(axis, [0.0, 0.0, 1.0]);
        assert!((angle - std::f32::consts::PI).abs() < 1e-6);

        let (_, angle) = rotation(&world, 12.0, 2);
        assert!((angle - TAU * 2.5 / 4.0).abs() < 1e-6);
    }
}

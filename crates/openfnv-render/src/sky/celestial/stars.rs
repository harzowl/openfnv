//! Climate night-sky stars: fade schedule, tint, rotation and dome rendering.

use std::collections::HashMap;
use std::f32::consts::TAU;

use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::mesh::Mesh;
use bevy::pbr::MeshMaterial3d;
use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::{AxisAngle, Direction, Radians, Rgb};
use openfnv_data::Climate;
use openfnv_world::World;

use crate::color::retail_color_scaled_alpha;
use crate::render::{GameAssets, SkyLookFrame};
use crate::scene::assets::{mesh_from_vertices, to_bevy_direction};
use crate::scene::world::load_scene;
use crate::sky::celestial::sun::Timing;
use crate::sky::dome::billboard;
use crate::sky::dome::{SKY_RADIUS, SkyDome, sky_texture};

/// Default climate night-sky model when the `CLMT` record carries no `MODL`.
pub(crate) const DEFAULT_STARS_MODEL: &str = "Sky\\Stars.nif";

/// Engine default for `fStarsRotateDays` when the setting is absent.
pub(crate) const DEFAULT_ROTATE_DAYS: f32 = 4.0;

/// Depth bias placing stars after the atmosphere and before clouds and sun.
const STAR_DEPTH_BIAS: f32 = -1_800_000.0;

/// Fade alpha of the climate star layer.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(crate) struct StarFade {
    /// Fade alpha, zero during the daytime colour window.
    alpha: f32,
}

impl StarFade {
    /// Builds a star fade from its normalized alpha.
    #[must_use]
    pub(crate) const fn new(alpha: f32) -> Self {
        Self { alpha }
    }

    /// Returns the normalized star fade alpha.
    #[must_use]
    pub(crate) const fn value(self) -> f32 {
        self.alpha
    }
}

/// Resolved star fade, tint, model and rotation for one frame.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct StarsLook {
    /// Climate night-sky model path, or `None` when the climate names none.
    pub model: Option<String>,

    /// Weather star tint in normalized RGB.
    pub tint: Rgb,

    /// Fade alpha, zero during the daytime colour window.
    pub alpha: StarFade,

    /// Normalized game-space rotation around the configured axis.
    pub rotation: AxisAngle,
}

impl StarsLook {
    /// Resolves the star layer for a climate, tint, hour and day count.
    #[must_use]
    pub(crate) fn resolve(
        world: &World,
        climate: &Climate,
        tint: Rgb,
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
        let rotation = rotation(world, hour, days_passed);

        Self {
            model: Some(model),
            tint,
            alpha: StarFade::new(fade_alpha(hour, timing, extension)),
            rotation,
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

/// Reads the configured star rotation axis and angle.
#[must_use]
pub(crate) fn rotation(world: &World, hour: f32, days_passed: u32) -> AxisAngle {
    let setting = |name: &str, fallback: f32| world.game_setting_float(name).unwrap_or(fallback);
    let axis = Direction::new(
        setting("fStarsRotateXAxis", 0.0),
        setting("fStarsRotateYAxis", 0.0),
        setting("fStarsRotateZAxis", 1.0),
    );
    let length = (axis.x * axis.x + axis.y * axis.y + axis.z * axis.z).sqrt();
    let axis = if length > f32::EPSILON {
        axis.scaled(1.0 / length)
    } else {
        Direction::z_axis()
    };
    let period = setting("fStarsRotateDays", DEFAULT_ROTATE_DAYS);
    let angle = if period > f32::EPSILON {
        let elapsed = days_passed as f32 + hour / 24.0;

        (elapsed % period) * TAU / period
    } else {
        0.0
    };

    AxisAngle::new(axis, Radians::new(angle))
}

/// Resource tracking the spawned climate star layers.
#[derive(Resource, Default)]
pub(crate) struct StarsState {
    /// Model path currently spawned.
    model: Option<String>,

    /// Root entity under the camera-relative sky root.
    root: Option<Entity>,

    /// Shared far-plane additive material for all star meshes.
    material: Option<Handle<billboard::SkyBillboardMaterial>>,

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

    /// Material storage for the star, moon and shadow sky billboards.
    pub(crate) sky_billboards: ResMut<'w, Assets<billboard::SkyBillboardMaterial>>,

    /// Game archive source.
    pub(crate) assets: Option<Res<'w, GameAssets>>,
}

/// Marker for the rotating star layer root.
#[derive(Component)]
pub(crate) struct StarsRoot;

/// Visibility component of one rotating star layer root.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct StarRootVisibility {
    /// Visibility toggled by star fade alpha and interior sky state.
    visibility: &'static mut Visibility,
}

/// Transform and visibility components of one rotating star layer root.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct StarRootComponents {
    /// Rotation applied around the configured star axis.
    transform: &'static mut Transform,

    /// Visibility toggled by star fade alpha and interior sky state.
    visibility: StarRootVisibility,
}

/// Updates the stars model, fade alpha, tint and rotation each frame.
pub(crate) fn update_stars(
    sky_frame: Res<SkyLookFrame>,
    mut render: StarsRenderAssets,
    mut state: ResMut<StarsState>,
    sky: Query<Entity, With<SkyDome>>,
    mut roots: Query<StarRootComponents, With<StarsRoot>>,
) {
    let look = sky_frame.look_or_neutral();
    update_stars_look(
        &mut render,
        &mut state,
        sky.single().ok(),
        &mut roots,
        &look.stars_look,
        look.image_space.lighting.sky_brightness,
        look.mode.interior,
    );
}

/// Applies one frame's star look, spawning or replacing the model when needed.
fn update_stars_look(
    render: &mut StarsRenderAssets,
    state: &mut StarsState,
    sky_root: Option<Entity>,
    roots: &mut Query<StarRootComponents, With<StarsRoot>>,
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

    apply_stars_look(render, state, roots, look, sky_brightness);
}

/// Applies the resolved fade, rotation and tint to the spawned star root.
fn apply_stars_look(
    render: &mut StarsRenderAssets,
    state: &StarsState,
    roots: &mut Query<StarRootComponents, With<StarsRoot>>,
    look: &StarsLook,
    sky_brightness: f32,
) {
    let Some(root) = state.root else {
        return;
    };
    let Ok(mut star_root) = roots.get_mut(root) else {
        return;
    };

    *star_root.visibility.visibility = if look.alpha.value() > 0.0 {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    star_root.transform.rotation = Quat::from_axis_angle(
        to_bevy_direction(look.rotation.axis).normalize_or_zero(),
        look.rotation.angle.value(),
    );

    if let Some(material) = state.material.as_ref()
        && let Some(mut material) = render.sky_billboards.get_mut(material)
    {
        material.set_base_color(retail_color_scaled_alpha(
            look.tint,
            look.alpha.value(),
            1.0,
        ));
        material.set_sky_brightness(sky_brightness);
    }
}

/// Hides the current star root when it exists.
fn hide_root(root: Option<Entity>, roots: &mut Query<StarRootComponents, With<StarsRoot>>) {
    if let Some(root) = root
        && let Ok(mut star_root) = roots.get_mut(root)
    {
        *star_root.visibility.visibility = Visibility::Hidden;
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
    let radius = crate::sky::dome::scene_radius(&scene);

    if radius <= 0.0 {
        tracing::warn!(model, "stars model has no radius");

        return;
    }

    let scale = SKY_RADIUS / radius;
    let material = render
        .sky_billboards
        .add(billboard::SkyBillboardMaterial::without_texture(
            Color::linear_rgba(1.0, 1.0, 1.0, 0.0),
            billboard::SkyBlendMode::HdrAdditive,
            STAR_DEPTH_BIAS,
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
    material: &Handle<billboard::SkyBillboardMaterial>,
    root: Entity,
) -> bool {
    let mut spawned = false;

    for source_mesh in &scene.meshes {
        let mut vertices = crate::Vertex::from_mesh(source_mesh);

        for vertex in &mut vertices {
            vertex.position = vertex.position.scaled(scale);
            vertex.color = openfnv_core::Rgba::opaque_white();
        }

        let Some(bevy_mesh) =
            mesh_from_vertices(&vertices, &source_mesh.geometry.indices, |color| color)
        else {
            continue;
        };
        let mesh = render.meshes.add(bevy_mesh);
        let texture = star_texture(render, state, source_mesh);

        if let Some(mut material) = render.sky_billboards.get_mut(material) {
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
mod tests;

//! Bevy scene, camera, lighting and sky for the world.

use crate::sky::Sky;
use crate::world_scene::{SceneCache, WorldScene};
use bevy::camera::{Camera3d, PerspectiveProjection, Projection};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::light::{DirectionalLight, GlobalAmbientLight};
use bevy::mesh::Mesh;
use bevy::pbr::{MeshMaterial3d, StandardMaterial};
use bevy::prelude::*;
use bevy::render::render_resource::Face;
use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_data::Rotation;

use crate::SessionHost;
use crate::scene_assets::{
    image_from_dds, material_from_scene, mesh_from_scene, placeholder_image, sky_image, to_bevy,
};

/// Camera vertical field of view in degrees.
const CAMERA_FOV: f32 = 60.0;

/// Camera near plane in world units.
const CAMERA_NEAR: f32 = 5.0;

/// Camera far plane in world units.
const CAMERA_FAR: f32 = 200_000.0;

/// Radius of the sky dome in world units.
const SKY_RADIUS: f32 = 20_000.0;

/// Ambient light brightness in Bevy's physical units.
const AMBIENT_BRIGHTNESS: f32 = 250.0;

/// Ambient light brightness inside a cell, in Bevy's physical units.
const INTERIOR_AMBIENT_BRIGHTNESS: f32 = 1_200.0;

/// Directional light illuminance in Bevy's physical units.
const SUN_ILLUMINANCE: f32 = 12_000.0;

/// The game archives, inserted by the app.
#[derive(Resource)]
pub struct GameAssets {
    /// The archive source.
    pub source: AssetSource,
}

impl GameAssets {
    /// Wraps the game archives as a Bevy resource.
    #[must_use]
    pub const fn new(source: AssetSource) -> Self {
        Self { source }
    }
}

/// Scene entities and assets owned by one cell.
#[derive(Resource, Default)]
struct SceneState {
    /// Center cell the scene was built for.
    cell: Option<FormId>,

    /// Spawned mesh entities.
    entities: Vec<Entity>,

    /// Mesh handles.
    meshes: Vec<Handle<Mesh>>,

    /// Material handles.
    materials: Vec<Handle<StandardMaterial>>,

    /// Image handles.
    images: Vec<Handle<Image>>,

    /// Parsed NIF scenes kept across cell rebuilds.
    scenes: SceneCache,
}

/// A mesh entity owned by the current scene.
#[derive(Component)]
struct SceneEntity;

/// The first-person camera.
#[derive(Component)]
struct PlayerCamera;

/// The sky dome entity.
#[derive(Component)]
struct SkyDome;

/// The shared sky-dome material and gradient image.
#[derive(Resource, Default)]
struct SkyDomeState {
    /// Material handle, once the dome exists.
    material: Option<Handle<StandardMaterial>>,

    /// Current gradient image.
    image: Option<Handle<Image>>,

    /// Palette the current gradient was built from.
    last: Option<Sky>,
}

/// The Bevy scene, camera, light and sky.
pub struct OpenFnvRenderPlugin;

impl Plugin for OpenFnvRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SceneState>()
            .init_resource::<SkyDomeState>()
            .init_resource::<GlobalAmbientLight>()
            .insert_resource(ClearColor(Color::BLACK))
            .add_systems(Startup, (spawn_camera, spawn_light, spawn_sky_dome))
            .add_systems(
                PostUpdate,
                (
                    rebuild_scene,
                    update_camera,
                    update_weather,
                    update_sky_dome,
                )
                    .chain(),
            );
    }
}

/// Spawns the first-person camera.
fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: CAMERA_FOV.to_radians(),
            near: CAMERA_NEAR,
            far: CAMERA_FAR,
            ..PerspectiveProjection::default()
        }),
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        Transform::IDENTITY,
        PlayerCamera,
    ));
}

/// Spawns the sun.
fn spawn_light(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            color: Color::WHITE,
            illuminance: SUN_ILLUMINANCE,
            shadow_maps_enabled: false,
            ..DirectionalLight::default()
        },
        Transform::from_translation(Vec3::ZERO).looking_to(Vec3::new(0.2, -1.0, -0.2), Vec3::Y),
    ));
}

/// Spawns the gradient sky dome.
fn spawn_sky_dome(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut dome: ResMut<SkyDomeState>,
) {
    let image = images.add(placeholder_image());
    let material = materials.add(StandardMaterial {
        base_color_texture: Some(image.clone()),
        unlit: true,
        cull_mode: Some(Face::Front),
        double_sided: true,
        alpha_mode: AlphaMode::Opaque,
        perceptual_roughness: 1.0,
        metallic: 0.0,
        reflectance: 0.0,
        ..StandardMaterial::default()
    });
    let mesh = meshes.add(Sphere::new(SKY_RADIUS).mesh().uv(32, 18));

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material.clone()),
        // Bevy's UV sphere puts its poles on Z; turn them onto world up.
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        SkyDome,
    ));

    dome.material = Some(material);
    dome.image = Some(image);
}

/// Rebuilds the cell scene when the session enters a new cell.
fn rebuild_scene(
    mut commands: Commands,
    mut state: ResMut<SceneState>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    host: Option<Res<SessionHost>>,
    assets: Option<Res<GameAssets>>,
) {
    let (Some(host), Some(assets)) = (host, assets) else {
        return;
    };
    let Some(session) = host.session.as_ref() else {
        return;
    };
    let Some(pose) = session.pose() else {
        return;
    };

    if state.cell == Some(pose.cell) {
        return;
    }

    let span = tracing::trace_span!(
        "rebuild_scene",
        cell = pose.cell.raw(),
        meshes = tracing::field::Empty
    );
    let _enter = span.enter();

    clear_scene(
        &mut commands,
        &mut state,
        &mut meshes,
        &mut materials,
        &mut images,
    );

    let Some(scene) = WorldScene::build(
        session.world(),
        pose.cell,
        &assets.source,
        &mut state.scenes,
    ) else {
        return;
    };
    span.record("meshes", scene.meshes.len());

    spawn_scene(
        &mut commands,
        &mut state,
        &scene,
        &mut meshes,
        &mut materials,
        &mut images,
    );
    state.cell = Some(pose.cell);
}

/// Spawns the meshes and assets for one extracted scene.
fn spawn_scene(
    commands: &mut Commands,
    state: &mut SceneState,
    scene: &WorldScene,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let texture_handles: Vec<Option<Handle<Image>>> = scene
        .textures
        .iter()
        .map(|texture| image_from_dds(texture).map(|image| images.add(image)))
        .collect();

    for data in &scene.meshes {
        let Some(mesh) = mesh_from_scene(data) else {
            continue;
        };
        let mesh_handle = meshes.add(mesh);
        let material = material_from_scene(data, &texture_handles);
        let material_handle = materials.add(material);
        let entity = commands
            .spawn((
                Mesh3d(mesh_handle.clone()),
                MeshMaterial3d(material_handle.clone()),
                Transform::IDENTITY,
                SceneEntity,
            ))
            .id();

        state.entities.push(entity);
        state.meshes.push(mesh_handle);
        state.materials.push(material_handle);
    }

    state.images.extend(texture_handles.into_iter().flatten());
}

/// Despawns the old scene and drops its assets.
fn clear_scene(
    commands: &mut Commands,
    state: &mut SceneState,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    for entity in state.entities.drain(..) {
        commands.entity(entity).despawn();
    }

    for handle in state.meshes.drain(..) {
        meshes.remove(handle.id());
    }

    for handle in state.materials.drain(..) {
        materials.remove(handle.id());
    }

    for handle in state.images.drain(..) {
        images.remove(handle.id());
    }
}

/// Places the camera and sky dome at the session pose.
fn update_camera(
    host: Option<Res<SessionHost>>,
    mut camera: Query<&mut Transform, (With<PlayerCamera>, Without<SkyDome>)>,
    mut dome: Query<&mut Transform, (With<SkyDome>, Without<PlayerCamera>)>,
) {
    let Some(host) = host else {
        return;
    };
    let Some(pose) = host.pose() else {
        return;
    };
    let _span = tracing::trace_span!("update_camera").entered();
    let Ok(mut camera) = camera.single_mut() else {
        return;
    };

    let eye = [
        pose.transform.position.x,
        pose.transform.position.y,
        pose.transform.position.z + pose.eye_height,
    ];
    let look = look_target(eye, pose.transform.rotation);
    let eye = to_bevy(eye);
    let look = to_bevy(look);

    camera.translation = eye.into();
    camera.look_at(look.into(), Vec3::Y);

    if let Ok(mut dome) = dome.single_mut() {
        dome.translation = eye.into();
    }
}

/// Updates the clear colour and lights from the active weather.
fn update_weather(
    host: Option<Res<SessionHost>>,
    mut clear: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun: Query<&mut DirectionalLight>,
) {
    let Some(host) = host else {
        return;
    };
    let Some(session) = host.session.as_ref() else {
        return;
    };
    let _span = tracing::trace_span!("update_weather").entered();
    let sky = active_sky(&host);

    let interior = session
        .world()
        .cell(session.cell())
        .is_some_and(|cell| cell.worldspace().is_none());

    clear.0 = linear_color(sky.fog);
    ambient.color = linear_color(sky.ambient);
    ambient.brightness = if interior {
        INTERIOR_AMBIENT_BRIGHTNESS
    } else {
        AMBIENT_BRIGHTNESS
    };

    if let Ok(mut sun) = sun.single_mut() {
        sun.color = linear_color(sky.sunlight);
        sun.illuminance = SUN_ILLUMINANCE;
    }
}

/// Rebuilds the sky gradient when the weather palette changes.
fn update_sky_dome(
    host: Option<Res<SessionHost>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut dome: ResMut<SkyDomeState>,
) {
    let Some(host) = host else {
        return;
    };
    let _span = tracing::trace_span!("update_sky_dome").entered();
    let sky = active_sky(&host);

    if dome.last == Some(sky) {
        return;
    }

    let texture = images.add(sky_image(sky));

    if let Some(old) = dome.image.replace(texture.clone()) {
        images.remove(old.id());
    }

    if let Some(material) = dome.material.as_ref()
        && let Some(mut material) = materials.get_mut(material)
    {
        material.base_color_texture = Some(texture);
    }

    dome.last = Some(sky);

    if let Some(session) = host.session.as_ref() {
        tracing::debug!(hour = session.game_hour(), "sky palette changed");
    }
}

/// Resolves the active weather sky for the current session.
fn active_sky(host: &SessionHost) -> Sky {
    host.session.as_ref().map_or_else(Sky::neutral, |session| {
        Sky::for_cell(session.world(), session.cell(), session.game_hour())
            .unwrap_or_else(Sky::neutral)
    })
}

/// Returns a linear colour from three channels.
fn linear_color(channels: [f32; 3]) -> Color {
    Color::linear_rgb(channels[0], channels[1], channels[2])
}

/// Returns the point 1000 units along the pose rotation.
fn look_target(eye: [f32; 3], rotation: Rotation) -> [f32; 3] {
    let (yaw_sine, yaw_cosine) = rotation.yaw.sin_cos();
    let (pitch_sine, pitch_cosine) = rotation.pitch.sin_cos();

    [
        eye[0] - yaw_sine * pitch_cosine * 1000.0,
        eye[1] + yaw_cosine * pitch_cosine * 1000.0,
        eye[2] + pitch_sine * 1000.0,
    ]
}

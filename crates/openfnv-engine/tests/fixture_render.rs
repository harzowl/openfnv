//! Offscreen fixture render.
//!
//! Run with `OPENFNV_RENDER_TESTS=1 cargo test -p openfnv-engine --test fixture_render`.
//! Generate the baseline with `OPENFNV_UPDATE_SNAPSHOTS=1` added.

mod support;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bevy::asset::RenderAssetUsages;
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::ecs::observer::On;
use bevy::image::Image;
use bevy::prelude::*;
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat, TextureUsages};
use bevy::render::view::Msaa;
use bevy::window::WindowPlugin;
use bevy::winit::WinitPlugin;
use openfnv_engine::{AssetConversion, LandscapeTextures};
use openfnv_formats::FormId;
use openfnv_formats::asset::AssetSource;
use openfnv_formats::nif::NifMaterial;

use support::{TempData, asset_path, checker_dds, flat_terrain, quad_scene};

/// 256 pixels * 4 bytes is already 256-byte aligned, so readback rows have no padding.
const WIDTH: u32 = 256;
const HEIGHT: u32 = 256;
const MAX_FRAMES: usize = 120;
const FRAME_SLEEP: Duration = Duration::from_millis(16);

const CAMERA_POSITION: Vec3 = Vec3::new(4.0, 3.0, 6.0);
const CAMERA_FOV_DEGREES: f32 = 60.0;
const CAMERA_NEAR: f32 = 0.1;
const CAMERA_FAR: f32 = 100.0;

const CLEAR_COLOR: Color = Color::srgb(0.05, 0.06, 0.08);
const AMBIENT_COLOR: Color = Color::srgb(0.5, 0.6, 0.8);
const AMBIENT_BRIGHTNESS: f32 = 200.0;
const SUN_ILLUMINANCE: f32 = 10_000.0;

const SNAPSHOT_TOLERANCE: f64 = 4.0;

/// Archive-relative path of the checker texture used by both converted objects.
const FIXTURE_TEXTURE: &str = "textures\\fixture.dds";
/// Edge length of the checker texture.
const FIXTURE_TEXTURE_SIDE: u32 = 64;
/// Form ID used by the synthetic landscape texture.
const LANDSCAPE_TEXTURE: u32 = 0x0000_0300;
/// Half the width of the NIF quad, in NIF units.
/// NIF shape lift off the cell floor, in NIF units.
const NIF_LIFT: f32 = 1.5;
/// The terrain is one cell wide, so scale it down to fit the fixture camera.
const TERRAIN_SCALE: f32 = 0.002;
/// Terrain height below the NIF quad.
const TERRAIN_HEIGHT: f32 = -1.5;

type Capture = Arc<Mutex<Option<Vec<u8>>>>;

#[derive(Resource, Clone, Default)]
struct Captured {
    data: Capture,
}

#[test]
fn fixture_render() {
    if std::env::var_os("OPENFNV_RENDER_TESTS").is_none() {
        eprintln!("set OPENFNV_RENDER_TESTS=1 to run the offscreen render test");
        return;
    }

    let mut app = build_app();
    let data = render(&mut app);
    compare(&data);
}

fn build_app() -> App {
    let captured = Captured::default();
    let sink = captured.data.clone();

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: None,
                ..default()
            })
            .disable::<bevy::log::LogPlugin>()
            // Winit builds an event loop as soon as the plugin is added, which needs a display.
            .disable::<WinitPlugin>(),
    )
    .add_plugins(openfnv_engine::ConversionPlugin)
    .insert_resource(ClearColor(CLEAR_COLOR))
    .insert_resource(captured);

    app.add_observer(move |event: On<ReadbackComplete>| {
        if let Ok(mut data) = sink.lock() {
            *data = Some(event.data.clone());
        }
    });

    app.finish();
    scene(&mut app);
    app
}

fn scene(app: &mut App) {
    let data = TempData::new();
    data.write(FIXTURE_TEXTURE, &checker_dds(FIXTURE_TEXTURE_SIDE));
    let source = data.source();
    let target = target_image(app);

    spawn_converted(app, &source);
    spawn_camera(app, target);
    spawn_light(app);
}

fn spawn_converted(app: &mut App, source: &AssetSource) {
    let path = asset_path(FIXTURE_TEXTURE);
    let nif = quad_scene(
        NifMaterial {
            base_texture: Some(FIXTURE_TEXTURE.to_string()),
            ..default()
        },
        NIF_LIFT,
    );
    let terrain = flat_terrain(FormId::from_raw(LANDSCAPE_TEXTURE));
    let mut textures = LandscapeTextures::default();
    textures.insert(FormId::from_raw(LANDSCAPE_TEXTURE), FIXTURE_TEXTURE);

    app.world_mut()
        .resource_scope::<AssetConversion, _>(|world, mut conversion| {
            spawn_with_conversion(
                world,
                &mut conversion,
                &path,
                &nif,
                &terrain,
                &textures,
                source,
            );
        });
}

fn spawn_with_conversion(
    world: &mut World,
    conversion: &mut AssetConversion,
    path: &openfnv_formats::asset::AssetPath,
    nif: &openfnv_formats::nif::NifScene,
    terrain: &openfnv_formats::terrain::Terrain,
    textures: &LandscapeTextures,
    source: &AssetSource,
) {
    world.resource_scope::<Assets<Mesh>, _>(|world, mut meshes| {
        world.resource_scope::<Assets<StandardMaterial>, _>(|world, mut materials| {
            world.resource_scope::<Assets<Image>, _>(|world, mut images| {
                let nif = conversion.convert_nif(
                    path,
                    nif,
                    source,
                    &mut meshes,
                    &mut materials,
                    &mut images,
                );
                let terrain = conversion.convert_terrain(
                    terrain,
                    textures,
                    source,
                    &mut meshes,
                    &mut materials,
                    &mut images,
                );
                spawn_nif(world, &nif);
                spawn_terrain(world, &terrain);
            });
        });
    });
}

fn spawn_nif(world: &mut World, nif: &openfnv_engine::ConvertedNif) {
    for root in &nif.roots {
        spawn_entity(world, root, None);
    }
}

fn spawn_entity(
    world: &mut World,
    node: &openfnv_engine::ConvertedEntity,
    parent: Option<Entity>,
) -> Entity {
    let mut entity = world.spawn(node.transform);

    if let Some(mesh) = &node.mesh {
        entity.insert((
            Mesh3d(mesh.mesh.clone()),
            MeshMaterial3d(mesh.material.handle.clone()),
        ));
    }

    if let Some(parent) = parent {
        entity.insert(ChildOf(parent));
    }

    let id = entity.id();
    for child in &node.children {
        spawn_entity(world, child, Some(id));
    }

    id
}

fn spawn_terrain(world: &mut World, terrain: &openfnv_engine::ConvertedTerrain) {
    let transform =
        Transform::from_xyz(0.0, TERRAIN_HEIGHT, 0.0).with_scale(Vec3::splat(TERRAIN_SCALE));

    for quadrant in &terrain.quadrants {
        world.spawn((
            Mesh3d(quadrant.mesh.clone()),
            MeshMaterial3d(quadrant.material.clone()),
            transform,
        ));
    }
}

fn target_image(app: &mut App) -> Handle<Image> {
    let mut images = app.world_mut().resource_mut::<Assets<Image>>();
    let mut image = Image::new_fill(
        Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );

    image.texture_descriptor.usage |= TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC;
    images.add(image)
}

fn spawn_camera(app: &mut App, target: Handle<Image>) {
    app.world_mut().spawn((
        Camera3d::default(),
        Camera::default(),
        Msaa::Off,
        Tonemapping::AcesFitted,
        RenderTarget::Image(ImageRenderTarget {
            handle: target.clone(),
            scale_factor: 1.0,
        }),
        AmbientLight {
            color: AMBIENT_COLOR,
            brightness: AMBIENT_BRIGHTNESS,
            ..default()
        },
        Projection::Perspective(PerspectiveProjection {
            fov: CAMERA_FOV_DEGREES.to_radians(),
            near: CAMERA_NEAR,
            far: CAMERA_FAR,
            ..default()
        }),
        Transform::from_translation(CAMERA_POSITION).looking_at(Vec3::ZERO, Vec3::Y),
        Readback::texture(target),
    ));
}

fn spawn_light(app: &mut App) {
    app.world_mut().spawn((
        DirectionalLight {
            illuminance: SUN_ILLUMINANCE,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.6, -0.4, 0.0)),
    ));
}

fn render(app: &mut App) -> Vec<u8> {
    for _ in 0..MAX_FRAMES {
        app.update();
        std::thread::sleep(FRAME_SLEEP);
    }

    let data = app
        .world()
        .resource::<Captured>()
        .data
        .lock()
        .ok()
        .and_then(|mut data| data.take())
        .unwrap_or_else(|| panic!("readback did not complete"));

    if std::env::var_os("OPENFNV_DEBUG").is_some() {
        debug_stats(&data);
    }

    data
}

fn debug_stats(data: &[u8]) {
    let min = data.iter().copied().min().unwrap_or(0);
    let max = data.iter().copied().max().unwrap_or(0);
    let pixels = data.len() / 4;
    let avg = |index: usize| {
        data.chunks_exact(4)
            .map(|pixel| u64::from(pixel[index]))
            .sum::<u64>()
            / pixels as u64
    };
    let bright = data
        .chunks_exact(4)
        .filter(|pixel| pixel[0] > 200 && pixel[1] > 200 && pixel[2] > 200)
        .count();

    eprintln!(
        "readback len={} min={min} max={max} avg=({},{},{}) bright={bright} first={:?}",
        data.len(),
        avg(0),
        avg(1),
        avg(2),
        &data[..16.min(data.len())]
    );
}

fn compare(data: &[u8]) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/fixture.png");

    if std::env::var_os("OPENFNV_UPDATE_SNAPSHOTS").is_some() {
        if let Err(error) = image::save_buffer(&path, data, WIDTH, HEIGHT, image::ColorType::Rgba8)
        {
            panic!("could not write {}: {error}", path.display());
        }
        return;
    }

    let baseline = match image::open(&path) {
        Ok(image) => image.to_rgba8(),
        Err(error) => panic!(
            "missing baseline {}: {error}; run with OPENFNV_UPDATE_SNAPSHOTS=1",
            path.display()
        ),
    };

    let expected = baseline.as_raw();
    assert_eq!(expected.len(), data.len(), "baseline size differs");

    let diff: u64 = data
        .iter()
        .zip(expected)
        .map(|(actual, expected)| u64::from(actual.abs_diff(*expected)))
        .sum();
    let mean = diff as f64 / data.len() as f64;

    assert!(
        mean <= SNAPSHOT_TOLERANCE,
        "fixture render differs: mean absolute error {mean:.2}"
    );
}

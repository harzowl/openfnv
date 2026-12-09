//! Offscreen fixture render.
//!
//! Run with `OPENFNV_RENDER_TESTS=1 cargo test -p openfnv-engine --test fixture_render`.
//! Generate the baseline with `OPENFNV_UPDATE_SNAPSHOTS=1` added.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use bevy::asset::RenderAssetUsages;
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::ecs::observer::On;
use bevy::image::Image;
use bevy::mesh::Indices;
use bevy::prelude::*;
use bevy::render::gpu_readback::{Readback, ReadbackComplete};
use bevy::render::render_resource::{
    Extent3d, PrimitiveTopology, TextureDimension, TextureFormat, TextureUsages,
};
use bevy::render::view::Msaa;
use bevy::window::WindowPlugin;
use bevy::winit::WinitPlugin;

/// 256 pixels * 4 bytes is already 256-byte aligned, so readback rows have no padding.
const WIDTH: u32 = 256;
const HEIGHT: u32 = 256;
const MAX_FRAMES: usize = 120;
const FRAME_SLEEP: Duration = Duration::from_millis(16);

const CHECKER_CELL: u32 = 16;
const CHECKER_LIGHT: u8 = 220;
const CHECKER_DARK: u8 = 40;

const PLANE_HALF_SIZE: f32 = 5.0;
const CUBE_SIZE: f32 = 1.0;

const CAMERA_POSITION: Vec3 = Vec3::new(4.0, 3.0, 6.0);
const CAMERA_FOV_DEGREES: f32 = 60.0;
const CAMERA_NEAR: f32 = 0.1;
const CAMERA_FAR: f32 = 100.0;

const CLEAR_COLOR: Color = Color::srgb(0.05, 0.06, 0.08);
const AMBIENT_COLOR: Color = Color::srgb(0.5, 0.6, 0.8);
const AMBIENT_BRIGHTNESS: f32 = 200.0;
const SUN_ILLUMINANCE: f32 = 10_000.0;
const CUBE_COLOR: Color = Color::srgb(0.9, 0.1, 0.1);

const SNAPSHOT_TOLERANCE: f64 = 4.0;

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
    let target = target_image(app);
    let material = checker_material(app);
    let cube_material = color_material(app, CUBE_COLOR);

    spawn_objects(app, material, cube_material);
    spawn_camera(app, target);
    spawn_light(app);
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

fn checker_material(app: &mut App) -> Handle<StandardMaterial> {
    let texture = {
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        images.add(checker())
    };

    let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
    materials.add(StandardMaterial {
        base_color_texture: Some(texture),
        perceptual_roughness: 0.9,
        ..default()
    })
}

fn color_material(app: &mut App, color: Color) -> Handle<StandardMaterial> {
    let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
    materials.add(color)
}

fn spawn_objects(
    app: &mut App,
    material: Handle<StandardMaterial>,
    cube_material: Handle<StandardMaterial>,
) {
    let terrain = {
        let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
        meshes.add(terrain_mesh())
    };

    let cube = {
        let mut meshes = app.world_mut().resource_mut::<Assets<Mesh>>();
        meshes.add(Cuboid::new(CUBE_SIZE, CUBE_SIZE, CUBE_SIZE))
    };

    app.world_mut().spawn((
        Mesh3d(terrain),
        MeshMaterial3d(material),
        Transform::default(),
    ));

    app.world_mut().spawn((
        Mesh3d(cube),
        MeshMaterial3d(cube_material),
        Transform::from_xyz(0.0, CUBE_SIZE / 2.0, 0.0),
    ));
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

fn checker() -> Image {
    let mut pixels = vec![0u8; (WIDTH * HEIGHT * 4) as usize];

    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let lit = (x / CHECKER_CELL + y / CHECKER_CELL).is_multiple_of(2);
            let value = if lit { CHECKER_LIGHT } else { CHECKER_DARK };
            let index = ((y * WIDTH + x) * 4) as usize;
            pixels[index] = value;
            pixels[index + 1] = value;
            pixels[index + 2] = value;
            pixels[index + 3] = 255;
        }
    }

    Image::new(
        Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn terrain_mesh() -> Mesh {
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );

    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-PLANE_HALF_SIZE, 0.0, -PLANE_HALF_SIZE],
            [PLANE_HALF_SIZE, 0.0, -PLANE_HALF_SIZE],
            [-PLANE_HALF_SIZE, 0.0, PLANE_HALF_SIZE],
            [PLANE_HALF_SIZE, 0.0, PLANE_HALF_SIZE],
        ],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 1.0, 0.0]; 4]);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]],
    );
    // Counter-clockwise from above, so the plane is not back-face culled.
    mesh.insert_indices(Indices::U32(vec![0, 2, 1, 1, 2, 3]));

    mesh
}

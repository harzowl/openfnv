//! The first retail frame.

use std::path::Path;

use openfnv_assets::AssetSource;
use openfnv_formats_esm::PluginSet;
use openfnv_loader::Loader;
use openfnv_world::{DEFAULT_CELL_RADIUS, World};

use crate::{Camera, Frame, Gpu, RenderTarget, Renderer, WorldScene};

/// The Goodsprings cell FormID.
const GOODSPRINGS: u32 = 0x000d_aebb;

/// The capture width.
const WIDTH: u32 = 1280;

/// The capture height.
const HEIGHT: u32 = 720;

fn goodsprings_world() -> Option<(World, AssetSource, openfnv_world::CellHandle)> {
    let path = openfnv_test_support::game_data_file("FalloutNV.esm")?;
    let data_dir = path.parent()?.to_path_buf();
    let set = PluginSet::open([path]).ok()?;
    let mut world = World::new();

    Loader::load_set(&set, &mut world).ok()?;

    let assets = AssetSource::open(&data_dir).ok()?;
    let cell = world.cell_by_id(openfnv_core::FormId::from_raw(GOODSPRINGS))?;

    Some((world, assets, cell))
}

#[test]
fn renders_goodsprings_frame_when_available() {
    let Some((world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let Some(gpu) = Gpu::headless() else {
        return;
    };
    let scene = WorldScene::build(
        gpu.device(),
        gpu.queue(),
        &world,
        openfnv_core::FormId::from_raw(GOODSPRINGS),
        &assets,
    )
    .expect("scene");

    assert_eq!(scene.terrain, 4);
    assert!(scene.meshes.len() > 10, "too few static meshes");
    assert!(scene.textures.len() > 1, "no static texture resolved");
    assert!(scene.textured > 0, "no textured draw");
    assert!(scene.skipped < 20, "{} models failed", scene.skipped);

    let draws = scene.draws();
    let camera = Camera::new(
        [-70_500.0, 500.0, 9_400.0],
        [-73_000.0, 1_900.0, 8_600.0],
        WIDTH as f32 / HEIGHT as f32,
    );
    let target = RenderTarget::new(gpu.device(), WIDTH, HEIGHT);
    let mut renderer = Renderer::new(gpu.device());

    renderer.render(
        gpu.device(),
        gpu.queue(),
        &target,
        Frame {
            camera: &camera,
            light_direction: [0.2, 0.2, -1.0],
            sky: None,
        },
        &draws,
    );

    let pixels = target.read(gpu.device(), gpu.queue());

    assert_coverage(&pixels);
    write_ppm(&pixels);
}

/// Checks that lit pixels cover a meaningful part of the frame.
fn assert_coverage(pixels: &[u8]) {
    let lit = pixels
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|pixel| pixel[0] > 8 || pixel[1] > 8 || pixel[2] > 8)
        .count();
    let coverage = lit as f32 / (WIDTH * HEIGHT) as f32;

    assert!(coverage > 0.1, "frame covers {coverage}");
}

/// Writes a PPM when a capture directory is configured.
fn write_ppm(pixels: &[u8]) {
    let Some(directory) = std::env::var_os("OPENFNV_CAPTURE_DIR") else {
        return;
    };
    let mut ppm = format!("P6\n{WIDTH} {HEIGHT}\n255\n").into_bytes();

    for pixel in pixels.as_chunks::<4>().0 {
        ppm.extend_from_slice(&pixel[..3]);
    }

    let path = Path::new(&directory).join("goodsprings-frame.ppm");
    std::fs::write(path, ppm).expect("write capture");
}

#[test]
fn builds_static_colliders_for_goodsprings() {
    let Some((world, assets, cell)) = goodsprings_world() else {
        return;
    };
    let colliders = crate::static_colliders(&world, cell, &assets);

    assert!(colliders.len() > 100, "{}", colliders.len());
    assert!(colliders.iter().any(|collider| matches!(
        collider,
        crate::StaticCollider::Trimesh { indices, .. } if !indices.is_empty()
    )));

    let around = crate::static_colliders_around(&world, cell, DEFAULT_CELL_RADIUS, &assets);

    assert!(around.len() > colliders.len(), "{}", around.len());
    assert!(around.len() > 400, "{}", around.len());
}

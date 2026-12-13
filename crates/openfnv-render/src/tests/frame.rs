//! Camera and frame tests.

use openfnv_formats_nif::Material;

use super::rgba_dds;
use crate::{
    Camera, DrawCall, Frame, Gpu, GpuMesh, PipelineKey, RenderMaterial, RenderTarget, Renderer,
    Sky, Vertex,
};

#[test]
fn projects_points_through_the_camera() {
    let camera = Camera::new([0.0, 0.0, 10.0], [0.0, 0.0, 0.0], 1.0);
    let origin = crate::transform(&camera.view_projection(), [0.0, 0.0, 0.0]);

    assert!(origin[3] > 0.0);
    assert!(origin[0].abs() < 1e-5);
    assert!(origin[1].abs() < 1e-5);

    let depth = origin[2] / origin[3];

    assert!((0.0..1.0).contains(&depth), "{depth}");

    let behind = crate::transform(&camera.view_projection(), [0.0, 0.0, 20.0]);

    assert!(behind[3] < 0.0);
}

#[test]
fn renders_a_lit_triangle() {
    let Some(gpu) = Gpu::headless() else {
        return;
    };

    let vertices = [
        Vertex {
            position: [-2.0, -2.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [0.0, 0.0],
            color: [1.0; 4],
        },
        Vertex {
            position: [2.0, -2.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [1.0, 0.0],
            color: [1.0; 4],
        },
        Vertex {
            position: [0.0, 2.0, 0.0],
            normal: [0.0, 0.0, 1.0],
            uv: [0.5, 1.0],
            color: [1.0; 4],
        },
    ];
    let mesh = GpuMesh::from_parts(gpu.device(), &vertices, &[0, 1, 2]).expect("mesh");
    let texture = gpu.upload_texture(&rgba_dds(1, 1)).expect("texture");
    let camera = Camera::new([0.0, 0.0, 10.0], [0.0, 0.0, 0.0], 1.0);
    let key = PipelineKey::from_render(&RenderMaterial::from_nif(&Material::default()));
    let pixels = render(
        &gpu,
        64,
        &camera,
        None,
        &[DrawCall {
            mesh: &mesh,
            texture: &texture,
            key,
        }],
    );
    let center = ((32 * 64) + 32) * 4;

    assert!(pixels[center] > 200, "{:?}", &pixels[center..center + 4]);
    assert!(pixels[center + 1] > 200);
    assert!(pixels[center + 2] > 200);
}

#[test]
fn clears_a_target_without_draws() {
    let Some(gpu) = Gpu::headless() else {
        return;
    };

    let camera = Camera::new([0.0, 0.0, 10.0], [0.0, 0.0, 0.0], 1.0);
    let pixels = render(&gpu, 8, &camera, None, &[]);

    assert_eq!(&pixels[..4], &[0, 0, 0, 255]);
}

#[test]
fn draws_a_sky_gradient() {
    let Some(gpu) = Gpu::headless() else {
        return;
    };

    let camera = Camera::first_person([0.0, 0.0, 10.0], [0.0, 100.0, 10.0], 1.0);
    let sky = Sky {
        upper: [0.03, 0.06, 0.24],
        horizon: [0.72, 0.80, 0.88],
        lower: [0.18, 0.16, 0.28],
        fog: [0.72, 0.80, 0.88],
        ambient: [0.25; 3],
        sunlight: [0.75; 3],
    };

    let pixels = render(&gpu, 64, &camera, Some(sky), &[]);
    let row = |y: usize| {
        let start = ((y * 64) + 32) * 4;

        [pixels[start], pixels[start + 1], pixels[start + 2]]
    };
    let top = row(0);
    let middle = row(32);
    let bottom = row(63);

    assert_ne!(top, bottom, "{top:?} {bottom:?}");
    assert!(middle[0] > 180, "{middle:?}");
    assert!(top[2] > top[0], "{top:?}");
}

/// Renders one frame and returns the RGBA pixels.
fn render(
    gpu: &Gpu,
    size: u32,
    camera: &Camera,
    sky: Option<Sky>,
    draws: &[DrawCall<'_>],
) -> Vec<u8> {
    let mut renderer = Renderer::new(gpu.device());
    let target = RenderTarget::new(gpu.device(), size, size);

    renderer.render(
        gpu.device(),
        gpu.queue(),
        &target,
        Frame {
            camera,
            light_direction: [0.0, 0.0, -1.0],
            sky,
        },
        draws,
    );

    target.read(gpu.device(), gpu.queue())
}

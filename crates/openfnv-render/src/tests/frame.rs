//! Camera and frame tests.

use openfnv_formats_nif::Material;

use super::rgba_dds;
use crate::{
    Camera, DrawCall, Gpu, GpuMesh, PipelineKey, RenderMaterial, RenderTarget, Renderer, Vertex,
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
    let mut renderer = Renderer::new(gpu.device());
    let target = RenderTarget::new(gpu.device(), 64, 64);
    let camera = Camera::new([0.0, 0.0, 10.0], [0.0, 0.0, 0.0], 1.0);
    let key = PipelineKey::from_render(&RenderMaterial::from_nif(&Material::default()));

    renderer.render(
        gpu.device(),
        gpu.queue(),
        &target,
        &camera,
        [0.0, 0.0, -1.0],
        &[DrawCall {
            mesh: &mesh,
            texture: &texture,
            key,
        }],
    );

    let pixels = target.read(gpu.device(), gpu.queue());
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

    let mut renderer = Renderer::new(gpu.device());
    let target = RenderTarget::new(gpu.device(), 8, 8);
    let camera = Camera::new([0.0, 0.0, 10.0], [0.0, 0.0, 0.0], 1.0);

    renderer.render(
        gpu.device(),
        gpu.queue(),
        &target,
        &camera,
        [0.0, 0.0, -1.0],
        &[],
    );

    let pixels = target.read(gpu.device(), gpu.queue());

    assert_eq!(&pixels[..4], &[0, 0, 0, 255]);
}

use super::*;

#[test]
fn carries_tint_transition_and_scroll() {
    let mut material = SkyCloudMaterial::new(-1_000_000.0);

    material.set_tint(openfnv_core::Rgb::new(0.25, 0.5, 0.75));
    material.set_transition(0.4);
    material.set_scroll(0.125);
    material.set_sky_brightness(0.88);

    assert_eq!(material.uniform.tint, Vec4::new(0.25, 0.5, 0.75, 1.0));
    assert!((material.uniform.params.x - 0.4).abs() < 1e-6);
    assert!((material.uniform.params.y - 0.125).abs() < 1e-6);
    assert!((material.uniform.params.z - 0.88).abs() < 1e-6);
    assert_eq!(material.alpha_mode(), AlphaMode::Blend);
    assert_eq!(material.depth_bias(), -1_000_000.0);
}

#[test]
fn shader_writes_far_plane_depth() {
    let source = include_str!("../../cloud.wesl");

    assert!(source.contains("@builtin(frag_depth) depth: f32"));
    assert!(source.contains("output.depth = 0.0;"));
}

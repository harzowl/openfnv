use super::*;
use openfnv_core::{Rgb, Rgba};

#[test]
fn retail_colors_decode_from_srgb_to_linear() {
    let decoded = srgb_rgba(Rgba::new(0.5, 1.0, 0.0, 0.25));

    assert!((decoded.red - 0.214_041_14).abs() < 1e-6, "{decoded:?}");
    assert!((decoded.green - 1.0).abs() < 1e-6);
    assert!(decoded.blue.abs() < 1e-6);
    assert!((decoded.alpha - 0.25).abs() < 1e-6);

    let color = retail_color(Rgb::new(0.5, 1.0, 0.0));
    assert!((color.to_linear().red - 0.214_041_14).abs() < 1e-6);
    assert!((color.to_linear().green - 1.0).abs() < 1e-6);

    let scaled = retail_color_scaled_alpha(Rgb::new(0.5, 1.0, 0.0), 0.25, 0.5);
    assert!((scaled.to_linear().red - 0.050_876_2).abs() < 1e-6);
    assert!((scaled.to_linear().green - 0.214_041_14).abs() < 1e-6);
    assert!((scaled.alpha() - 0.25).abs() < 1e-6);

    assert_eq!(
        scale_color(Rgba::new(0.25, 0.5, 1.0, 0.75), 0.5),
        Rgba::new(0.125, 0.25, 0.5, 0.75)
    );
}

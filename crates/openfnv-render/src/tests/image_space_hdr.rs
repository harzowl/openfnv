//! HDR exposure bound tests.

use crate::image_space::bloom::hdr_exposure;

#[test]
fn hdr_exposure_brightens_dark_views_and_darkens_bright_views() {
    assert!((hdr_exposure(0.35, 1.4) - 2.0).abs() < 1e-6);
    assert!((hdr_exposure(0.7, 1.4) - 2.0).abs() < 1e-6);
    assert!((hdr_exposure(1.0, 1.4) - 1.4).abs() < 1e-6);
    assert!((hdr_exposure(1.4, 1.4) - 1.0).abs() < 1e-6);
    assert!((hdr_exposure(1.75, 1.4) - 0.8).abs() < 1e-6);
    assert!((hdr_exposure(100.0, 1.4) - 0.5).abs() < 1e-6);
}

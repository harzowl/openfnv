use super::*;

#[test]
fn glare_scale_ramps_and_culls_smoothly() {
    assert!((next_glare_scale(0.0, 0.0, 0.1, 0.25).expect("ramp") - 0.1).abs() < 1e-6);
    assert!((next_glare_scale(0.95, 0.0, 0.1, 0.25).expect("clamp") - 1.0).abs() < 1e-6);
    assert!((next_glare_scale(0.4, 1.0, 0.1, 0.25).expect("fade") - 0.3).abs() < 1e-6);
    assert_eq!(next_glare_scale(0.3, 1.0, 0.1, 0.25), None);
    assert_eq!(next_glare_scale(0.2, 1.0, 0.1, 0.25), None);
}

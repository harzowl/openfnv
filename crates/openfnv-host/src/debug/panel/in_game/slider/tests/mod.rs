use super::*;

#[test]
fn slider_values_snap_to_step_and_clamp() {
    assert_eq!(value_from_fraction(0.0, 50.0, 1000.0, 0.5), 50.0);
    assert_eq!(value_from_fraction(1.0, 50.0, 1000.0, 0.5), 1000.0);
    assert!((value_from_fraction(0.5, 50.0, 1000.0, 0.5) - 525.0).abs() < 1e-6);
    assert_eq!(value_from_fraction(2.0, 50.0, 1000.0, 0.5), 1000.0);
}

#[test]
fn clock_slider_formats_hours_and_minutes() {
    assert_eq!(format_value(10.5, 0.25, UiFormat::Clock), "10:30");
    assert_eq!(format_value(24.0, 0.25, UiFormat::Clock), "00:00");
    assert_eq!(format_value(308.0, 0.5, UiFormat::Number), "308.0");
}

#[test]
fn slider_fractions_are_clamped() {
    assert_eq!(fraction_from_value(50.0, 50.0, 1000.0), 0.0);
    assert_eq!(fraction_from_value(1000.0, 50.0, 1000.0), 1.0);
    assert_eq!(fraction_from_value(2000.0, 50.0, 1000.0), 1.0);
}

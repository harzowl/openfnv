use super::*;

#[test]
fn interior_uses_cell_colours_without_scaling() {
    let lighting = saloon_lighting();
    let sky = Sky::interior(Some(lighting));

    assert_eq!(sky.ambient, color(lighting.ambient));
    assert_eq!(sky.sunlight, color(lighting.directional));
    assert_eq!(sky.fog, color(lighting.fog));
    assert!(sky.ambient[2] > sky.ambient[0]);
}

#[test]
fn interior_fog_reads_cell_distances_and_power() {
    let fog = InteriorFog::from_lighting(Some(saloon_lighting()));

    assert_eq!((fog.near, fog.far, fog.power), (64.0, 3750.0, 1.25));
    assert!(fog.color[2] > fog.color[0]);
}

#[test]
fn interior_fog_applies_retail_limits_and_defaults() {
    let mut value = saloon_lighting();
    value.fog_far = 0.0;
    value.fog_near = 0.0;
    value.fog_power = 0.0;

    let fog = InteriorFog::from_lighting(Some(value));

    assert_eq!(fog.far, 163_840.0);
    assert!((fog.near - 163_840.0 * 0.17).abs() < 0.01);
    assert_eq!(fog.power, 1.0);

    let mut value = saloon_lighting();
    value.fog_near = 5000.0;

    let fog = InteriorFog::from_lighting(Some(value));

    assert!((fog.near - 3750.0 * 0.17).abs() < 0.01);
    assert_eq!(fog.far, 3750.0);
}

#[test]
fn interior_without_lighting_keeps_neutral_fallback() {
    let sky = Sky::interior(None);
    let fog = InteriorFog::from_lighting(None);

    assert_eq!(sky.ambient, [0.25; 3]);
    assert_eq!(sky.sunlight, [0.75; 3]);
    assert_eq!(sky.fog, [0.0; 3]);
    assert_eq!(fog.color, [0.0; 3]);
    assert_eq!(fog.far, 163_840.0);
    assert_eq!(fog.power, 1.0);
}

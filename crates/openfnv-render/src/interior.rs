//! Interior cell lighting and distance fog from `XCLL`.

use openfnv_data::CellLighting;

use crate::sky::{Sky, color};

/// Retail far-fog limit and fallback distance from the interior sky path.
const DEFAULT_FOG_DISTANCE: f32 = 163_840.0;

/// Share of the far distance used for the near plane when near is invalid.
const NEAR_FOG_FACTOR: f32 = 0.17;

/// Interior distance-fog values resolved from `XCLL`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct InteriorFog {
    /// Fog colour as normalized retail channel values.
    pub(crate) color: [f32; 3],

    /// Distance where fog begins, in world units.
    pub(crate) near: f32,

    /// Distance where fog is fully opaque, in world units.
    pub(crate) far: f32,

    /// Falloff exponent applied to the normalised fog distance.
    pub(crate) power: f32,
}

impl InteriorFog {
    /// Resolves the cell's fog with the retail validity rules and fallbacks.
    ///
    /// A far distance outside `(0, 163840]` becomes 163840. A near distance
    /// that is non-positive or beyond far becomes 17 percent of far. Without
    /// cell lighting the fog keeps the neutral black fallback colour.
    #[must_use]
    pub(crate) fn from_lighting(lighting: Option<CellLighting>) -> Self {
        let Some(lighting) = lighting else {
            return Self::fallback();
        };
        let mut far = lighting.fog_far;

        if !far.is_finite() || far <= 0.0 || far > DEFAULT_FOG_DISTANCE {
            far = DEFAULT_FOG_DISTANCE;
        }

        let mut near = lighting.fog_near;

        if !near.is_finite() || near <= 0.0 || near > far {
            near = far * NEAR_FOG_FACTOR;
        }

        let power = if lighting.fog_power.is_finite() && lighting.fog_power > 0.0 {
            lighting.fog_power
        } else {
            1.0
        };

        Self {
            color: color(lighting.fog),
            near,
            far,
            power,
        }
    }

    /// Neutral fallback used when a cell has no `XCLL`.
    fn fallback() -> Self {
        let far = DEFAULT_FOG_DISTANCE;

        Self {
            color: [0.0; 3],
            near: far * NEAR_FOG_FACTOR,
            far,
            power: 1.0,
        }
    }
}

impl Sky {
    /// Returns the interior sky from the cell lighting.
    ///
    /// Without cell lighting the fog turns black while ambient and sunlight
    /// keep their neutral values.
    #[must_use]
    pub fn interior(lighting: Option<CellLighting>) -> Self {
        let fog = InteriorFog::from_lighting(lighting);
        let Some(lighting) = lighting else {
            return Self {
                upper: [0.0; 3],
                horizon: [0.0; 3],
                lower: [0.0; 3],
                fog: fog.color,
                ambient: [0.25; 3],
                sunlight: [0.75; 3],
                stars: [0.0; 3],
            };
        };

        Self {
            upper: fog.color,
            horizon: fog.color,
            lower: fog.color,
            fog: fog.color,
            ambient: color(lighting.ambient),
            sunlight: color(lighting.directional),
            stars: [0.0; 3],
        }
    }
}

/// Returns the Prospector Saloon's `XCLL` values for renderer tests.
#[cfg(test)]
pub(crate) fn saloon_lighting() -> CellLighting {
    use openfnv_data::WeatherColor;

    CellLighting {
        ambient: WeatherColor {
            red: 30,
            green: 41,
            blue: 77,
            alpha: 0,
        },
        directional: WeatherColor {
            red: 26,
            green: 32,
            blue: 49,
            alpha: 0,
        },
        fog: WeatherColor {
            red: 55,
            green: 55,
            blue: 94,
            alpha: 0,
        },
        fog_near: 64.0,
        fog_far: 3750.0,
        directional_xy: 0,
        directional_z: 250,
        directional_fade: 1.0,
        fog_clip: 6600.0,
        fog_power: 1.25,
    }
}

#[cfg(test)]
mod tests {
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
}

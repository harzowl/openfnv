//! Interior cell lighting and distance fog from `XCLL`.

use openfnv_core::Rgb;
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
    pub(crate) color: Rgb,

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
            color: Rgb::new(0.0, 0.0, 0.0),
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
            let black = Rgb::new(0.0, 0.0, 0.0);

            return Self {
                upper: black,
                horizon: black,
                lower: black,
                fog: fog.color,
                ambient: Rgb::new(0.25, 0.25, 0.25),
                sunlight: crate::sky::Sky::neutral_sunlight(),
                stars: black,
            };
        };

        Self {
            upper: fog.color,
            horizon: fog.color,
            lower: fog.color,
            fog: fog.color,
            ambient: color(lighting.ambient),
            sunlight: color(lighting.directional),
            stars: Rgb::new(0.0, 0.0, 0.0),
        }
    }
}

/// Returns the Prospector Saloon's `XCLL` values for renderer tests.
#[cfg(test)]
pub(crate) fn saloon_lighting() -> CellLighting {
    use openfnv_data::ByteRgba;

    CellLighting {
        ambient: ByteRgba {
            red: 30,
            green: 41,
            blue: 77,
            alpha: 0,
        },
        directional: ByteRgba {
            red: 26,
            green: 32,
            blue: 49,
            alpha: 0,
        },
        fog: ByteRgba {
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
mod tests;

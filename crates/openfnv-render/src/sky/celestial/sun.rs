//! Directional sunlight and the camera-facing sun billboards.

use bevy::prelude::*;
use openfnv_core::{Direction, Position, Rgb};
use openfnv_data::{CellLighting, Climate, Weather, WeatherSlot};
use openfnv_world::World;

use crate::scene::assets::to_bevy_direction;

mod disc;

use disc::SunDiscOpacity;

/// Engine default for `fSunAlphaTransTime`, absent from the base plugins.
const DEFAULT_SUN_ALPHA_TRANS_TIME: f32 = 2.0;

/// Retail default for `fSunXExtreme` when the setting is absent.
const DEFAULT_SUN_X_EXTREME: f32 = 800.0;

/// Retail default for `fSunYExtreme` when the setting is absent.
const DEFAULT_SUN_Y_EXTREME: f32 = -100.0;

/// Retail default for `fSunZExtreme` when the setting is absent.
const DEFAULT_SUN_Z_EXTREME: f32 = -100.0;

/// `Fallout_default.ini` `[Weather]` half extent of the sun base quad.
const DEFAULT_SUN_BASE_SIZE: f32 = 750.0;

/// `Fallout_default.ini` `[Weather]` half extent of the sun glare quad.
const DEFAULT_SUN_GLARE_SIZE: f32 = 800.0;

/// Retail default for `fSunMinimumGlareScale` when the setting is absent.
const DEFAULT_MINIMUM_GLARE_SCALE: f32 = 0.25;

/// Retail default for `fSunReduceGlareSpeed` when the setting is absent.
const DEFAULT_REDUCE_GLARE_SPEED: f32 = 4.0;

/// Glare texture name that has a non-HDR archive replacement.
const SUN_GLARE_TEXTURE: &str = "Sky\\SunGlare.dds";

/// Non-HDR replacement used when the climate names the default glare map.
const SUN_GLARE_NON_HDR_TEXTURE: &str = "Textures\\Sky\\SunGlareNonHDR.dds";

/// One climate's day boundaries in hours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Timing {
    /// First blended sunrise hour.
    pub(crate) sunrise_begin: f32,

    /// End of the sunrise blend.
    pub(crate) sunrise_end: f32,

    /// Start of the sunset blend.
    pub(crate) sunset_begin: f32,

    /// Last blended sunset hour.
    pub sunset_end: f32,
}

/// Normalized share assigned to the leading state in a blend.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BlendShare {
    /// Share in the normalized zero-to-one range.
    share: f32,
}

impl BlendShare {
    /// Builds a blend share from its leading-state value.
    #[must_use]
    pub(crate) const fn new(share: f32) -> Self {
        Self { share }
    }

    /// Returns the leading-state share.
    #[must_use]
    pub(crate) const fn value(self) -> f32 {
        self.share
    }

    /// Returns the complementary trailing-state share.
    #[must_use]
    pub(crate) const fn inverse(self) -> f32 {
        1.0 - self.share
    }
}

/// Time-slot pair and first-slot weight for one weather blend.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct WeatherBlend {
    /// First slot in the blend.
    pub(crate) first: WeatherSlot,

    /// Second slot in the blend.
    pub(crate) second: WeatherSlot,

    /// Share assigned to the first slot.
    pub(crate) weight: BlendShare,
}

impl WeatherBlend {
    /// Builds a weather blend from its slot pair and weight.
    #[must_use]
    pub(crate) const fn new(first: WeatherSlot, second: WeatherSlot, weight: f32) -> Self {
        Self {
            first,
            second,
            weight: BlendShare::new(weight),
        }
    }
}

/// One current and previous weather pair with its transition share.
pub(crate) struct WeatherMix<'a> {
    /// Weather being blended into.
    pub current: &'a Weather,

    /// Weather blending out, when a transition is active.
    pub previous: Option<&'a Weather>,

    /// Share of the current weather.
    pub percent: BlendShare,
}

/// Disc and glare opacity resolved for the sun at one hour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SunVisibility {
    /// Base disc opacity from the sunrise and sunset transition window.
    pub(crate) disc_alpha: f32,

    /// Glare opacity from the weather glare byte scaled by the disc alpha.
    pub(crate) glare_alpha: f32,
}

/// Billboard extents and glare response resolved from world settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SunBillboardTuning {
    /// Half extent of the sun base quad in retail sky units.
    pub(crate) base_size: f32,

    /// Half extent of the sun glare quad in retail sky units.
    pub(crate) glare_size: f32,

    /// Smallest glare scale before the glare node is culled.
    pub(crate) minimum_glare_scale: f32,

    /// Glare scale change per real second while occlusion changes.
    pub(crate) reduce_glare_speed: f32,
}

/// Sun inputs resolved for the active weather and hour.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SunLook {
    /// Unit direction from the world toward the sun, in game coordinates.
    pub(crate) light: Direction,

    /// Raw sun billboard translation from the retail sky path, in game coordinates.
    pub(crate) billboard: Position,

    /// Blended weather sun colour as normalized retail channel values.
    pub(crate) color: Rgb,

    /// Disc and glare opacity for the sun billboards.
    pub(crate) visibility: SunVisibility,

    /// Climate texture for the sun base quad.
    pub(crate) base_texture: Option<String>,

    /// Climate texture for the sun glare quad.
    pub(crate) glare_texture: Option<String>,

    /// Billboard extents and glare response tuning.
    pub(crate) tuning: SunBillboardTuning,
}

impl SunLook {
    /// Returns the neutral exterior look used when no weather resolves.
    #[must_use]
    pub(crate) fn neutral() -> Self {
        Self {
            light: Direction::z_axis(),
            billboard: Position::from_xz(0.0, 1.0),
            color: crate::sky::Sky::neutral_sunlight(),
            visibility: SunVisibility {
                disc_alpha: 0.0,
                glare_alpha: 0.0,
            },
            base_texture: None,
            glare_texture: None,
            tuning: SunBillboardTuning {
                base_size: DEFAULT_SUN_BASE_SIZE,
                glare_size: DEFAULT_SUN_GLARE_SIZE,
                minimum_glare_scale: DEFAULT_MINIMUM_GLARE_SCALE,
                reduce_glare_speed: DEFAULT_REDUCE_GLARE_SPEED,
            },
        }
    }

    /// Returns an interior look that keeps cell directional lighting but hides the sun billboards.
    #[must_use]
    pub(crate) fn interior(lighting: Option<CellLighting>) -> Self {
        Self {
            light: interior_sun(lighting),
            ..Self::neutral()
        }
    }

    /// Resolves the exterior light, billboard path and visibility for one weather.
    #[must_use]
    pub(crate) fn resolve(
        world: &World,
        climate: &Climate,
        weather: WeatherMix<'_>,
        timing: Timing,
        hour: f32,
        color: Rgb,
    ) -> Self {
        let settings = SunSettings::from_world(world);
        let path = sun_path(hour, timing, &settings);
        let disc_alpha = path.disc.value();
        let current_glare = weather
            .current
            .packed
            .scaled_sun_glare(disc_alpha * weather.percent.value(), 0.0);
        let previous_glare = weather.previous.map_or(0.0, |previous| {
            previous
                .packed
                .scaled_sun_glare(disc_alpha * weather.percent.inverse(), 0.0)
        });
        let glare_alpha = current_glare + previous_glare;

        Self {
            light: path.light,
            billboard: path.billboard,
            color,
            visibility: SunVisibility {
                disc_alpha,
                glare_alpha,
            },
            base_texture: climate.sun_textures.disc.clone(),
            glare_texture: glare_texture(climate),
            tuning: SunBillboardTuning {
                base_size: settings.base_size,
                glare_size: settings.glare_size,
                minimum_glare_scale: settings.minimum_glare_scale,
                reduce_glare_speed: settings.reduce_glare_speed,
            },
        }
    }
}

/// Engine and INI settings read while resolving the sun.
struct SunSettings {
    /// Half width of the east-west sun path.
    x_extreme: f32,

    /// Constant north-south offset of the sun path.
    y_extreme: f32,

    /// Light-only vertical direction used by the directional light.
    z_extreme: f32,

    /// Full width of each sunrise and sunset opacity transition.
    alpha_transition: f32,

    /// Half extent of the sun base quad.
    base_size: f32,

    /// Half extent of the sun glare quad.
    glare_size: f32,

    /// Smallest glare scale before the glare node is culled.
    minimum_glare_scale: f32,

    /// Glare scale change per real second while occlusion changes.
    reduce_glare_speed: f32,
}

impl SunSettings {
    /// Reads settings from the loaded world with the documented retail fallbacks.
    fn from_world(world: &World) -> Self {
        let setting =
            |name: &str, fallback: f32| world.game_setting_float(name).unwrap_or(fallback);

        Self {
            x_extreme: setting("fSunXExtreme", DEFAULT_SUN_X_EXTREME),
            y_extreme: setting("fSunYExtreme", DEFAULT_SUN_Y_EXTREME),
            z_extreme: setting("fSunZExtreme", DEFAULT_SUN_Z_EXTREME),
            alpha_transition: setting("fSunAlphaTransTime", DEFAULT_SUN_ALPHA_TRANS_TIME),
            base_size: DEFAULT_SUN_BASE_SIZE,
            glare_size: DEFAULT_SUN_GLARE_SIZE,
            minimum_glare_scale: setting("fSunMinimumGlareScale", DEFAULT_MINIMUM_GLARE_SCALE),
            reduce_glare_speed: setting("fSunReduceGlareSpeed", DEFAULT_REDUCE_GLARE_SPEED),
        }
    }
}

/// Sun outputs at one game hour.
struct SunPath {
    /// Unit direction toward the sun for the directional light.
    light: Direction,

    /// Raw billboard translation at the sky root.
    billboard: Position,

    /// Base disc opacity at this hour.
    disc: SunDiscOpacity,
}

/// One day or night leg padded by the sun alpha transition.
struct SunWindow {
    /// First padded sunrise hour.
    in_begin: f32,

    /// End of the sunrise fade.
    in_end: f32,

    /// Start of the sunset fade.
    out_begin: f32,

    /// Last padded sunset hour.
    out_end: f32,

    /// Length of the padded day leg.
    span: f32,

    /// Length of the wrapped night leg.
    day_span: f32,
}

impl SunWindow {
    /// Builds the configured sun window, or `None` when it cannot move.
    fn new(timing: Timing, alpha_transition: f32) -> Option<Self> {
        let sunrise = (timing.sunrise_end + timing.sunrise_begin) * 0.5;
        let sunset = (timing.sunset_end + timing.sunset_begin) * 0.5;
        let half_transition = alpha_transition * 0.5;
        let in_begin = sunrise - half_transition;
        let in_end = sunrise + half_transition;
        let out_begin = sunset - half_transition;
        let out_end = sunset + half_transition;
        let span = out_end - in_begin;
        let day_span = 24.0 - span;

        if span.abs() <= f32::EPSILON || day_span.abs() <= f32::EPSILON {
            return None;
        }

        Some(Self {
            in_begin,
            in_end,
            out_begin,
            out_end,
            span,
            day_span,
        })
    }

    /// Returns the horizontal path offset at one hour.
    fn aim(&self, hour: f32, x_extreme: f32) -> f32 {
        if self.in_begin < hour && hour < self.out_end {
            let fraction = (hour - self.in_begin) / self.span;

            (1.0 - 2.0 * fraction) * x_extreme
        } else if hour >= self.out_end {
            let fraction = (hour - self.out_end) / self.day_span;

            (2.0 * fraction - 1.0) * x_extreme
        } else {
            let fraction = (24.0 - self.out_end + hour) / self.day_span;

            (2.0 * fraction - 1.0) * x_extreme
        }
    }

    /// Returns the disc opacity at one hour.
    fn disc_alpha(&self, hour: f32) -> f32 {
        if !(self.in_begin <= hour && hour <= self.out_end) {
            0.0
        } else if self.in_begin < hour && hour < self.in_end {
            (hour - self.in_begin) / (self.in_end - self.in_begin)
        } else if self.out_begin < hour && hour < self.out_end {
            1.0 - (hour - self.out_begin) / (self.out_end - self.out_begin)
        } else {
            1.0
        }
    }
}

/// Computes the light direction, billboard position and disc opacity at one hour.
fn sun_path(hour: f32, timing: Timing, settings: &SunSettings) -> SunPath {
    let Some(window) = SunWindow::new(timing, settings.alpha_transition) else {
        return SunPath {
            light: Direction::z_axis(),
            billboard: Position::new(0.0, settings.y_extreme, settings.x_extreme.abs()),
            disc: SunDiscOpacity::new(0.0),
        };
    };
    let aim = window.aim(hour, settings.x_extreme);
    let billboard = Position::new(
        aim,
        settings.y_extreme,
        settings.x_extreme.abs() - aim.abs(),
    );
    let light = toward_sun(aim, settings.y_extreme, settings.z_extreme);

    SunPath {
        light,
        billboard,
        disc: SunDiscOpacity::new(window.disc_alpha(hour)),
    }
}

/// Builds the unit direction toward the sun from the light vector components.
fn toward_sun(aim: f32, y_extreme: f32, z_extreme: f32) -> Direction {
    let to_sun = Direction::new(aim, -y_extreme, -z_extreme);
    let length = (to_sun.x * to_sun.x + to_sun.y * to_sun.y + to_sun.z * to_sun.z).sqrt();

    if length <= f32::EPSILON {
        Direction::z_axis()
    } else {
        to_sun.scaled(1.0 / length)
    }
}

/// Returns the climate's glare texture path before renderer-mode substitution.
fn glare_texture(climate: &Climate) -> Option<String> {
    climate.sun_textures.glare.clone()
}

/// Replaces the default glare map with its non-HDR variant when HDR is off.
pub(crate) fn resolve_glare_texture(path: &str, hdr: bool) -> String {
    if !hdr && path.eq_ignore_ascii_case(SUN_GLARE_TEXTURE) {
        SUN_GLARE_NON_HDR_TEXTURE.to_string()
    } else {
        path.to_string()
    }
}

/// Computes the interior sun direction from the cell's directional angles.
pub(crate) fn interior_sun(lighting: Option<CellLighting>) -> Direction {
    let (xy, z) = lighting.map_or((0, 0), |lighting| {
        (
            lighting.directional_light.directional_xy,
            lighting.directional_light.directional_z,
        )
    });
    let (sin_z, cos_z) = (z as f32).to_radians().sin_cos();
    let (sin_xy, cos_xy) = (xy as f32).to_radians().sin_cos();
    let light = Direction::new(cos_xy * cos_z, -sin_xy * cos_z, sin_z);
    let length = (light.x * light.x + light.y * light.y + light.z * light.z).sqrt();

    if length <= f32::EPSILON {
        Direction::z_axis()
    } else {
        light.scaled(-1.0 / length)
    }
}

/// Builds the light transform for a game-space direction toward the sun.
pub(crate) fn sun_transform(to_sun: Direction) -> Transform {
    let toward_sun = to_bevy_direction(to_sun);
    let travel = (-toward_sun).normalize_or_zero();
    let direction = if travel.length_squared() > 0.5 {
        travel
    } else {
        Vec3::NEG_Y
    };
    let up = if direction.cross(Vec3::Y).length_squared() > 1.0e-6 {
        Vec3::Y
    } else {
        Vec3::Z
    };

    Transform::from_translation(Vec3::ZERO).looking_to(direction, up)
}

#[cfg(test)]
mod tests;

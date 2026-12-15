//! Directional sunlight and the camera-facing sun billboards.

use bevy::prelude::*;
use openfnv_data::{CellLighting, Climate, Weather};
use openfnv_world::World;

use crate::scene_assets::to_bevy;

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
    pub(crate) sunset_end: f32,
}

/// One current and previous weather pair with its transition share.
pub(crate) struct WeatherMix<'a> {
    /// Weather being blended into.
    pub current: &'a Weather,

    /// Weather blending out, when a transition is active.
    pub previous: Option<&'a Weather>,

    /// Share of the current weather.
    pub percent: f32,
}

/// Sun inputs resolved for the active weather and hour.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SunLook {
    /// Unit direction from the world toward the sun, in game coordinates.
    pub(crate) light: [f32; 3],

    /// Raw sun billboard translation from the retail sky path, in game coordinates.
    pub(crate) billboard: [f32; 3],

    /// Blended weather sun colour as normalized retail channel values.
    pub(crate) color: [f32; 3],

    /// Base disc opacity from the sunrise and sunset transition window.
    pub(crate) disc_alpha: f32,

    /// Glare opacity from the weather glare byte scaled by the disc alpha.
    pub(crate) glare_alpha: f32,

    /// Climate texture for the sun base quad.
    pub(crate) base_texture: Option<String>,

    /// Climate texture for the sun glare quad.
    pub(crate) glare_texture: Option<String>,

    /// Half extent of the sun base quad in retail sky units.
    pub(crate) base_size: f32,

    /// Half extent of the sun glare quad in retail sky units.
    pub(crate) glare_size: f32,

    /// Smallest glare scale before the glare node is culled.
    pub(crate) minimum_glare_scale: f32,

    /// Glare scale change per real second while occlusion changes.
    pub(crate) reduce_glare_speed: f32,
}

impl SunLook {
    /// Returns the neutral exterior look used when no weather resolves.
    #[must_use]
    pub(crate) fn neutral() -> Self {
        Self {
            light: [0.0, 0.0, 1.0],
            billboard: [0.0, 0.0, 1.0],
            color: [0.75; 3],
            disc_alpha: 0.0,
            glare_alpha: 0.0,
            base_texture: None,
            glare_texture: None,
            base_size: DEFAULT_SUN_BASE_SIZE,
            glare_size: DEFAULT_SUN_GLARE_SIZE,
            minimum_glare_scale: DEFAULT_MINIMUM_GLARE_SCALE,
            reduce_glare_speed: DEFAULT_REDUCE_GLARE_SPEED,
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
        color: [f32; 3],
    ) -> Self {
        let settings = SunSettings::from_world(world);
        let path = sun_path(hour, timing, &settings);
        let current_glare = weather
            .current
            .scaled_data(4, path.disc_alpha * weather.percent, 0.0);
        let previous_glare = weather.previous.map_or(0.0, |previous| {
            previous.scaled_data(4, path.disc_alpha * (1.0 - weather.percent), 0.0)
        });
        let glare_alpha = current_glare + previous_glare;

        Self {
            light: path.light,
            billboard: path.billboard,
            color,
            disc_alpha: path.disc_alpha,
            glare_alpha,
            base_texture: climate.sun_textures[0].clone(),
            glare_texture: glare_texture(climate),
            base_size: settings.base_size,
            glare_size: settings.glare_size,
            minimum_glare_scale: settings.minimum_glare_scale,
            reduce_glare_speed: settings.reduce_glare_speed,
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
    light: [f32; 3],

    /// Raw billboard translation at the sky root.
    billboard: [f32; 3],

    /// Base disc opacity at this hour.
    disc_alpha: f32,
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
            light: [0.0, 0.0, 1.0],
            billboard: [0.0, settings.y_extreme, settings.x_extreme.abs()],
            disc_alpha: 0.0,
        };
    };
    let aim = window.aim(hour, settings.x_extreme);
    let billboard = [
        aim,
        settings.y_extreme,
        settings.x_extreme.abs() - aim.abs(),
    ];
    let light = toward_sun(aim, settings.y_extreme, settings.z_extreme);

    SunPath {
        light,
        billboard,
        disc_alpha: window.disc_alpha(hour),
    }
}

/// Builds the unit direction toward the sun from the light vector components.
fn toward_sun(aim: f32, y_extreme: f32, z_extreme: f32) -> [f32; 3] {
    let to_sun = [aim, -y_extreme, -z_extreme];
    let length = (to_sun[0] * to_sun[0] + to_sun[1] * to_sun[1] + to_sun[2] * to_sun[2]).sqrt();

    if length <= f32::EPSILON {
        [0.0, 0.0, 1.0]
    } else {
        [to_sun[0] / length, to_sun[1] / length, to_sun[2] / length]
    }
}

/// Returns the climate's glare texture path before renderer-mode substitution.
fn glare_texture(climate: &Climate) -> Option<String> {
    climate.sun_textures[1].clone()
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
pub(crate) fn interior_sun(lighting: Option<CellLighting>) -> [f32; 3] {
    let (xy, z) = lighting.map_or((0, 0), |lighting| {
        (lighting.directional_xy, lighting.directional_z)
    });
    let (sin_z, cos_z) = (z as f32).to_radians().sin_cos();
    let (sin_xy, cos_xy) = (xy as f32).to_radians().sin_cos();
    let light = [cos_xy * cos_z, -sin_xy * cos_z, sin_z];
    let length = (light[0] * light[0] + light[1] * light[1] + light[2] * light[2]).sqrt();

    if length <= f32::EPSILON {
        [0.0, 0.0, 1.0]
    } else {
        [-light[0] / length, -light[1] / length, -light[2] / length]
    }
}

/// Builds the light transform for a game-space direction toward the sun.
pub(crate) fn sun_transform(to_sun: [f32; 3]) -> Transform {
    let toward_sun = Vec3::from_array(to_bevy(to_sun));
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
mod tests {
    use super::*;

    fn timing() -> Timing {
        Timing {
            sunrise_begin: 6.0,
            sunrise_end: 8.0,
            sunset_begin: 18.0,
            sunset_end: 20.0,
        }
    }

    fn settings() -> SunSettings {
        SunSettings {
            x_extreme: 800.0,
            y_extreme: -100.0,
            z_extreme: -100.0,
            alpha_transition: 2.0,
            base_size: DEFAULT_SUN_BASE_SIZE,
            glare_size: DEFAULT_SUN_GLARE_SIZE,
            minimum_glare_scale: DEFAULT_MINIMUM_GLARE_SCALE,
            reduce_glare_speed: DEFAULT_REDUCE_GLARE_SPEED,
        }
    }

    #[test]
    fn exterior_sun_follows_the_retail_sky_window() {
        let sun = sun_path(11.0, timing(), &settings());

        assert!((sun.light[0] - 0.850_390_4).abs() < 1e-5, "{:?}", sun.light);
        assert!((sun.light[1] - 0.372_045_8).abs() < 1e-5, "{:?}", sun.light);
        assert!((sun.light[2] - 0.372_045_8).abs() < 1e-5, "{:?}", sun.light);
        assert!(
            (sun.billboard[0] - 228.571_43).abs() < 1e-3,
            "{:?}",
            sun.billboard
        );
        assert!(
            (sun.billboard[2] - 571.428_6).abs() < 1e-3,
            "{:?}",
            sun.billboard
        );
    }

    #[test]
    fn sun_alpha_fades_around_the_climate_midpoints() {
        let window = SunWindow::new(timing(), 2.0).expect("window");

        assert_eq!(window.disc_alpha(5.0), 0.0);
        assert!((window.disc_alpha(6.5) - 0.25).abs() < 1e-6);
        assert!((window.disc_alpha(7.0) - 0.5).abs() < 1e-6);
        assert!((window.disc_alpha(7.5) - 0.75).abs() < 1e-6);
        assert_eq!(window.disc_alpha(11.0), 1.0);
        assert!((window.disc_alpha(19.0) - 0.5).abs() < 1e-6);
        assert!((window.disc_alpha(18.5) - 0.75).abs() < 1e-6);
        assert_eq!(window.disc_alpha(21.0), 0.0);
    }

    #[test]
    fn default_glare_texture_only_uses_the_non_hdr_replacement_without_hdr() {
        let climate = Climate {
            sun_textures: [None, Some(SUN_GLARE_TEXTURE.to_string())],
            ..Climate::default()
        };
        let path = glare_texture(&climate).expect("glare path");

        assert_eq!(resolve_glare_texture(&path, true), SUN_GLARE_TEXTURE);
        assert_eq!(
            resolve_glare_texture(&path, false),
            SUN_GLARE_NON_HDR_TEXTURE
        );
        assert_eq!(
            resolve_glare_texture("Sky\\NV_sunglare.dds", false),
            "Sky\\NV_sunglare.dds"
        );
    }
}

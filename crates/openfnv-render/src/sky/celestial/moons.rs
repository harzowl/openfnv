//! Climate moon phases, motion, visibility and sky quads.

use std::f32::consts::PI;

use bevy::math::Quat;
use openfnv_data::Climate;
use openfnv_world::World;

/// Shared moon shadow texture.
pub(crate) const MOON_SHADOW_TEXTURE: &str = "Textures\\Sky\\MoonShadow.dds";

/// Engine defaults for the Masser settings.
const MASSER_DEFAULTS: MoonSettings = MoonSettings {
    fade: FadeAngles::new(55.0, 45.0),
    parameters: MoonParameters::new(0.5, 0.25, 35.0, 94.0),
};

/// Engine defaults for the Secunda settings.
const SECUNDA_DEFAULTS: MoonSettings = MoonSettings {
    fade: FadeAngles::new(55.0, 40.0),
    parameters: MoonParameters::new(0.5, 0.3, 50.0, 40.0),
};

/// Start and end angles of one moon fade transition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FadeAngles {
    /// Angle where the fade-in completes.
    start: f32,

    /// Angle where the fade-in starts.
    end: f32,
}

impl FadeAngles {
    /// Builds fade angles from their named boundaries.
    #[must_use]
    pub(crate) const fn new(start: f32, end: f32) -> Self {
        Self { start, end }
    }
}

/// Motion, shadow and size parameters for one moon.
#[derive(Debug, Clone, Copy, PartialEq)]
struct MoonParameters {
    /// Extra angle for the narrow shadow fade.
    shadow_early_fade: f32,

    /// Position speed in degrees per hour / 60.
    speed: f32,

    /// Late-path tilt around the sky Z axis, in degrees.
    z_offset: f32,

    /// Half extent of the moon quad in sky units.
    size: f32,
}

impl MoonParameters {
    /// Builds moon parameters from their named tuning values.
    const fn new(shadow_early_fade: f32, speed: f32, z_offset: f32, size: f32) -> Self {
        Self {
            shadow_early_fade,
            speed,
            z_offset,
            size,
        }
    }

    /// Builds the narrow shadow fade angles from the main fade angles.
    const fn shadow_fade(self, fade: FadeAngles) -> FadeAngles {
        FadeAngles::new(fade.end, fade.end - self.shadow_early_fade)
    }
}

/// One climate moon's settings from game settings with executable defaults.
#[derive(Debug, Clone, Copy, PartialEq)]
struct MoonSettings {
    /// Fade transition angles.
    fade: FadeAngles,

    /// Motion, shadow and size tuning values.
    parameters: MoonParameters,
}

/// Which climate moon a look describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MoonKind {
    /// Masser, enabled by climate bit `0x80`.
    Masser,

    /// Secunda, enabled by climate bit `0x40`.
    Secunda,
}

impl MoonKind {
    /// Returns the executable defaults used when settings are absent.
    const fn defaults(self) -> MoonSettings {
        match self {
            Self::Masser => MASSER_DEFAULTS,
            Self::Secunda => SECUNDA_DEFAULTS,
        }
    }
}

/// Orbital position, rotation and quad extent for one moon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MoonOrbit {
    /// Current orbital position in degrees, from `0..360`.
    pub position: f32,

    /// Quad half extent in sky units.
    pub size: f32,

    /// Bevy orbital rotation for the moon root.
    ///
    /// The renderer consumes this foreign quaternion at its transform boundary.
    pub rotation: Quat,
}

/// Moon and shadow opacity for one moon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct MoonOpacity {
    /// Moon quad opacity.
    pub alpha: f32,

    /// Shadow quad opacity, capped by the star fade.
    pub shadow_alpha: f32,
}

/// Phase and shadow texture selection for one moon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct MoonTextures {
    /// Phase texture path, or `None` for the new-moon phase.
    pub texture: Option<&'static str>,

    /// Shared shadow texture path.
    pub shadow_texture: &'static str,

    /// Current phase index in `0..8`.
    ///
    /// Selects the phase texture and orbital angle for the displayed moon.
    pub phase: usize,
}

/// Resolved look for one climate moon.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MoonLook {
    /// Which moon this is.
    pub kind: MoonKind,

    /// Orbital position, rotation and size.
    pub orbit: MoonOrbit,

    /// Moon and shadow opacity.
    pub opacity: MoonOpacity,

    /// Phase and shadow texture selection.
    pub textures: MoonTextures,
}

/// Resolved Masser and Secunda looks for one frame.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct MoonsLook {
    /// Masser when enabled by the climate.
    pub masser: Option<MoonLook>,

    /// Secunda when enabled by the climate.
    pub secunda: Option<MoonLook>,
}

impl MoonsLook {
    /// Resolves enabled climate moons at a game hour and day count.
    #[must_use]
    pub(crate) fn resolve(
        world: &World,
        climate: &Climate,
        hour: f32,
        days_passed: u32,
        stars_alpha: f32,
    ) -> Self {
        let Some(timing) = climate.timing else {
            return Self::default();
        };
        let flags = timing.moons_and_phase;
        let phase_days = flags & 0x3f;

        if phase_days == 0 {
            return Self::default();
        }

        let phase = moon_phase(days_passed, phase_days);
        let masser = (flags & 0x80 != 0).then(|| {
            resolve_one(
                world,
                MoonKind::Masser,
                phase,
                hour,
                days_passed,
                stars_alpha,
            )
        });
        let secunda = (flags & 0x40 != 0).then(|| {
            resolve_one(
                world,
                MoonKind::Secunda,
                phase,
                hour,
                days_passed,
                stars_alpha,
            )
        });

        Self { masser, secunda }
    }
}

/// Resolves one moon look.
fn resolve_one(
    world: &World,
    kind: MoonKind,
    phase: usize,
    hour: f32,
    days_passed: u32,
    stars_alpha: f32,
) -> MoonLook {
    let settings = settings_for(world, kind);
    let parameters = settings.parameters;
    let position = moon_position(parameters.speed, hour, days_passed);
    let alpha = moon_visibility(position, settings.fade);
    let shadow_fade = parameters.shadow_fade(settings.fade);
    let shadow_alpha = moon_shadow_visibility(position, shadow_fade).min(stars_alpha);

    MoonLook {
        kind,
        orbit: MoonOrbit {
            position,
            size: parameters.size,
            rotation: Quat::from_rotation_x(position * PI / 180.0)
                * Quat::from_rotation_y(-parameters.z_offset * PI / 180.0),
        },
        opacity: MoonOpacity {
            alpha,
            shadow_alpha,
        },
        textures: MoonTextures {
            texture: kind.phase_texture(phase),
            shadow_texture: MOON_SHADOW_TEXTURE,
            phase,
        },
    }
}

/// Reads moon settings from the loaded world with executable defaults.
fn settings_for(world: &World, kind: MoonKind) -> MoonSettings {
    let defaults = kind.defaults();
    let names = match kind {
        MoonKind::Masser => (
            "fMasserAngleFadeStart",
            "fMasserAngleFadeEnd",
            "fMasserAngleShadowEarlyFade",
            "fMasserSpeed",
            "fMasserZOffset",
            "iMasserSize",
        ),
        MoonKind::Secunda => (
            "fSecundaAngleFadeStart",
            "fSecundaAngleFadeEnd",
            "fSecundaAngleShadowEarlyFade",
            "fSecundaSpeed",
            "fSecundaZOffset",
            "iSecundaSize",
        ),
    };
    let float = |name: &str, fallback: f32| world.game_setting_float(name).unwrap_or(fallback);
    let parameters = defaults.parameters;
    let size = world
        .game_setting_int(names.5)
        .filter(|value| *value > 0)
        .map_or(parameters.size, |value| value as f32);

    MoonSettings {
        fade: FadeAngles::new(
            float(names.0, defaults.fade.start),
            float(names.1, defaults.fade.end),
        ),
        parameters: MoonParameters::new(
            float(names.2, parameters.shadow_early_fade),
            float(names.3, parameters.speed),
            float(names.4, parameters.z_offset),
            size,
        ),
    }
}

/// Returns the 0..8 moon phase index from elapsed days and phase length.
#[must_use]
pub(crate) fn moon_phase(days_passed: u32, phase_days: u8) -> usize {
    let days = u32::from(phase_days).max(1);

    ((days_passed % (days * 8)) / days) as usize
}

impl MoonKind {
    /// Returns the phase texture path, or `None` for the new-moon phase.
    #[must_use]
    pub(crate) fn phase_texture(self, phase: usize) -> Option<&'static str> {
        match (self, phase) {
            (Self::Masser, 0) => Some("Textures\\Sky\\Masser_full.dds"),
            (Self::Masser, 1) => Some("Textures\\Sky\\Masser_three_wan.dds"),
            (Self::Masser, 2) => Some("Textures\\Sky\\Masser_half_wan.dds"),
            (Self::Masser, 3) => Some("Textures\\Sky\\Masser_one_wan.dds"),
            (Self::Masser, 4) => None,
            (Self::Masser, 5) => Some("Textures\\Sky\\Masser_one_wax.dds"),
            (Self::Masser, 6) => Some("Textures\\Sky\\Masser_half_wax.dds"),
            (Self::Masser, _) => Some("Textures\\Sky\\Masser_three_wax.dds"),
            (Self::Secunda, 0) => Some("Textures\\Sky\\Secunda_full.dds"),
            (Self::Secunda, 1) => Some("Textures\\Sky\\Secunda_three_wan.dds"),
            (Self::Secunda, 2) => Some("Textures\\Sky\\Secunda_half_wan.dds"),
            (Self::Secunda, 3) => Some("Textures\\Sky\\Secunda_one_wan.dds"),
            (Self::Secunda, 4) => None,
            (Self::Secunda, 5) => Some("Textures\\Sky\\Secunda_one_wax.dds"),
            (Self::Secunda, 6) => Some("Textures\\Sky\\Secunda_half_wax.dds"),
            (Self::Secunda, _) => Some("Textures\\Sky\\Secunda_three_wax.dds"),
        }
    }
}

/// Returns the orbital position in degrees for an hour and elapsed day count.
#[must_use]
pub(crate) fn moon_position(speed: f32, hour: f32, days_passed: u32) -> f32 {
    let elapsed = days_passed as f32 * 24.0 + hour;

    (90.0 + speed * 60.0 * elapsed).rem_euclid(360.0)
}

/// Returns the main moon opacity from its orbital position and fade angles.
#[must_use]
pub(crate) fn moon_visibility(position: f32, fade: FadeAngles) -> f32 {
    let late_start = 180.0 - fade.start;
    let late_end = 180.0 - fade.end;

    if position > 180.0 {
        0.0
    } else if position <= fade.start && position >= fade.end {
        (position - fade.end) / (fade.start - fade.end)
    } else if position >= late_start && position <= late_end {
        (late_end - position) / (late_end - late_start)
    } else if position > fade.start && position < late_start {
        1.0
    } else {
        0.0
    }
}

/// Returns the moon shadow opacity from its orbital position.
#[must_use]
pub(crate) fn moon_shadow_visibility(position: f32, fade: FadeAngles) -> f32 {
    moon_visibility(position, fade)
}

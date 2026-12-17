//! Climate moon phases, motion, visibility and sky quads.

use std::f32::consts::PI;

use openfnv_data::Climate;
use openfnv_world::World;

/// Shared moon shadow texture.
pub(crate) const MOON_SHADOW_TEXTURE: &str = "Textures\\Sky\\MoonShadow.dds";

/// Engine defaults for the Masser settings.
const MASSER_DEFAULTS: MoonSettings = MoonSettings {
    fade_start: 55.0,
    fade_end: 45.0,
    shadow_early_fade: 0.5,
    speed: 0.25,
    z_offset: 35.0,
    size: 94.0,
};

/// Engine defaults for the Secunda settings.
const SECUNDA_DEFAULTS: MoonSettings = MoonSettings {
    fade_start: 55.0,
    fade_end: 40.0,
    shadow_early_fade: 0.5,
    speed: 0.3,
    z_offset: 50.0,
    size: 40.0,
};

/// One climate moon's settings from game settings with executable defaults.
#[derive(Debug, Clone, Copy, PartialEq)]
struct MoonSettings {
    /// Angle where the fade-in completes.
    fade_start: f32,

    /// Angle where the fade-in starts.
    fade_end: f32,

    /// Extra angle for the narrow shadow fade.
    shadow_early_fade: f32,

    /// Position speed in degrees per hour / 60.
    speed: f32,

    /// Late-path tilt around the sky Z axis, in degrees.
    z_offset: f32,

    /// Half extent of the moon quad in sky units.
    size: f32,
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
    /// Returns the setting and texture prefix for this moon.
    const fn name(self) -> &'static str {
        match self {
            Self::Masser => "Masser",
            Self::Secunda => "Secunda",
        }
    }

    /// Returns the executable defaults used when settings are absent.
    const fn defaults(self) -> MoonSettings {
        match self {
            Self::Masser => MASSER_DEFAULTS,
            Self::Secunda => SECUNDA_DEFAULTS,
        }
    }
}

/// Resolved look for one climate moon.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MoonLook {
    /// Which moon this is.
    pub kind: MoonKind,

    /// Phase texture path, or `None` for the new-moon phase.
    pub texture: Option<String>,

    /// Shared shadow texture path.
    pub shadow_texture: String,

    /// Current orbital position in degrees, from `0..360`.
    pub position: f32,

    /// Quad half extent in sky units.
    pub size: f32,

    /// Moon quad opacity.
    pub alpha: f32,

    /// Shadow quad opacity, capped by the star fade.
    pub shadow_alpha: f32,

    /// Rotation around the Bevy X axis in radians.
    pub rotation_x: f32,

    /// Rotation around the Bevy Y axis in radians.
    pub rotation_z: f32,

    /// Current phase index in `0..8`.
    ///
    /// Selects the phase texture and orbital angle for the displayed moon.
    pub phase: usize,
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
    let position = moon_position(settings.speed, hour, days_passed);
    let alpha = moon_visibility(position, settings.fade_start, settings.fade_end);
    let shadow_alpha =
        moon_shadow_visibility(position, settings.fade_end, settings.shadow_early_fade)
            .min(stars_alpha);

    MoonLook {
        kind,
        texture: phase_texture(kind, phase),
        shadow_texture: MOON_SHADOW_TEXTURE.to_string(),
        position,
        size: settings.size,
        alpha,
        shadow_alpha,
        rotation_x: position * PI / 180.0,
        rotation_z: -settings.z_offset * PI / 180.0,
        phase,
    }
}

/// Reads moon settings from the loaded world with executable defaults.
fn settings_for(world: &World, kind: MoonKind) -> MoonSettings {
    let prefix = kind.name();
    let defaults = kind.defaults();
    let float = |suffix: &str, fallback: f32| {
        let name = format!("f{prefix}{suffix}");

        world.game_setting_float(&name).unwrap_or(fallback)
    };
    let size_name = format!("i{prefix}Size");
    let size = world
        .game_setting_int(&size_name)
        .filter(|value| *value > 0)
        .map_or(defaults.size, |value| value as f32);

    MoonSettings {
        fade_start: float("AngleFadeStart", defaults.fade_start),
        fade_end: float("AngleFadeEnd", defaults.fade_end),
        shadow_early_fade: float("AngleShadowEarlyFade", defaults.shadow_early_fade),
        speed: float("Speed", defaults.speed),
        z_offset: float("ZOffset", defaults.z_offset),
        size,
    }
}

/// Returns the 0..8 moon phase index from elapsed days and phase length.
#[must_use]
pub(crate) fn moon_phase(days_passed: u32, phase_days: u8) -> usize {
    let days = u32::from(phase_days).max(1);

    ((days_passed % (days * 8)) / days) as usize
}

/// Returns the phase texture path, or `None` for the new-moon phase.
#[must_use]
pub(crate) fn phase_texture(kind: MoonKind, phase: usize) -> Option<String> {
    let moon = kind.name();
    let suffix = match phase {
        0 => "full",
        1 => "three_wan",
        2 => "half_wan",
        3 => "one_wan",
        4 => return None,
        5 => "one_wax",
        6 => "half_wax",
        _ => "three_wax",
    };

    Some(format!("Textures\\Sky\\{moon}_{suffix}.dds"))
}

/// Returns the orbital position in degrees for an hour and elapsed day count.
#[must_use]
pub(crate) fn moon_position(speed: f32, hour: f32, days_passed: u32) -> f32 {
    let elapsed = days_passed as f32 * 24.0 + hour;

    (90.0 + speed * 60.0 * elapsed).rem_euclid(360.0)
}

/// Returns the main moon opacity from its orbital position and fade angles.
#[must_use]
pub(crate) fn moon_visibility(position: f32, fade_start: f32, fade_end: f32) -> f32 {
    let late_start = 180.0 - fade_start;
    let late_end = 180.0 - fade_end;

    if position > 180.0 {
        0.0
    } else if position <= fade_start && position >= fade_end {
        (position - fade_end) / (fade_start - fade_end)
    } else if position >= late_start && position <= late_end {
        (late_end - position) / (late_end - late_start)
    } else if position > fade_start && position < late_start {
        1.0
    } else {
        0.0
    }
}

/// Returns the moon shadow opacity from its orbital position.
#[must_use]
pub(crate) fn moon_shadow_visibility(position: f32, fade_end: f32, shadow_early_fade: f32) -> f32 {
    let start = fade_end;
    let end = fade_end - shadow_early_fade;
    let late_start = 180.0 - start;
    let late_end = 180.0 - end;

    if position > 180.0 {
        0.0
    } else if position <= start && position >= end {
        (position - end) / (start - end)
    } else if position >= late_start && position <= late_end {
        (late_end - position) / (late_end - late_start)
    } else if position > start && position < late_start {
        1.0
    } else {
        0.0
    }
}

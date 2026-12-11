//! Weather-driven sky colours, fog, and lighting.
//!
//! The cell loader resolves a `WTHR` record and writes the five used
//! time-of-day palettes into [`SkyWeather`]. This module turns the active
//! palette into a per-pixel gradient dome, clear colour, distance fog, ambient
//! light, and sun colour. The original game draws the atmosphere with a
//! `SkyShader` that blends three weather colours by view direction; the small
//! shader in `sky.wgsl` keeps that structure. `T` cycles the five shipped
//! colour sets for inspection until the real clock and weather transition land.

use bevy::asset::load_internal_asset;
use bevy::asset::uuid::Uuid;
use bevy::mesh::MeshVertexBufferLayoutRef;
use bevy::pbr::{MaterialPipeline, MaterialPipelineKey};
use bevy::prelude::*;
use bevy::reflect::TypePath;
use bevy::render::render_resource::{
    AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
};
use bevy::shader::{Shader, ShaderRef};
use core::marker::PhantomData;
use openfnv_formats::esm::{WeatherColor, WeatherTime};

use super::sky_time::{SkyTiming, time_of_day};

pub use super::sky_transition::WeatherSnapshot;

/// The compiled sky shader.
pub(super) const SKY_SHADER_HANDLE: Handle<Shader> = Handle::Uuid(
    Uuid::from_u128(0x5B1D_5C12_9A31_4F00_8C2E_7D44_A1B3_6C90),
    PhantomData,
);

/// Radius of the gradient sky dome, in game units.
const SKY_DOME_RADIUS: f32 = 280_000.0;

/// Elevation where the horizon colour has fully blended into the sky colour.
const SKY_GRADIENT_HEIGHT: f32 = 0.55;

/// The look of the sky and lighting for one time-of-day slot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyPalette {
    /// Colour at the top of the dome.
    pub sky_upper: Color,

    /// Colour below the horizon.
    pub sky_lower: Color,

    /// Colour at the horizon.
    pub horizon: Color,

    /// Distance-fog and background colour.
    pub fog: Color,

    /// Ambient-light colour.
    pub ambient: Color,

    /// Directional sunlight colour.
    pub sunlight: Color,
}

impl SkyPalette {
    /// Returns the neutral look used before a weather resolves.
    #[must_use]
    pub const fn neutral() -> Self {
        Self {
            sky_upper: Color::srgb(0.55, 0.68, 0.82),
            sky_lower: Color::srgb(0.42, 0.52, 0.64),
            horizon: Color::srgb(0.78, 0.84, 0.9),
            fog: Color::srgb(0.55, 0.68, 0.82),
            ambient: Color::srgb(0.5, 0.6, 0.8),
            sunlight: Color::WHITE,
        }
    }

    /// Builds a palette from the shipped weather colour groups.
    #[must_use]
    pub fn from_weather(
        sky_upper: WeatherColor,
        sky_lower: WeatherColor,
        horizon: WeatherColor,
        fog: WeatherColor,
        ambient: WeatherColor,
        sunlight: WeatherColor,
    ) -> Self {
        Self {
            sky_upper: color(sky_upper),
            sky_lower: color(sky_lower),
            horizon: color(horizon),
            fog: color(fog),
            ambient: color(ambient),
            sunlight: color(sunlight),
        }
    }
}

/// Sky colours and fog distances for one weather.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkyValues {
    /// One palette per [`WeatherTime`] slot.
    pub palettes: [SkyPalette; 6],

    /// Day fog near and far distances.
    pub fog_day: (f32, f32),

    /// Night fog near and far distances.
    pub fog_night: (f32, f32),
}

impl Default for SkyValues {
    fn default() -> Self {
        Self {
            palettes: [SkyPalette::neutral(); 6],
            fog_day: (3000.0, 6000.0),
            fog_night: (1500.0, 4000.0),
        }
    }
}

/// Weather palettes and fog ranges for the loaded worldspace.
#[derive(Debug, Clone, Resource)]
pub struct SkyWeather {
    /// The current sky values.
    pub values: SkyValues,

    /// The active time-of-day slot.
    pub time: WeatherTime,

    /// Time of day in hours, `0..24`.
    pub hour: f32,

    /// Absolute game hours since the start of this session.
    pub total_hours: f64,

    /// Game minutes per real minute, from the `TimeScale` GLOB.
    pub timescale: f32,

    /// The weather Editor ID for the overlay and logs.
    pub label: Option<String>,

    /// The climate Editor ID for the overlay and logs.
    pub climate: Option<String>,

    /// The active weather crossfade, if one is running.
    pub(super) transition: Option<super::sky_transition::WeatherTransition>,

    /// The active climate's sunrise and sunset boundaries.
    pub(super) timing: SkyTiming,
}

impl Default for SkyWeather {
    fn default() -> Self {
        Self {
            values: SkyValues::default(),
            time: WeatherTime::Day,
            hour: 9.0,
            total_hours: 0.0,
            timescale: 30.0,
            label: None,
            climate: None,
            transition: None,
            timing: SkyTiming::default(),
        }
    }
}

impl SkyWeather {
    /// Returns the active palette.
    #[must_use]
    pub fn palette(&self) -> SkyPalette {
        let (first, second, weight) = self.timing.color_blend(self.hour);

        super::sky_transition::blend_palette(
            self.values.palettes[first.index()],
            self.values.palettes[second.index()],
            1.0 - weight,
        )
    }

    /// Returns the active fog near and far distances.
    #[must_use]
    pub fn fog_range(&self) -> (f32, f32) {
        let day = self.timing.day_factor(self.hour);
        let night = 1.0 - day;

        (
            self.values.fog_day.0 * day + self.values.fog_night.0 * night,
            self.values.fog_day.1 * day + self.values.fog_night.1 * night,
        )
    }

    /// Sets the climate's sunrise and sunset boundaries in hours.
    pub fn set_timing(
        &mut self,
        sunrise_begin: f32,
        sunrise_end: f32,
        sunset_begin: f32,
        sunset_end: f32,
    ) {
        self.timing = SkyTiming::new(sunrise_begin, sunrise_end, sunset_begin, sunset_end);
    }

    /// Sets the game hour and refreshes the displayed time slot.
    pub fn set_hour(&mut self, hour: f32) {
        self.hour = hour.rem_euclid(24.0);
        self.time = time_of_day(self.hour);
    }

    /// Advances the game clock, sky time and any active weather transition.
    pub fn advance_time(&mut self, delta_hours: f32) {
        self.total_hours += f64::from(delta_hours);
        self.set_hour(self.hour + delta_hours);
        self.advance(delta_hours);
    }

    /// Advances the game hour and any active weather transition.
    pub fn tick(&mut self, delta_hours: f32) {
        self.advance_time(delta_hours);
    }
}

/// The three weather colours consumed by the sky shader.
#[derive(Debug, Clone, Copy, Default, ShaderType)]
struct SkyColors {
    /// Sky-upper colour, linear.
    upper: Vec4,

    /// Sky-lower colour, linear.
    lower: Vec4,

    /// Horizon colour, linear.
    horizon: Vec4,

    /// `x` is the gradient height; the other components are unused.
    params: Vec4,
}

/// A per-pixel weather gradient dome.
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub(super) struct SkyMaterial {
    /// The active weather colours.
    #[uniform(0)]
    colors: SkyColors,
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        SKY_SHADER_HANDLE.into()
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // The camera sits inside the dome, so both windings must survive.
        descriptor.primitive.cull_mode = None;

        Ok(())
    }
}

/// Marks the gradient sky dome and remembers its material.
#[derive(Debug, Clone, Component)]
pub(super) struct SkyDome {
    /// The shader material whose uniform carries the weather colours.
    material: Handle<SkyMaterial>,
}

/// Marks the weather-driven directional sun.
#[derive(Debug, Clone, Copy, Default, Component)]
pub(super) struct SunLight;

/// Registers the sky shader.
pub(super) fn register(app: &mut App) {
    load_internal_asset!(app, SKY_SHADER_HANDLE, "sky.wgsl", Shader::from_wgsl);
}

/// Spawns the gradient dome around the camera.
pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<SkyMaterial>,
) {
    let Ok(mesh) = Sphere::new(1.0).mesh().ico(4) else {
        return;
    };
    let material = materials.add(SkyMaterial {
        colors: colors(&SkyPalette::neutral()),
    });

    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(material.clone()),
        Transform::from_scale(Vec3::splat(SKY_DOME_RADIUS)),
        bevy::light::NotShadowCaster,
        bevy::light::NotShadowReceiver,
        SkyDome { material },
    ));
}

/// Keeps the dome centred on the player camera.
pub(super) fn follow_camera(
    camera: Query<&GlobalTransform, With<super::FirstPersonCamera>>,
    mut domes: Query<&mut Transform, With<SkyDome>>,
) {
    let Ok(camera) = camera.single() else {
        return;
    };

    for mut transform in &mut domes {
        transform.translation = camera.translation();
    }
}

/// Advances the inspected time-of-day slot with `T`.
pub(super) fn cycle_time(keys: Res<ButtonInput<KeyCode>>, mut weather: ResMut<SkyWeather>) {
    if keys.just_pressed(KeyCode::KeyT) {
        weather.advance_time(6.0);
        info!(
            hour = weather.hour,
            time = weather.time.label(),
            weather = weather.label.as_deref().unwrap_or("--"),
            "sky time changed"
        );
    }
}

/// Applies the active weather palette to the sky, fog, and lights.
pub(super) fn apply(
    weather: Res<SkyWeather>,
    mut clear: ResMut<ClearColor>,
    mut cameras: Query<(&mut DistanceFog, &mut AmbientLight), With<super::FirstPersonCamera>>,
    mut suns: Query<&mut DirectionalLight, With<SunLight>>,
    mut materials: ResMut<Assets<SkyMaterial>>,
    domes: Query<&SkyDome>,
) {
    if !weather.is_changed() {
        return;
    }

    let palette = weather.palette();
    let (near, far) = weather.fog_range();

    // The original clears to SkyColor[1], the weather fog colour.
    clear.0 = palette.fog;

    for (mut fog, mut ambient) in &mut cameras {
        fog.color = palette.fog;
        fog.falloff = FogFalloff::Linear {
            start: near,
            end: far,
        };
        ambient.color = palette.ambient;
    }

    for mut light in &mut suns {
        light.color = palette.sunlight;
    }

    for dome in &domes {
        if let Some(mut material) = materials.get_mut(&dome.material) {
            material.colors = colors(&palette);
        }
    }
}

/// Converts a shipped weather colour to a Bevy colour.
fn color(value: WeatherColor) -> Color {
    Color::srgb_u8(value.red, value.green, value.blue)
}

/// Packs a palette into the shader uniform.
fn colors(palette: &SkyPalette) -> SkyColors {
    SkyColors {
        upper: linear(palette.sky_upper),
        lower: linear(palette.sky_lower),
        horizon: linear(palette.horizon),
        params: Vec4::new(SKY_GRADIENT_HEIGHT, 0.0, 0.0, 0.0),
    }
}

/// Converts a colour to a linear RGBA vector for the shader.
fn linear(color: Color) -> Vec4 {
    let color = color.to_linear();

    Vec4::new(color.red, color.green, color.blue, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> SkyPalette {
        SkyPalette::from_weather(
            WeatherColor {
                red: 50,
                green: 71,
                blue: 135,
                alpha: 0,
            },
            WeatherColor {
                red: 92,
                green: 115,
                blue: 148,
                alpha: 0,
            },
            WeatherColor {
                red: 221,
                green: 233,
                blue: 236,
                alpha: 0,
            },
            WeatherColor {
                red: 150,
                green: 168,
                blue: 190,
                alpha: 0,
            },
            WeatherColor {
                red: 87,
                green: 105,
                blue: 138,
                alpha: 0,
            },
            WeatherColor {
                red: 255,
                green: 227,
                blue: 170,
                alpha: 0,
            },
        )
    }

    #[test]
    fn shader_colors_are_linear() {
        let colors = colors(&palette());
        let expected = palette().sky_upper.to_linear();

        assert!((colors.upper.x - expected.red).abs() < 1e-5);
        assert!((colors.upper.y - expected.green).abs() < 1e-5);
        assert!((colors.upper.z - expected.blue).abs() < 1e-5);
        assert_eq!(colors.params.x, SKY_GRADIENT_HEIGHT);
    }

    #[test]
    fn night_fog_uses_the_night_range() {
        let weather = SkyWeather {
            time: WeatherTime::Night,
            hour: 22.0,
            values: SkyValues {
                fog_night: (5.0, 900.0),
                ..Default::default()
            },
            ..Default::default()
        };

        assert_eq!(weather.fog_range(), (5.0, 900.0));
    }
}

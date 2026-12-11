//! Resolves a worldspace climate and its first eligible weather.

use openfnv_engine::{SkyPalette, SkyWeather};
use openfnv_formats::esm::{
    Climate, ClimateWeather, LoadOrder, Plugin, Record, Weather, WeatherTime, Worldspace,
};
use tracing::info;

use super::super::query::{self, LocatedCell};
use super::LoadSources;

/// Applies the worldspace climate's weather to the render sky.
pub(super) fn apply(
    order: &LoadOrder,
    plugin: &Plugin,
    worldspace: Option<&Worldspace>,
    sky: &mut SkyWeather,
) {
    let Some(worldspace) = worldspace else {
        return;
    };
    let Some(climate_id) = worldspace.climate else {
        return;
    };
    let Some((climate_plugin, climate_local)) = query::resolve_record(order, plugin, climate_id)
    else {
        return;
    };
    let Ok(Some(Record::Climate { climate })) = climate_plugin.record(climate_local) else {
        return;
    };
    let Some(weather) = select(order, climate_plugin, &climate) else {
        return;
    };
    apply_weather_record(&weather, sky);
    sky.climate = climate
        .editor_id
        .as_ref()
        .map(|editor_id| editor_id.as_str().to_string());

    info!(
        weather = ?sky.label,
        climate = ?sky.climate,
        wind = weather.wind_speed,
        glare = weather.sun_glare,
        "worldspace weather resolved"
    );
}

/// Applies weather for an exterior target cell.
pub(super) fn apply_for_cell(
    sources: &LoadSources<'_>,
    cell: &LocatedCell,
    worldspace: Option<&Worldspace>,
    sky: &mut SkyWeather,
) {
    if cell.space.is_interior() {
        return;
    }

    apply(sources.order, sources.plugin, worldspace, sky);
}

/// Applies one weather record to the render sky.
pub(super) fn apply_weather(
    order: &LoadOrder,
    plugin: &Plugin,
    weather_id: openfnv_formats::FormId,
    sky: &mut SkyWeather,
) -> Option<openfnv_formats::FormId> {
    let (weather_plugin, weather_local) = query::resolve_record(order, plugin, weather_id)?;
    let Ok(Some(Record::Weather { weather })) = weather_plugin.record(weather_local) else {
        return None;
    };

    apply_weather_record(&weather, sky);

    Some(weather.form_id)
}

/// Returns the first eligible weather in a region weather list.
pub(super) fn select_region(
    order: &LoadOrder,
    plugin: &Plugin,
    weathers: &[ClimateWeather],
) -> Option<openfnv_formats::FormId> {
    for entry in weathers {
        if entry.chance <= 0 {
            continue;
        }

        if let Some(global) = entry.global
            && !global_passes(order, plugin, global)
        {
            continue;
        }

        return Some(entry.weather);
    }

    None
}

/// Writes one weather record's palettes and fog into the sky.
fn apply_weather_record(weather: &Weather, sky: &mut SkyWeather) {
    sky.palettes = palettes(weather);

    if let Some(fog) = weather.fog_distances {
        sky.fog_day = (fog.day_near, fog.day_far);
        sky.fog_night = (fog.night_near, fog.night_far);
    }

    sky.label = weather
        .editor_id
        .as_ref()
        .map(|editor_id| editor_id.as_str().to_string());
}

/// Builds the six render palettes from one weather record.
fn palettes(weather: &Weather) -> [SkyPalette; 6] {
    let mut palettes = [SkyPalette::neutral(); 6];

    for time in WeatherTime::ALL {
        palettes[time.index()] = SkyPalette::from_weather(
            weather.sky_upper.get(time),
            weather.sky_lower.get(time),
            weather.horizon.get(time),
            weather.fog.get(time),
            weather.ambient.get(time),
            weather.sunlight.get(time),
        );
    }

    palettes
}

/// Returns the weather the worldspace climate selects without a region.
pub(super) fn worldspace_weather(
    order: &LoadOrder,
    plugin: &Plugin,
    worldspace: &Worldspace,
) -> Option<openfnv_formats::FormId> {
    let climate_id = worldspace.climate?;
    let (climate_plugin, climate_local) = query::resolve_record(order, plugin, climate_id)?;
    let Ok(Some(Record::Climate { climate })) = climate_plugin.record(climate_local) else {
        return None;
    };

    select(order, climate_plugin, &climate).map(|weather| weather.form_id)
}

/// Returns the first weather whose chance and global condition both pass.
fn select(order: &LoadOrder, plugin: &Plugin, climate: &Climate) -> Option<Weather> {
    for entry in &climate.weathers {
        if entry.chance <= 0 {
            continue;
        }

        if let Some(global) = entry.global
            && !global_passes(order, plugin, global)
        {
            continue;
        }

        let (weather_plugin, weather_local) = query::resolve_record(order, plugin, entry.weather)?;

        if let Ok(Some(Record::Weather { weather })) = weather_plugin.record(weather_local) {
            return Some(weather);
        }
    }

    None
}

/// Returns whether a weather-list global is non-zero.
pub(super) fn global_passes(
    order: &LoadOrder,
    plugin: &Plugin,
    form_id: openfnv_formats::FormId,
) -> bool {
    let Some((global_plugin, global_local)) = query::resolve_record(order, plugin, form_id) else {
        return false;
    };
    let Ok(Some(Record::Global { global })) = global_plugin.record(global_local) else {
        return false;
    };

    global.value.unwrap_or(0.0) > 0.0
}

#[cfg(test)]
mod tests {
    use super::super::retail_order;
    use super::*;

    fn channel(value: f32) -> u8 {
        (value * 255.0).round() as u8
    }

    fn rgb(color: openfnv_engine::SkyPalette) -> ([u8; 3], [u8; 3], [u8; 3]) {
        let upper = color.sky_upper.to_srgba();
        let horizon = color.horizon.to_srgba();
        let fog = color.fog.to_srgba();

        (
            [
                channel(upper.red),
                channel(upper.green),
                channel(upper.blue),
            ],
            [
                channel(horizon.red),
                channel(horizon.green),
                channel(horizon.blue),
            ],
            [channel(fog.red), channel(fog.green), channel(fog.blue)],
        )
    }

    /// Resolves the retail Goodsprings worldspace weather.
    fn wasteland_sky() -> Option<SkyWeather> {
        let order = retail_order()?;
        let plugin = &order.plugins()[0];
        let target = crate::CellTarget::new("WastelandNV", "Goodsprings");
        let worldspace = query::find_worldspace(plugin, &target).ok().flatten()?;
        let mut sky = SkyWeather::default();

        apply(&order, plugin, Some(&worldspace), &mut sky);

        Some(sky)
    }

    #[test]
    fn retail_wasteland_resolves_clear_weather() {
        let Some(sky) = wasteland_sky() else {
            return;
        };

        assert_eq!(sky.label.as_deref(), Some("NVWastelandClear"));
        assert_eq!(sky.climate.as_deref(), Some("NVDefaultClimate"));
        assert_eq!(sky.fog_day, (-10.0, 200_000.0));

        let (upper, horizon, fog) = rgb(sky.palettes[WeatherTime::Day.index()]);
        assert_eq!(upper, [50, 71, 135]);
        assert_eq!(horizon, [221, 233, 236]);
        assert_eq!(fog, [150, 168, 190]);
    }

    #[test]
    fn a_zero_global_skips_the_clear_night_entry() {
        let Some(sky) = wasteland_sky() else {
            return;
        };

        assert_ne!(sky.label.as_deref(), Some("NVWastelandClearNight"));
    }
}

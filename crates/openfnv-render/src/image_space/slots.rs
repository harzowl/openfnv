//! Image-space time-slot selection around sunrise, noon and sunset.

use openfnv_data::WeatherSlot;

use crate::sky::atmosphere::color::{LAST_HOUR, NOON};
use crate::sky::celestial::sun::{BlendShare, Timing};

/// Selected image-space slots and the first slot's share.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct SlotBlend {
    /// Slot receiving `weight` of the blended strength.
    pub(super) first: WeatherSlot,

    /// Adjacent slot receiving the remaining strength, when blending.
    pub(super) second: Option<WeatherSlot>,

    /// Share of the strength assigned to the first slot.
    pub(super) weight: BlendShare,
}

/// Start and end hours of one image-space slot blend window.
#[derive(Debug, Clone, Copy, PartialEq)]
struct HourRange {
    /// First hour in the blend window.
    start: f32,

    /// Last hour in the blend window.
    end: f32,
}

impl HourRange {
    /// Builds an hour range from its named boundaries.
    const fn new(start: f32, end: f32) -> Self {
        Self { start, end }
    }
}

impl SlotBlend {
    /// Selects the time-slot pair and first-slot weight used by image space.
    ///
    /// This follows the image-space weather path's own transition branches,
    /// which place the day/high-noon slots in the opposite order to the colour
    /// palette blend around noon.
    pub(super) fn select(hour: f32, timing: Timing, extension: f32) -> Self {
        let start = (timing.sunrise_begin - extension).max(0.0);
        let end = (timing.sunset_end + extension).min(LAST_HOUR);

        if hour > start && hour < timing.sunrise_end {
            return sunrise_blend(hour, HourRange::new(start, timing.sunrise_end));
        }

        if hour > timing.sunrise_end && hour < NOON {
            return between_blend(
                hour,
                HourRange::new(timing.sunrise_end, NOON),
                WeatherSlot::Day,
                WeatherSlot::HighNoon,
            );
        }

        if NOON < hour && hour < timing.sunset_begin {
            return between_blend(
                hour,
                HourRange::new(NOON, timing.sunset_begin),
                WeatherSlot::HighNoon,
                WeatherSlot::Day,
            );
        }

        if hour > timing.sunset_begin && hour < end {
            return sunset_blend(hour, HourRange::new(timing.sunset_begin, end));
        }

        let slot = if hour >= end || hour <= start {
            WeatherSlot::Night
        } else {
            WeatherSlot::Day
        };

        Self {
            first: slot,
            second: None,
            weight: BlendShare::new(1.0),
        }
    }
}

/// Blends a named edge slot into the night or day slot across an hour range.
fn edge_blend(
    hour: f32,
    range: HourRange,
    first: WeatherSlot,
    first_other: WeatherSlot,
    second_other: WeatherSlot,
) -> SlotBlend {
    let half = (range.end - range.start) * 0.5;
    let middle = range.start + half;

    if hour < middle {
        return SlotBlend {
            first,
            second: Some(first_other),
            weight: BlendShare::new(1.0 - (middle - hour) / half),
        };
    }

    SlotBlend {
        first,
        second: Some(second_other),
        weight: BlendShare::new(1.0 - (hour - middle) / half),
    }
}

/// Blends the sunrise, night and day slots around sunrise.
fn sunrise_blend(hour: f32, range: HourRange) -> SlotBlend {
    edge_blend(
        hour,
        range,
        WeatherSlot::Sunrise,
        WeatherSlot::Night,
        WeatherSlot::Day,
    )
}

/// Blends two adjacent daylight slots linearly over an hour range.
fn between_blend(
    hour: f32,
    range: HourRange,
    first: WeatherSlot,
    second: WeatherSlot,
) -> SlotBlend {
    let span = range.end - range.start;

    SlotBlend {
        first,
        second: Some(second),
        weight: BlendShare::new(1.0 - (range.end - hour) / span),
    }
}

/// Blends the sunset, day and night slots around sunset.
fn sunset_blend(hour: f32, range: HourRange) -> SlotBlend {
    edge_blend(
        hour,
        range,
        WeatherSlot::Sunset,
        WeatherSlot::Day,
        WeatherSlot::Night,
    )
}

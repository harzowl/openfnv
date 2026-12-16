//! Colour conversion between retail display values and Bevy's linear working space.

use bevy::color::LinearRgba;
use bevy::prelude::*;

/// Converts one retail normalized RGBA colour into linear RGBA.
///
/// Retail weather, sky and image-space colours are normalized channel values
/// written directly to the back buffer, so they behave as sRGB display values.
/// Bevy renders and blends in linear space and encodes to an sRGB target, so
/// those values must be decoded before they enter the renderer.
#[must_use]
pub(crate) fn srgb_rgba(color: [f32; 4]) -> [f32; 4] {
    let linear = LinearRgba::from(Srgba::new(color[0], color[1], color[2], color[3]));

    linear.to_f32_array()
}

/// Builds a Bevy colour from retail normalized RGB channels.
#[must_use]
pub(crate) fn retail_color(channels: [f32; 3]) -> Color {
    Color::srgb(channels[0], channels[1], channels[2])
}

/// Builds a Bevy colour from retail normalized RGB channels and an alpha.
#[must_use]
pub(crate) fn retail_color_alpha(channels: [f32; 3], alpha: f32) -> Color {
    retail_color_scaled_alpha(channels, alpha, 1.0)
}

/// Builds a Bevy colour after scaling the stored RGB channels.
#[must_use]
pub(crate) fn retail_color_scaled_alpha(channels: [f32; 3], alpha: f32, scale: f32) -> Color {
    Color::srgba(
        channels[0] * scale,
        channels[1] * scale,
        channels[2] * scale,
        alpha,
    )
}

/// Scales the stored RGB channels of a normalized RGBA colour.
#[must_use]
pub(crate) fn scale_color(color: [f32; 4], scale: f32) -> [f32; 4] {
    [
        color[0] * scale,
        color[1] * scale,
        color[2] * scale,
        color[3],
    ]
}

#[cfg(test)]
mod tests;

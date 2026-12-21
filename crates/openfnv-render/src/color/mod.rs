//! Colour conversion between retail display values and Bevy's linear working space.

use bevy::color::LinearRgba;
use bevy::prelude::*;
use openfnv_core::{Rgb, Rgba};

/// Converts one retail normalized RGBA colour into linear RGBA.
///
/// Retail weather, sky and image-space colours are normalized channel values
/// written directly to the back buffer, so they behave as sRGB display values.
/// Bevy renders and blends in linear space and encodes to an sRGB target, so
/// those values must be decoded before they enter the renderer.
#[must_use]
pub(crate) fn srgb_rgba(color: Rgba) -> Rgba {
    let linear = LinearRgba::from(Srgba::new(color.red, color.green, color.blue, color.alpha));
    let values = linear.to_f32_array();

    Rgba::new(values[0], values[1], values[2], values[3])
}

/// Builds a Bevy colour from retail normalized RGB channels.
#[must_use]
pub(crate) fn retail_color(channels: Rgb) -> Color {
    Color::srgb(channels.red, channels.green, channels.blue)
}

/// Builds a Bevy colour from retail normalized RGB channels and an alpha.
#[must_use]
pub(crate) fn retail_color_alpha(channels: Rgb, alpha: f32) -> Color {
    retail_color_scaled_alpha(channels, alpha, 1.0)
}

/// Builds a Bevy colour after scaling the stored RGB channels.
#[must_use]
pub(crate) fn retail_color_scaled_alpha(channels: Rgb, alpha: f32, scale: f32) -> Color {
    Color::srgba(
        channels.red * scale,
        channels.green * scale,
        channels.blue * scale,
        alpha,
    )
}

/// Scales the stored RGB channels of a normalized RGBA colour.
#[must_use]
pub(crate) fn scale_color(color: Rgba, scale: f32) -> Rgba {
    Rgba::new(
        color.red * scale,
        color.green * scale,
        color.blue * scale,
        color.alpha,
    )
}

#[cfg(test)]
mod tests;

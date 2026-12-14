//! Shared temporary UI styling helpers.

use bevy::prelude::*;

/// Builds the default UI font at the given logical pixel size.
pub(crate) fn font(size: f32) -> TextFont {
    TextFont {
        font_size: bevy::text::FontSize::Px(size),
        ..TextFont::default()
    }
}

/// Builds white text with the given logical pixel size.
pub(crate) fn text(content: impl Into<String>, size: f32) -> (Text, TextFont, TextColor) {
    (Text::new(content), font(size), TextColor(Color::WHITE))
}

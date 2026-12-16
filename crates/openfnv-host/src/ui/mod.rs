//! Shared temporary UI styling helpers.

pub(crate) mod crosshair;
pub(crate) mod toast;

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

/// Builds a full-viewport node that centres its children.
pub(crate) fn centered_overlay() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        top: Val::Px(0.0),
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..Node::default()
    }
}

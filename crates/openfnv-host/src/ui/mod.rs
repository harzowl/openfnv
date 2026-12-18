//! Shared UI styling helpers and HUD elements.

pub(crate) mod reticle;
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

/// Builds an absolute full-viewport node.
pub(crate) fn fullscreen_overlay() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        top: Val::Px(0.0),
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..Node::default()
    }
}

/// Builds a full-viewport node that centres its children.
pub(crate) fn centered_overlay() -> Node {
    Node {
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..fullscreen_overlay()
    }
}

/// Shows or hides one UI root without triggering layout when unchanged.
pub(crate) fn set_visibility(visible: bool, node: &mut Node, visibility: &mut Visibility) {
    let display = if visible {
        Display::Flex
    } else {
        Display::None
    };
    let target = if visible {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };

    if node.display != display {
        node.display = display;
    }

    if *visibility != target {
        *visibility = target;
    }
}

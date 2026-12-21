//! Shared UI styling helpers and HUD elements.

pub(crate) mod reticle;
pub(crate) mod toast;

use bevy::ecs::query::QueryData;
use bevy::prelude::Node as UiNode;
use bevy::prelude::*;

/// Text entity bundle with the shared white colour used by static labels.
#[derive(Bundle)]
pub(crate) struct UiText {
    /// Text payload displayed by the label.
    pub(crate) text: Text,

    /// Font family and logical pixel size applied to the label.
    pub(crate) font: TextFont,

    /// Foreground colour, white unless the caller overrides it.
    pub(crate) color: TextColor,
}

/// Empty text node body used by pooled labels and editable fields.
pub(crate) fn empty_text() -> Text {
    Text::new("")
}

/// Returns absolute positioning for overlay nodes.
pub(crate) fn absolute_position() -> PositionType {
    PositionType::Absolute
}

/// Returns the hidden display mode for pooled or inactive nodes.
pub(crate) fn hidden_display() -> Display {
    Display::None
}

/// Returns zero logical pixels.
pub(crate) fn zero_px() -> Val {
    Val::Px(0.0)
}

/// Returns a full-width percentage value.
pub(crate) fn full_percent() -> Val {
    Val::Percent(100.0)
}

/// Returns column flex direction.
pub(crate) fn column_flex() -> FlexDirection {
    FlexDirection::Column
}

/// Returns row flex direction.
pub(crate) fn row_flex() -> FlexDirection {
    FlexDirection::Row
}

/// Returns centered cross-axis alignment.
pub(crate) fn center_align() -> AlignItems {
    AlignItems::Center
}

/// Returns centered main-axis justification.
pub(crate) fn center_justify() -> JustifyContent {
    JustifyContent::Center
}

/// Returns zero flex shrink.
pub(crate) fn no_flex_shrink() -> f32 {
    0.0
}

/// Returns full remaining-space growth for flex children.
pub(crate) fn grow_flex() -> f32 {
    1.0
}

/// Builds the default UI font at the given logical pixel size.
pub(crate) fn font(size: f32) -> TextFont {
    TextFont {
        font_size: bevy::text::FontSize::Px(size),
        ..TextFont::default()
    }
}

impl UiText {
    /// Builds white text with the given logical pixel size.
    pub(crate) fn new(content: impl Into<String>, size: f32) -> Self {
        Self {
            text: Text::new(content),
            font: font(size),
            color: TextColor(Color::WHITE),
        }
    }

    /// Builds standard white body text at 16 logical pixels.
    pub(crate) fn body(content: impl Into<String>) -> Self {
        Self::new(content, 16.0)
    }
}

/// Builds an absolute full-viewport node.
pub(crate) fn fullscreen_overlay() -> Node {
    Node {
        position_type: absolute_position(),
        left: zero_px(),
        top: zero_px(),
        width: full_percent(),
        height: Val::Percent(100.0),
        ..Node::default()
    }
}

/// Builds a full-viewport node that centres its children.
pub(crate) fn centered_overlay() -> Node {
    Node {
        justify_content: center_justify(),
        align_items: center_align(),
        ..fullscreen_overlay()
    }
}

/// Builds an absolute node relative to its parent's top-left corner.
pub(crate) fn absolute_node(left: Val, top: Val) -> Node {
    Node {
        position_type: absolute_position(),
        left,
        top,
        ..Node::default()
    }
}

/// Logical-pixel rectangle used by reticle and console layout overlays.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct PixelRect {
    /// Left edge in logical pixels.
    pub left: f32,

    /// Top edge in logical pixels.
    pub top: f32,

    /// Rectangle width in logical pixels.
    pub width: f32,

    /// Rectangle height in logical pixels.
    pub height: f32,
}

/// Mutable layout node and visibility pair queried by overlay systems.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct NodeVisibilityQuery {
    /// Layout node whose display property follows overlay visibility.
    pub(crate) node: &'static mut UiNode,

    /// Bevy visibility state paired with the layout node.
    pub(crate) visibility: &'static mut Visibility,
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

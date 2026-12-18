//! Formatting helpers shared by menu labels and disabled colours.

use bevy::prelude::*;

/// Dims a colour when its menu control is disabled.
pub(crate) fn control_color(color: Color, disabled: bool) -> Color {
    if disabled {
        color.with_alpha(color.alpha() * 0.4)
    } else {
        color
    }
}

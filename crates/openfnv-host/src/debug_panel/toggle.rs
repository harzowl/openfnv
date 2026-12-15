//! Shared label-left, switch-right layout for boolean toggles.
// TODO(#266): remove with the retail settings screens.

use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::{ACTIVE_BACKGROUND, control_color};

/// Width of a toggle switch track in logical pixels.
const TRACK_WIDTH: f32 = 46.0;

/// Height of a toggle switch track in logical pixels.
const TRACK_HEIGHT: f32 = 24.0;

/// Inner padding between the switch track and knob in logical pixels.
const TRACK_PADDING: f32 = 3.0;

/// Diameter of the sliding toggle knob in logical pixels.
const KNOB_SIZE: f32 = 18.0;

/// Background colour of a toggle switch track.
const TRACK_BACKGROUND: Color = Color::srgba(0.12, 0.12, 0.12, 0.95);

/// Knob colour while a toggle is off.
const KNOB_OFF: Color = Color::srgb(0.55, 0.55, 0.55);

/// Spawns a row with its label on the left and sliding switch on the right.
pub(crate) fn spawn_row<B: Component, T: Component, K: Component, L: Component>(
    parent: &mut ChildSpawnerCommands<'_>,
    label: &str,
    label_marker: L,
    button: B,
    track: T,
    knob: K,
) {
    parent
        .spawn((
            Node {
                width: Val::Percent(100.0),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..Node::default()
            },
            RelativeCursorPosition::default(),
            button,
        ))
        .with_children(|row| {
            row.spawn((crate::ui::text(label, 16.0), label_marker));
            row.spawn((
                switch_track_node(),
                BackgroundColor(TRACK_BACKGROUND),
                track,
            ))
            .with_children(|parent| {
                parent.spawn((switch_knob_node(), BackgroundColor(ACTIVE_BACKGROUND), knob));
            });
        });
}

/// Builds the square switch track node.
fn switch_track_node() -> Node {
    Node {
        width: Val::Px(TRACK_WIDTH),
        height: Val::Px(TRACK_HEIGHT),
        padding: UiRect::all(Val::Px(TRACK_PADDING)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::FlexEnd,
        ..Node::default()
    }
}

/// Builds the square switch knob node.
fn switch_knob_node() -> Node {
    Node {
        width: Val::Px(KNOB_SIZE),
        height: Val::Px(KNOB_SIZE),
        ..Node::default()
    }
}

/// Moves the switch knob left when off and right when on.
pub(crate) fn set_track(track: &mut Node, on: bool) {
    let alignment = if on {
        JustifyContent::FlexEnd
    } else {
        JustifyContent::FlexStart
    };

    if track.justify_content != alignment {
        track.justify_content = alignment;
    }
}

/// Updates the switch track background for its disabled state.
pub(crate) fn set_track_background(background: &mut BackgroundColor, disabled: bool) {
    let color = control_color(TRACK_BACKGROUND, disabled);

    if background.0 != color {
        background.0 = color;
    }
}

/// Accents the switch knob while on and dims it while off or disabled.
pub(crate) fn set_knob(knob: &mut BackgroundColor, on: bool, disabled: bool) {
    let base = if on { ACTIVE_BACKGROUND } else { KNOB_OFF };
    let color = control_color(base, disabled);

    if knob.0 != color {
        knob.0 = color;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switch_moves_left_when_off_and_right_when_on() {
        let mut track = switch_track_node();

        set_track(&mut track, false);
        assert_eq!(track.justify_content, JustifyContent::FlexStart);

        set_track(&mut track, true);
        assert_eq!(track.justify_content, JustifyContent::FlexEnd);
    }

    #[test]
    fn switch_knob_accents_only_when_on() {
        let mut knob = BackgroundColor(KNOB_OFF);

        set_knob(&mut knob, true, false);
        assert_eq!(knob.0, ACTIVE_BACKGROUND);

        set_knob(&mut knob, false, false);
        assert_eq!(knob.0, KNOB_OFF);
    }
}

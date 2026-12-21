//! Console mouse resizing, output/input selection and wheel scrolling.

use bevy::input::mouse::{MouseButton, MouseScrollUnit};
use bevy::prelude::*;
use bevy::window::Window;

use crate::console::ui::params::ConsoleInput;
use crate::console::ui::{
    CONSOLE_LINE_HEIGHT, ConsoleInputRow, ConsoleOutputViewport, ConsoleScrollbarTrack,
    ConsoleSuggestionList,
};
use crate::console::{ConsoleMetrics, ConsoleState};

/// Pointer target currently being dragged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DragTarget {
    /// Selecting text in the scrollback buffer.
    Output,

    /// Selecting text in the input line.
    Input,
}

/// Minimum pointer travel before a press becomes a text drag selection.
const DRAG_THRESHOLD: f32 = 4.0;

/// Timing, position and repeat count of one console click.
#[derive(Debug, Clone, Copy)]
struct ClickState {
    /// Time in seconds when the click occurred.
    time: f32,

    /// Window cursor position when the click occurred.
    position: Option<Vec2>,

    /// Consecutive click count capped at three.
    count: u8,
}

/// Last click used to count double and triple clicks on one console region.
#[derive(Debug, Clone, Copy)]
struct ClickRecord {
    /// Region that received the click.
    target: DragTarget,

    /// Timing, position and repeat count of the click.
    state: ClickState,
}

impl std::ops::Deref for ClickRecord {
    type Target = ClickState;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl std::ops::DerefMut for ClickRecord {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}

mod interaction;

pub(crate) use interaction::ConsoleInteraction;

impl ConsoleInput<'_, '_> {
    /// Applies mouse resizing, selection clicks/drags and wheel scrolling.
    pub(crate) fn handle_pointer(
        &mut self,
        console: &mut ConsoleState,
        interaction: &mut ConsoleInteraction,
    ) {
        let cursor_window = self
            .queries
            .windows
            .iter()
            .next()
            .and_then(Window::cursor_position);
        let window_height = self
            .queries
            .windows
            .iter()
            .next()
            .map_or(0.0, Window::height);
        let left = MouseButton::Left;

        if self.mouse.just_released(left) {
            interaction.drag = None;
            interaction.drag_origin = None;
            interaction.resizing = false;
            interaction.scrollbar_drag = false;
        }

        let just_pressed = self.mouse.just_pressed(left);

        update_popup_hover(self, console);

        if just_pressed {
            start_pointer_press(self, cursor_window, console, interaction);
        }

        if self.mouse.pressed(left) && !just_pressed {
            continue_pointer_drag(self, cursor_window, window_height, console, interaction);
        }

        handle_wheel_scroll(self, console);
        update_popup_hover(self, console);
    }
}

/// Routes a left press to resizing or text-selection start.
fn start_pointer_press(
    input: &ConsoleInput<'_, '_>,
    cursor_window: Option<Vec2>,
    console: &mut ConsoleState,
    interaction: &mut ConsoleInteraction,
) {
    if input
        .queries
        .handles
        .iter()
        .any(|cursor| cursor.cursor_over)
    {
        interaction.resizing = true;
        interaction.drag = None;
        interaction.drag_origin = None;

        return;
    }

    if start_suggestion_press(input, console, interaction) {
        return;
    }

    if start_scrollbar_press(input, console, interaction) {
        return;
    }

    if let Some(view) = HoveredView::hovered::<ConsoleOutputViewport>(&input.queries.output_views)
        && let Some(local) = local_point(view.cursor, view.node)
        && let Some(cell) = OutputCell::from_point(console, local, &input.metrics)
    {
        let count = click_count(interaction, DragTarget::Output, &input.time, cursor_window);
        interaction.drag = Some(DragTarget::Output);
        interaction.drag_origin = cursor_window;
        select_output_click(console, count, cell.line, cell.column);

        return;
    }

    start_input_selection(input, cursor_window, console, interaction);
}

/// Activates a suggestion row when the pointer is over the completion popup.
fn start_suggestion_press(
    input: &ConsoleInput<'_, '_>,
    console: &mut ConsoleState,
    interaction: &mut ConsoleInteraction,
) -> bool {
    if let Some(view) =
        HoveredView::hovered::<ConsoleSuggestionList>(&input.queries.suggestion_lists)
        && let Some(local) = local_point(view.cursor, view.node)
        && let Some(row) = suggestion_row(local, &input.metrics)
    {
        interaction.drag = None;
        interaction.drag_origin = None;
        console.click_completion_row(row);

        return true;
    }

    false
}

/// Begins a scrollbar drag when the pointer is over the output scrollbar track.
fn start_scrollbar_press(
    input: &ConsoleInput<'_, '_>,
    console: &mut ConsoleState,
    interaction: &mut ConsoleInteraction,
) -> bool {
    if console.output_scrollbar().is_some()
        && let Some(view) =
            HoveredView::hovered::<ConsoleScrollbarTrack>(&input.queries.scrollbar_tracks)
        && let Some(local) = local_point(view.cursor, view.node)
    {
        interaction.scrollbar_drag = true;
        interaction.drag = None;
        interaction.drag_origin = None;
        scrollbar_pointer(local, view.node, console);

        return true;
    }

    false
}

/// Starts one input-line selection click when the pointer is over the input row.
fn start_input_selection(
    input: &ConsoleInput<'_, '_>,
    cursor_window: Option<Vec2>,
    console: &mut ConsoleState,
    interaction: &mut ConsoleInteraction,
) {
    if let Some(view) = HoveredView::hovered::<ConsoleInputRow>(&input.queries.input_rows)
        && let Some(local) = local_point(view.cursor, view.node)
    {
        let count = click_count(interaction, DragTarget::Input, &input.time, cursor_window);
        let column = console.input_column(local, &input.metrics);
        interaction.drag = Some(DragTarget::Input);
        interaction.drag_origin = cursor_window;
        select_input_click(console, count, column);
    }
}

/// Continues an active resize or selection drag while the button remains held.
fn continue_pointer_drag(
    input: &ConsoleInput<'_, '_>,
    cursor_window: Option<Vec2>,
    window_height: f32,
    console: &mut ConsoleState,
    interaction: &ConsoleInteraction,
) {
    if interaction.resizing {
        resize_console(cursor_window, window_height, console);

        return;
    }

    if interaction.scrollbar_drag {
        drag_scrollbar(input, console);

        return;
    }

    let Some(target) = interaction.drag else {
        return;
    };

    if !drag_exceeded(interaction.drag_origin, cursor_window, DRAG_THRESHOLD) {
        return;
    }

    match target {
        DragTarget::Output => drag_output(input, console),
        DragTarget::Input => drag_input(input, console),
    }
}

/// Scrolls the output viewport when the wheel moves over the console root.
fn handle_wheel_scroll(input: &ConsoleInput<'_, '_>, console: &mut ConsoleState) {
    if input.scroll.delta.y == 0.0 {
        return;
    }

    let rows = wheel_rows(input);

    if HoveredView::hovered::<ConsoleSuggestionList>(&input.queries.suggestion_lists).is_some() {
        let direction = if input.scroll.delta.y > 0.0 { -1 } else { 1 };

        console.scroll_completion(direction * rows as isize);

        return;
    }

    if !input.queries.roots.iter().any(|cursor| cursor.cursor_over) {
        return;
    }

    if input.scroll.delta.y > 0.0 {
        console.scroll_output_up(rows);
    } else {
        console.scroll_output_down(rows);
    }
}

/// Converts one wheel event into a positive row count.
fn wheel_rows(input: &ConsoleInput<'_, '_>) -> usize {
    match input.scroll.unit {
        MouseScrollUnit::Line => (input.scroll.delta.y.abs() * 3.0).ceil() as usize,
        MouseScrollUnit::Pixel => {
            (input.scroll.delta.y.abs() / CONSOLE_LINE_HEIGHT).ceil() as usize
        }
    }
    .max(1)
}

/// Updates hovered suggestion row from the pointer position.
fn update_popup_hover(input: &ConsoleInput<'_, '_>, console: &mut ConsoleState) {
    let row = HoveredView::hovered::<ConsoleSuggestionList>(&input.queries.suggestion_lists)
        .and_then(|view| local_point(view.cursor, view.node))
        .and_then(|local| suggestion_row(local, &input.metrics));

    match row {
        Some(row) => console.hover_completion_row(row),
        None => console.clear_completion_hover(),
    }
}

/// Maps a local popup list point to a visible candidate row.
fn suggestion_row(local: Vec2, metrics: &ConsoleMetrics) -> Option<usize> {
    if local.y < 0.0 {
        return None;
    }

    Some((local.y / metrics.line_height()).floor() as usize)
}

/// Continues a scrollbar drag from the hovering track coordinates.
fn drag_scrollbar(input: &ConsoleInput<'_, '_>, console: &mut ConsoleState) {
    let Some(view) = input.queries.scrollbar_tracks.iter().next() else {
        return;
    };
    let Some(local) = local_point(view.cursor, view.node) else {
        return;
    };

    scrollbar_pointer(local, view.node, console);
}

/// Maps the vertical scrollbar pointer position to a scroll fraction.
fn scrollbar_pointer(local: Vec2, node: &ComputedNode, console: &mut ConsoleState) {
    let height = node.size().y * node.inverse_scale_factor();
    let Some(scrollbar) = console.output_scrollbar() else {
        return;
    };

    if height <= 0.0 {
        return;
    }

    let cursor_fraction = (local.y / height).clamp(0.0, 1.0);
    let travel = (1.0 - scrollbar.thumb_fraction).max(f32::EPSILON);
    let position = ((cursor_fraction - scrollbar.thumb_fraction * 0.5) / travel).clamp(0.0, 1.0);

    console.scroll_output_to_fraction(position);
}

/// Applies a click count to output selection behavior.
fn select_output_click(console: &mut ConsoleState, count: u8, line: usize, column: usize) {
    match count {
        2 => console.select_output_word_at(line, column),
        3 => console.select_output_line_at(line),
        _ => console.begin_output_selection(line, column),
    }
}

/// Applies a click count to input selection behavior.
fn select_input_click(console: &mut ConsoleState, count: u8, column: usize) {
    match count {
        2 => {
            console.select_input_word_at(column);
        }
        3 => {
            console.select_input_line();
        }
        _ => {
            console.click_input_column(column, false);
        }
    }
}

/// Extends an output selection while the pointer moves.
fn drag_output(input: &ConsoleInput<'_, '_>, console: &mut ConsoleState) {
    let Some(view) = input.queries.output_views.iter().next() else {
        return;
    };

    let Some(local) = local_point(view.cursor, view.node) else {
        return;
    };

    if let Some(cell) = OutputCell::from_point(console, local, &input.metrics) {
        console.extend_output_selection(cell.line, cell.column);
    }
}

/// Extends an input selection while the pointer moves.
fn drag_input(input: &ConsoleInput<'_, '_>, console: &mut ConsoleState) {
    let Some(view) = input.queries.input_rows.iter().next() else {
        return;
    };

    let Some(local) = local_point(view.cursor, view.node) else {
        return;
    };

    let column = console.input_column(local, &input.metrics);
    console.drag_input_column(column);
}

/// Resizes the console panel from the window cursor height.
fn resize_console(cursor_window: Option<Vec2>, window_height: f32, console: &mut ConsoleState) {
    let Some(cursor) = cursor_window else {
        return;
    };

    if window_height > 0.0 {
        console.set_height_fraction(1.0 - cursor.y / window_height);
    }
}

mod geometry;

use geometry::{HoveredView, OutputCell, click_count, drag_exceeded, local_point};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stationary_pointer_does_not_start_a_drag() {
        let origin = Some(Vec2::new(100.0, 100.0));
        let jitter = Some(Vec2::new(101.0, 101.0));
        let moved = Some(Vec2::new(105.0, 100.0));

        assert!(!drag_exceeded(origin, origin, DRAG_THRESHOLD));
        assert!(!drag_exceeded(origin, jitter, DRAG_THRESHOLD));
        assert!(drag_exceeded(origin, moved, DRAG_THRESHOLD));
        assert!(!drag_exceeded(None, moved, DRAG_THRESHOLD));
    }
}

//! Diagnostic overlay and debug panel model state.

use openfnv_core::Seconds;

use crate::CachedText;

/// Category tabs in the F4 debug panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugTab {
    /// A linked settings page, indexed in the F4 panel's page list.
    InGame {
        /// Index into the debug panel pages.
        index: usize,
    },
}

impl Default for DebugTab {
    fn default() -> Self {
        Self::InGame { index: 0 }
    }
}

/// Visibility toggles for the diagnostic overlay and debug panel.
#[derive(Debug, Default)]
struct DebugPanels {
    /// Whether F3 shows the performance and coordinate overlay.
    overlay_visible: bool,

    /// Whether F4 shows the debug settings panel.
    panel_visible: bool,
}

impl DebugPanels {
    /// Toggles the F3 diagnostic overlay.
    fn toggle_overlay(&mut self) {
        self.overlay_visible = !self.overlay_visible;
    }

    /// Toggles the F4 debug panel.
    fn toggle_panel(&mut self) {
        self.panel_visible = !self.panel_visible;
    }

    /// Returns whether the F3 diagnostic overlay is visible.
    const fn overlay_visible(&self) -> bool {
        self.overlay_visible
    }

    /// Returns whether the F4 debug panel is visible.
    const fn panel_visible(&self) -> bool {
        self.panel_visible
    }

    /// Sets whether the F3 diagnostic overlay is visible.
    fn set_overlay_visible(&mut self, visible: bool) {
        self.overlay_visible = visible;
    }

    /// Sets whether the F4 debug panel is visible.
    fn set_panel_visible(&mut self, visible: bool) {
        self.panel_visible = visible;
    }
}

/// One-second frame rate computed from counted frame deltas.
#[derive(Debug, Default)]
struct FpsMeter {
    /// Frames per second from the last completed one-second poll.
    fps: f32,

    /// Frames counted in the current poll interval.
    frames: u32,

    /// Seconds elapsed in the current poll interval.
    elapsed: f32,
}

impl FpsMeter {
    /// Returns the current one-second frame rate.
    const fn fps(&self) -> f32 {
        self.fps
    }

    /// Counts one frame and refreshes the rate once per elapsed second.
    fn update(&mut self, delta: Seconds) {
        let delta = delta.value();

        if delta <= 0.0 {
            return;
        }

        self.frames = self.frames.saturating_add(1);
        self.elapsed += delta;

        if self.elapsed >= 1.0 {
            self.fps = self.frames as f32 / self.elapsed;
            self.frames = 0;
            self.elapsed = 0.0;
        }
    }
}

/// Input-keyed cached diagnostic readout text.
#[derive(Debug, Default)]
struct DebugReadout {
    /// Cheap input key that produced the cached F3 readout.
    key: Option<u64>,

    /// Cached F3 readout text.
    text: CachedText,
}

impl DebugReadout {
    /// Returns whether the cached readout matches the current input key.
    fn matches(&self, key: u64) -> bool {
        self.key == Some(key) && !self.text.value().is_empty()
    }

    /// Stores one formatted readout for its input key.
    fn set(&mut self, key: u64, text: impl Into<String>) {
        self.key = Some(key);

        let _ = self.text.set(text);
    }

    /// Returns the cached readout text.
    fn text(&self) -> &str {
        self.text.value()
    }
}

/// Diagnostic overlay and debug panel visibility plus one-second frame rate.
#[derive(Debug, Default)]
pub struct DebugUi {
    /// Overlay and panel visibility state.
    panels: DebugPanels,

    /// Active category tab in the F4 debug panel.
    pub active_tab: DebugTab,

    /// Frame rate counter for the diagnostic overlay.
    fps: FpsMeter,

    /// Cached F3 readout key and text.
    readout: DebugReadout,
}

impl DebugUi {
    /// Toggles the F3 diagnostic overlay.
    pub fn toggle_overlay(&mut self) {
        self.panels.toggle_overlay();
    }

    /// Toggles the F4 debug panel.
    pub fn toggle_panel(&mut self) {
        self.panels.toggle_panel();
    }

    /// Returns whether the F3 diagnostic overlay is visible.
    #[must_use]
    pub const fn overlay_visible(&self) -> bool {
        self.panels.overlay_visible()
    }

    /// Returns whether the F4 debug panel is visible.
    #[must_use]
    pub const fn panel_visible(&self) -> bool {
        self.panels.panel_visible()
    }

    /// Sets whether the F3 diagnostic overlay is visible.
    pub fn set_overlay_visible(&mut self, visible: bool) {
        self.panels.set_overlay_visible(visible);
    }

    /// Sets whether the F4 debug panel is visible.
    pub fn set_panel_visible(&mut self, visible: bool) {
        self.panels.set_panel_visible(visible);
    }

    /// Returns the current one-second frame rate.
    #[must_use]
    pub const fn fps(&self) -> f32 {
        self.fps.fps()
    }

    /// Returns whether the cached readout matches the current input key.
    #[must_use]
    pub fn readout_matches(&self, key: u64) -> bool {
        self.readout.matches(key)
    }

    /// Stores one formatted readout for its input key.
    pub fn set_readout(&mut self, key: u64, text: impl Into<String>) {
        self.readout.set(key, text);
    }

    /// Returns the cached readout text.
    #[must_use]
    pub fn readout_text(&self) -> &str {
        self.readout.text()
    }

    /// Counts frames and refreshes the FPS value once per second.
    pub fn update_fps(&mut self, delta: Seconds) {
        self.fps.update(delta);
    }
}

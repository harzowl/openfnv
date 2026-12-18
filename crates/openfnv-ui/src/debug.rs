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

/// Diagnostic overlay and debug panel visibility plus one-second frame rate.
#[derive(Debug)]
pub struct DebugUi {
    /// Whether F3 shows the performance and coordinate overlay.
    pub overlay_visible: bool,

    /// Whether F4 shows the debug settings panel.
    pub panel_visible: bool,

    /// Active category tab in the F4 debug panel.
    pub active_tab: DebugTab,

    /// Frames per second from the last completed one-second poll.
    fps: f32,

    /// Frames counted in the current poll interval.
    fps_frames: u32,

    /// Seconds elapsed in the current poll interval.
    fps_elapsed: f32,

    /// Cheap input key that produced the cached F3 readout.
    readout_key: Option<u64>,

    /// Cached F3 readout text.
    readout: CachedText,
}

impl Default for DebugUi {
    fn default() -> Self {
        Self {
            overlay_visible: false,
            panel_visible: false,
            active_tab: DebugTab::default(),
            fps: 0.0,
            fps_frames: 0,
            fps_elapsed: 0.0,
            readout_key: None,
            readout: CachedText::default(),
        }
    }
}

impl DebugUi {
    /// Toggles the F3 diagnostic overlay.
    pub fn toggle_overlay(&mut self) {
        self.overlay_visible = !self.overlay_visible;
    }

    /// Toggles the F4 debug panel.
    pub fn toggle_panel(&mut self) {
        self.panel_visible = !self.panel_visible;
    }

    /// Returns the current one-second frame rate.
    #[must_use]
    pub const fn fps(&self) -> f32 {
        self.fps
    }

    /// Returns whether the cached readout matches the current input key.
    #[must_use]
    pub fn readout_matches(&self, key: u64) -> bool {
        self.readout_key == Some(key) && !self.readout.value().is_empty()
    }

    /// Stores one formatted readout for its input key.
    pub fn set_readout(&mut self, key: u64, text: impl Into<String>) {
        self.readout_key = Some(key);

        let _ = self.readout.set(text);
    }

    /// Returns the cached readout text.
    #[must_use]
    pub fn readout_text(&self) -> &str {
        self.readout.value()
    }

    /// Counts frames and refreshes the FPS value once per second.
    pub fn update_fps(&mut self, delta: Seconds) {
        let delta = delta.value();

        if delta <= 0.0 {
            return;
        }

        self.fps_frames = self.fps_frames.saturating_add(1);
        self.fps_elapsed += delta;

        if self.fps_elapsed >= 1.0 {
            self.fps = self.fps_frames as f32 / self.fps_elapsed;
            self.fps_frames = 0;
            self.fps_elapsed = 0.0;
        }
    }
}

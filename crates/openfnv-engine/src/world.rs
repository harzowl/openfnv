//! Shared world-streaming settings.

use bevy::prelude::*;

/// Default radius of the full-detail cell ring, in cells.
pub const DEFAULT_RING_RADIUS: i32 = 3;

/// Smallest full-detail ring radius.
pub const MIN_RING_RADIUS: i32 = 1;

/// Largest full-detail ring radius.
pub const MAX_RING_RADIUS: i32 = 8;

/// Runtime radius of the full-detail cell ring.
#[derive(Debug, Clone, Copy, Resource)]
pub struct CellRingSettings {
    /// Radius in cells; the ring is `2 * radius + 1` cells wide.
    pub radius: i32,
}

impl Default for CellRingSettings {
    fn default() -> Self {
        Self {
            radius: DEFAULT_RING_RADIUS,
        }
    }
}

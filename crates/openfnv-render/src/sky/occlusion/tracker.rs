//! Retail three-slot sun occlusion result accumulator.

use super::{SUN_QUERY_MIN_VISIBLE_PIXELS, SUN_QUERY_PIXEL_CAP, SUN_QUERY_SLOTS};

/// One retail sun occlusion query slot.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct SunQueryEntry {
    /// Whether a query is in flight in this slot.
    pending: bool,

    /// Occlusion fraction produced by the last completed query.
    value: f32,

    /// Pixel count produced by the last completed query.
    pixels: u32,

    /// Number of frames this query has waited for a result.
    wait_frames: u32,
}

/// Retail three-slot sun occlusion result accumulator.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SunOcclusionTracker {
    /// Per-slot query state.
    entries: [SunQueryEntry; SUN_QUERY_SLOTS],

    /// Whether any slot is still waiting for a result.
    busy: bool,

    /// Last settled occlusion fraction.
    visibility: f32,
}

impl SunOcclusionTracker {
    /// Creates the tracker with the retail initial fully-occluded value.
    #[must_use]
    pub(crate) fn new() -> Self {
        Self {
            entries: [SunQueryEntry::default(); SUN_QUERY_SLOTS],
            busy: false,
            visibility: 1.0,
        }
    }

    /// Returns the last settled occlusion fraction.
    #[must_use]
    pub(crate) fn visibility(&self) -> f32 {
        self.visibility
    }

    /// Marks one slot pending when no query blocks issuance.
    pub(crate) fn issue(&mut self, slot: usize) -> bool {
        if self.busy {
            return false;
        }

        let Some(entry) = self.entries.get_mut(slot) else {
            return false;
        };

        if entry.pending {
            return false;
        }

        entry.pending = true;
        entry.pixels = 0;
        entry.wait_frames = 0;

        true
    }

    /// Polls pending slots and aggregates their results when all settle.
    ///
    /// `completed` is the pixel count of the single outstanding query. Not
    /// every call has a ready result, matching the non-blocking retail query
    /// poll.
    pub(crate) fn update_queries(&mut self, completed: Option<u32>) {
        if let Some(count) = completed
            && let Some(entry) = self.entries.iter_mut().find(|entry| entry.pending)
        {
            entry.value = query_visibility(count);
            entry.pixels = count;
            entry.pending = false;
        }

        let (smallest, largest, settled) = self.aggregate_entries();

        if !settled {
            return;
        }

        self.busy = false;
        self.visibility = if smallest < SUN_QUERY_MIN_VISIBLE_PIXELS {
            1.0
        } else {
            largest
        };

        for entry in &mut self.entries {
            entry.value = 0.0;
            entry.pixels = 0;
        }
    }

    /// Advances pending waits and returns the aggregate pixels, visibility and
    /// settled flag.
    fn aggregate_entries(&mut self) -> (u32, f32, bool) {
        let mut smallest = 0x7fff_ffffu32;
        let mut largest = 0.0f32;
        let mut settled = true;

        for entry in &mut self.entries {
            if entry.pending {
                entry.wait_frames = entry.wait_frames.wrapping_add(1);
                self.busy = true;
                settled = false;
            }

            if entry.value > 0.0 || entry.pixels != 0 {
                if entry.pixels < smallest {
                    smallest = entry.pixels;
                }

                if entry.value > largest {
                    largest = entry.value;
                }
            }
        }

        (smallest, largest, settled)
    }
}

/// Maps a visible fragment count to the retail occlusion fraction.
pub(super) fn query_visibility(count: u32) -> f32 {
    if count == 0 {
        return 1.0;
    }

    let limited = count.min(SUN_QUERY_PIXEL_CAP) as f32;

    (1.0 - f64::from(limited) / f64::from(SUN_QUERY_PIXEL_CAP)) as f32
}

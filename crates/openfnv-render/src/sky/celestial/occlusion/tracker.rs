//! Retail three-slot sun occlusion result accumulator.

use super::{SUN_QUERY_MIN_VISIBLE_PIXELS, SUN_QUERY_PIXEL_CAP};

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

/// Three named retail sun occlusion query slots in issuance order.
#[derive(Debug, Clone, PartialEq, Default)]
struct SunQuerySlots {
    /// First slot, corresponding to retail index zero.
    first: SunQueryEntry,

    /// Second slot, corresponding to retail index one.
    second: SunQueryEntry,

    /// Third slot, corresponding to retail index two.
    third: SunQueryEntry,
}

impl SunQuerySlots {
    /// Returns the mutable entry for one retail slot index when in range.
    fn get_mut(&mut self, slot: usize) -> Option<&mut SunQueryEntry> {
        match slot {
            0 => Some(&mut self.first),
            1 => Some(&mut self.second),
            2 => Some(&mut self.third),
            _ => None,
        }
    }

    /// Iterates all three slots in retail issuance order.
    fn iter_mut(&mut self) -> impl Iterator<Item = &mut SunQueryEntry> {
        [&mut self.first, &mut self.second, &mut self.third].into_iter()
    }
}

/// Aggregated pixel, visibility and settlement state across query slots.
struct AggregatedEntries {
    /// Smallest settled pixel count among slots reporting a result.
    smallest_pixels: u32,

    /// Largest settled occlusion fraction among slots reporting a result.
    largest_visibility: f32,

    /// Whether no slot remains pending after this poll.
    settled: bool,
}

/// Query issuance and settled visibility state for the tracker.
#[derive(Debug, Clone, Copy, PartialEq)]
struct SunOcclusionSettlement {
    /// Whether any slot is still waiting for a result.
    busy: bool,

    /// Last settled occlusion fraction.
    visibility: f32,
}

impl SunOcclusionSettlement {
    /// Creates the retail initial idle and fully-occluded state.
    const fn new() -> Self {
        Self {
            busy: false,
            visibility: 1.0,
        }
    }

    /// Returns the last settled occlusion fraction.
    const fn visibility(self) -> f32 {
        self.visibility
    }

    /// Returns whether a pending slot currently blocks issuance.
    const fn is_busy(self) -> bool {
        self.busy
    }

    /// Records that at least one pending slot is still waiting.
    const fn mark_busy(&mut self) {
        self.busy = true;
    }

    /// Clears the busy state and stores the newly settled visibility.
    const fn settle(&mut self, visibility: f32) {
        self.busy = false;
        self.visibility = visibility;
    }
}

/// Retail three-slot sun occlusion result accumulator.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SunOcclusionTracker {
    /// Per-slot query state.
    entries: SunQuerySlots,

    /// Query issuance and settled visibility state.
    settlement: SunOcclusionSettlement,
}

impl SunOcclusionTracker {
    /// Creates the tracker with the retail initial fully-occluded value.
    #[must_use]
    pub(crate) fn new() -> Self {
        Self {
            entries: SunQuerySlots::default(),
            settlement: SunOcclusionSettlement::new(),
        }
    }

    /// Returns the last settled occlusion fraction.
    #[must_use]
    pub(crate) fn visibility(&self) -> f32 {
        self.settlement.visibility()
    }

    /// Marks one slot pending when no query blocks issuance.
    pub(crate) fn issue(&mut self, slot: usize) -> bool {
        if self.settlement.is_busy() {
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

        let aggregate = self.aggregate_entries();

        if !aggregate.settled {
            return;
        }

        let visibility = if aggregate.smallest_pixels < SUN_QUERY_MIN_VISIBLE_PIXELS {
            1.0
        } else {
            aggregate.largest_visibility
        };
        self.settlement.settle(visibility);

        for entry in self.entries.iter_mut() {
            entry.value = 0.0;
            entry.pixels = 0;
        }
    }

    /// Advances pending waits and returns the aggregate pixels, visibility and
    /// settled flag.
    fn aggregate_entries(&mut self) -> AggregatedEntries {
        let mut smallest = 0x7fff_ffffu32;
        let mut largest = 0.0f32;
        let mut settled = true;

        for entry in self.entries.iter_mut() {
            if entry.pending {
                entry.wait_frames = entry.wait_frames.wrapping_add(1);
                self.settlement.mark_busy();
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

        AggregatedEntries {
            smallest_pixels: smallest,
            largest_visibility: largest,
            settled,
        }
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

//! Parsed KF controller sequences and their sampling API.

use std::sync::Arc;

use openfnv_core::Seconds;
use openfnv_formats_nif::Nif;

use crate::interpolator::TransformInterpolator;
use crate::sample::KfPose;
use crate::{
    MAX_KF_BYTES,
    error::{KfError, Result},
};

/// One controller sequence parsed from a KF file.
#[derive(Debug, Clone, PartialEq)]
pub struct KfSequence {
    /// Sequence name from the root block.
    pub name: String,

    /// Sequence start time in seconds.
    pub start_time: f32,

    /// Sequence stop time in seconds.
    pub stop_time: f32,

    /// Effective playback duration.
    pub duration: f32,

    /// Raw `CycleType` word: 0 loops, 1 reverses, 2 clamps.
    pub cycle_type: u32,

    /// Playback frequency scale.
    pub frequency: f32,

    /// Accumulation root node name from the sequence.
    pub accum_root: Option<String>,

    /// Controlled nodes and their channel interpolators.
    pub tracks: Vec<ControllerTrack>,

    /// Embedded sequence text keys.
    pub text_keys: Vec<TextKey>,
}

/// One controlled node and its channel interpolator.
#[derive(Debug, Clone, PartialEq)]
pub struct ControllerTrack {
    /// Controlled scene-node name.
    pub node: String,

    /// Blend priority byte stored in the controlled block.
    pub priority: u8,

    /// NIF controller block type name from the string table, when present.
    pub controller_type: Option<String>,

    /// Interpolator identifier from the string table.
    pub interpolator_id: Option<String>,

    /// Parsed transform interpolator when the track animates a node.
    pub(crate) interpolator: Option<Box<TransformInterpolator>>,
}

/// One text key embedded in a sequence.
#[derive(Debug, Clone, PartialEq)]
pub struct TextKey {
    /// Event time in seconds from sequence start.
    pub time: f32,

    /// Event label text such as `start` or `StartLoop`.
    pub text: String,
}

impl KfSequence {
    /// Samples every transform track at one absolute sequence position.
    #[must_use]
    pub fn sample(&self, at: Seconds) -> KfPose {
        self.sample_at(at.value())
    }

    /// Returns the absolute loop span defined by `StartLoop` and `EndLoop`.
    #[must_use]
    pub fn loop_range(&self) -> (f32, f32) {
        let start_loop = self.text_key_time("StartLoop");
        let end_loop = self.text_key_time("EndLoop");

        if let (Some(start), Some(end)) = (start_loop, end_loop)
            && end > start
        {
            return (start, end);
        }

        let stop = self.stop_time.is_finite().then_some(self.stop_time);
        let end = self
            .text_keys
            .iter()
            .map(|key| key.time)
            .chain(stop)
            .fold(self.start_time, f32::max);

        (self.start_time, end)
    }

    /// Returns whether the sequence cycle type loops at its end.
    #[must_use]
    pub const fn cycles(&self) -> bool {
        self.cycle_type == 0
    }

    /// Returns the authored root speed from the accumulator-root track.
    ///
    /// The distance between the root translation at the loop bounds divided by
    /// the span gives the clip's natural ground speed in game units per second.
    #[must_use]
    pub fn root_speed(&self) -> Option<f32> {
        let root = self.accum_root.as_deref()?;
        let (start, end) = self.loop_range();
        let span = end - start;

        if span <= f32::EPSILON || !span.is_finite() {
            return None;
        }

        let first = self.sample_at(start).nodes.get(root)?.translation;
        let last = self.sample_at(end).nodes.get(root)?.translation;
        let distance =
            ((last.x - first.x).powi(2) + (last.y - first.y).powi(2) + (last.z - first.z).powi(2))
                .sqrt();

        (distance > 1.0e-4).then_some(distance / span)
    }

    /// Samples the sequence with its loop span wrapped from zero.
    #[must_use]
    pub fn sample_loop(&self, elapsed: Seconds) -> KfPose {
        let (start, end) = self.loop_range();
        let span = end - start;

        if span <= f32::EPSILON || !span.is_finite() {
            return self.sample_at(start);
        }

        self.sample_at(start + elapsed.value().rem_euclid(span))
    }

    /// Samples the sequence once and holds the final pose after the span.
    #[must_use]
    pub fn sample_clamped(&self, elapsed: Seconds) -> KfPose {
        let (start, end) = self.loop_range();
        let value = if elapsed.value().is_finite() {
            elapsed.value()
        } else {
            0.0
        };

        self.sample_at((start + value).clamp(start, end))
    }

    /// Returns text keys crossed in the half-open interval `(from, to]`.
    #[must_use]
    pub fn text_keys_between(&self, from: Seconds, to: Seconds) -> Vec<&TextKey> {
        let (from, to) = (from.value(), to.value());

        self.text_keys
            .iter()
            .filter(|key| key.time > from && key.time <= to)
            .collect()
    }

    /// Samples all tracks at an absolute time value in seconds.
    fn sample_at(&self, at: f32) -> KfPose {
        let mut nodes = std::collections::BTreeMap::new();

        for track in &self.tracks {
            if let Some(interpolator) = &track.interpolator {
                nodes.insert(
                    track.node.clone(),
                    crate::sample::sample_transform(interpolator, at),
                );
            }
        }

        KfPose {
            at: Seconds::new(at),
            nodes,
        }
    }

    /// Finds the first text key with the supplied label.
    fn text_key_time(&self, label: &str) -> Option<f32> {
        self.text_keys
            .iter()
            .find(|key| key.text.eq_ignore_ascii_case(label))
            .map(|key| key.time)
    }
}

/// Parses one KF or NIF animation container into its controller sequence.
pub fn parse(bytes: impl Into<Arc<[u8]>>) -> Result<KfSequence> {
    let bytes = bytes.into();

    if bytes.len() > MAX_KF_BYTES {
        return Err(KfError::TooLarge {
            limit: MAX_KF_BYTES,
        });
    }

    let nif = Nif::from_shared_bytes(bytes).map_err(|error| KfError::Container {
        detail: error.to_string(),
    })?;

    crate::parse::parse_sequence(&nif)
}

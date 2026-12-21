//! Runtime execution settings for quest script processing.

/// Processor count and quest-script processing switch for one runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RuntimeSettings {
    /// Logical processor count selecting the queued script task path.
    pub(super) processor_count: u32,

    /// Whether quest script processing is enabled.
    pub(super) scripts_enabled: bool,
}

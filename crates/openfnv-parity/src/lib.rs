#![deny(unsafe_code)]

//! Versioned schemas for the parity harness.
//!
//! These types are the contract between a scenario, its evidence and the
//! comparators. They do not contain game data. A scenario without an oracle
//! class or a determinism lane is invalid, and a manifest path must stay
//! relative to its run directory.

mod canonical;
mod compare;
mod envelope;
mod evidence;
mod fingerprint;
mod model;

pub use canonical::{CanonicalDump, CanonicalError, GroupDump, RecordDump, SubrecordDump};
pub use compare::{Difference, compare_exact};
pub use envelope::{EventEnvelope, StateEnvelope};
pub use evidence::{EvidenceError, EvidenceFile, EvidenceStore, RunRecord};
pub use fingerprint::{FingerprintEntry, content_fingerprint, sha256_bytes, sha256_file};
pub use model::{
    BuildInfo, Capture, DeterminismLane, FileHash, KnownDifference, Layer, Manifest, OracleClass,
    Outcome, PluginHash, Scenario, ScenarioStep, SchemaError, Side, Tolerance,
};

/// Manifest schema identifier.
pub const MANIFEST_SCHEMA: &str = "openfnv.parity.manifest/1";

/// State snapshot schema identifier.
pub const STATE_SCHEMA: &str = "openfnv.parity.state/1";

/// Event stream schema identifier.
pub const EVENT_SCHEMA: &str = "openfnv.parity.event/1";

/// Scenario schema identifier.
pub const SCENARIO_SCHEMA: &str = "openfnv.parity.scenario/1";

/// Tolerance schema identifier.
pub const TOLERANCE_SCHEMA: &str = "openfnv.parity.tolerance/1";

/// Known-difference schema identifier.
pub const KNOWN_DIFFERENCE_SCHEMA: &str = "openfnv.parity.known-difference/1";

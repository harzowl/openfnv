//! Schema types and validation.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use thiserror::Error;

use crate::{KNOWN_DIFFERENCE_SCHEMA, MANIFEST_SCHEMA, SCENARIO_SCHEMA, TOLERANCE_SCHEMA};

/// Acceptance layer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Layer {
    /// Dataset identity and form resolution.
    #[serde(rename = "L0")]
    L0,

    /// Snapshot state at rest.
    #[serde(rename = "L1")]
    L1,

    /// One rule from a fixed state.
    #[serde(rename = "L2")]
    L2,

    /// A short interaction sequence.
    #[serde(rename = "L3")]
    L3,

    /// Presentation at a fixed state.
    #[serde(rename = "L4")]
    L4,

    /// A long playthrough path.
    #[serde(rename = "L5")]
    L5,
}

/// Authority for an expected value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OracleClass {
    /// Retail runtime observation.
    Runtime,

    /// Public documentation.
    Documented,

    /// Decompilation lead, not authority.
    Decomp,

    /// Unconfirmed hypothesis.
    Hypothesis,
}

/// Allowed variation and comparison lane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeterminismLane {
    /// No variation after normalisation.
    Exact,

    /// Variation inside a declared band.
    Bounded,

    /// Distribution comparison.
    Statistical,
}

/// Which side of a comparison a run belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    /// The retail oracle.
    Oracle,

    /// The OpenFNV candidate.
    Candidate,
}

/// Result of one run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Outcome {
    /// The run passed its comparator.
    Pass,

    /// The run failed its comparator.
    Fail,

    /// The run could not be evaluated.
    Error,
}

/// Build identity recorded with evidence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildInfo {
    /// Product or executable name.
    pub name: String,

    /// Version or patch level.
    pub version: String,

    /// SHA-256 of the build artifact.
    pub sha256: String,
}

/// A plugin and its content hash.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginHash {
    /// Plugin file name.
    pub name: String,

    /// SHA-256 of the file.
    pub sha256: String,
}

/// One evidence file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileHash {
    /// Path relative to the run directory.
    pub path: String,

    /// SHA-256 of the file.
    pub sha256: String,
}

/// How the evidence was captured.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capture {
    /// Capture tool name.
    pub tool: String,

    /// Capture tool version.
    pub version: String,

    /// Capture mode, such as `clean` or `instrumented`.
    pub mode: String,
}

/// Run manifest for one side of one scenario.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    /// Schema identifier.
    pub schema: String,

    /// Scenario identifier.
    pub scenario: String,

    /// SHA-256 of the scenario input.
    pub scenario_hash: String,

    /// Oracle or candidate side.
    pub side: Side,

    /// Oracle class used for the comparison.
    pub oracle_class: OracleClass,

    /// Build identity.
    pub build: BuildInfo,

    /// Plugins loaded for the run.
    pub plugins: Vec<PluginHash>,

    /// Hash of the resolved settings.
    pub settings_hash: String,

    /// Environment description.
    pub environment: BTreeMap<String, String>,

    /// Capture description.
    pub capture: Capture,

    /// Hash of the scenario inputs.
    pub inputs_hash: String,

    /// Start timestamp in UTC.
    pub started_utc: String,

    /// Finish timestamp in UTC.
    pub finished_utc: String,

    /// Run outcome.
    pub result: Outcome,

    /// Numeric metrics.
    pub metrics: BTreeMap<String, f64>,

    /// Evidence files.
    pub files: Vec<FileHash>,
}

impl Manifest {
    /// Validates the schema, hashes and relative evidence paths.
    pub fn validate(&self) -> Result<(), SchemaError> {
        if self.schema != MANIFEST_SCHEMA {
            return Err(SchemaError::Schema {
                expected: MANIFEST_SCHEMA,
                actual: self.schema.clone(),
            });
        }
        require_nonempty("scenario", &self.scenario)?;
        require_sha256("scenario_hash", &self.scenario_hash)?;
        require_sha256("settings_hash", &self.settings_hash)?;
        require_sha256("inputs_hash", &self.inputs_hash)?;
        require_nonempty("build.name", &self.build.name)?;
        require_nonempty("build.version", &self.build.version)?;
        require_sha256("build.sha256", &self.build.sha256)?;
        require_nonempty("capture.tool", &self.capture.tool)?;
        require_nonempty("capture.version", &self.capture.version)?;
        require_nonempty("capture.mode", &self.capture.mode)?;
        if self.plugins.is_empty() {
            return Err(SchemaError::Empty { field: "plugins" });
        }
        for plugin in &self.plugins {
            require_nonempty("plugins.name", &plugin.name)?;
            require_sha256("plugins.sha256", &plugin.sha256)?;
        }
        for file in &self.files {
            require_relative_path("files.path", &file.path)?;
            require_sha256("files.sha256", &file.sha256)?;
        }

        Ok(())
    }
}

/// One observation step in a scenario.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScenarioStep {
    /// Step identifier.
    pub id: String,

    /// Semantic action, if any.
    pub action: Option<Value>,

    /// Predicate that ends the step, if any.
    pub until: Option<Value>,

    /// Observables captured at the boundary.
    #[serde(default)]
    pub observe: Vec<String>,
}

/// Versioned acceptance scenario.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    /// Schema identifier.
    pub schema: String,

    /// Stable scenario identifier.
    pub id: String,

    /// Acceptance layer.
    pub layer: Layer,

    /// Oracle class.
    pub oracle: OracleClass,

    /// Determinism lane.
    pub determinism: DeterminismLane,

    /// Scenario owner.
    pub owner: String,

    /// Tracking issue.
    pub issue: u64,

    /// Engine-neutral start state.
    pub start: Value,

    /// Ordered steps.
    pub steps: Vec<ScenarioStep>,

    /// Known-difference identifiers allowed for this scenario.
    #[serde(default)]
    pub known_differences: Vec<String>,

    /// Negative control that must fail.
    pub negative_control: Value,
}

impl Scenario {
    /// Validates the schema, required identity and the negative control.
    pub fn validate(&self) -> Result<(), SchemaError> {
        if self.schema != SCENARIO_SCHEMA {
            return Err(SchemaError::Schema {
                expected: SCENARIO_SCHEMA,
                actual: self.schema.clone(),
            });
        }
        require_nonempty("id", &self.id)?;
        require_nonempty("owner", &self.owner)?;
        if self.issue == 0 {
            return Err(SchemaError::Empty { field: "issue" });
        }
        if self.start.is_null() {
            return Err(SchemaError::Empty { field: "start" });
        }
        if self.steps.is_empty() {
            return Err(SchemaError::Empty { field: "steps" });
        }
        for step in &self.steps {
            require_nonempty("steps.id", &step.id)?;
            if step.action.is_none() && step.until.is_none() && step.observe.is_empty() {
                return Err(SchemaError::Empty {
                    field: "steps.action/until/observe",
                });
            }
        }
        if self.negative_control.is_null() {
            return Err(SchemaError::Empty {
                field: "negative_control",
            });
        }

        Ok(())
    }
}

/// A comparison tolerance for one channel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tolerance {
    /// Schema identifier.
    pub schema: String,

    /// Channel name.
    pub channel: String,

    /// Lane the tolerance belongs to.
    pub lane: DeterminismLane,

    /// Allowed bound.
    pub bound: f64,

    /// Unit of the bound.
    pub unit: String,
}

impl Tolerance {
    /// Validates the schema and required fields.
    pub fn validate(&self) -> Result<(), SchemaError> {
        if self.schema != TOLERANCE_SCHEMA {
            return Err(SchemaError::Schema {
                expected: TOLERANCE_SCHEMA,
                actual: self.schema.clone(),
            });
        }
        require_nonempty("channel", &self.channel)?;
        require_nonempty("unit", &self.unit)?;
        if !self.bound.is_finite() || self.bound < 0.0 {
            return Err(SchemaError::Range { field: "bound" });
        }

        Ok(())
    }
}

/// A recorded, owned and expiring parity difference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KnownDifference {
    /// Schema identifier.
    pub schema: String,

    /// Stable difference identifier.
    pub id: String,

    /// Owner responsible for closing it.
    pub owner: String,

    /// Tracking issue.
    pub issue: u64,

    /// Expiry date.
    pub expires: String,

    /// Why the difference exists.
    pub reason: String,
}

impl KnownDifference {
    /// Validates the schema and required fields.
    pub fn validate(&self) -> Result<(), SchemaError> {
        if self.schema != KNOWN_DIFFERENCE_SCHEMA {
            return Err(SchemaError::Schema {
                expected: KNOWN_DIFFERENCE_SCHEMA,
                actual: self.schema.clone(),
            });
        }
        require_nonempty("id", &self.id)?;
        require_nonempty("owner", &self.owner)?;
        require_nonempty("expires", &self.expires)?;
        require_nonempty("reason", &self.reason)?;
        if self.issue == 0 {
            return Err(SchemaError::Empty { field: "issue" });
        }

        Ok(())
    }
}

/// A schema or evidence validation failure.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SchemaError {
    /// The schema identifier does not match this reader.
    #[error("schema {actual}, expected {expected}")]
    Schema {
        /// Expected identifier.
        expected: &'static str,

        /// Actual identifier.
        actual: String,
    },

    /// A required value is empty.
    #[error("empty {field}")]
    Empty {
        /// Field name.
        field: &'static str,
    },

    /// A hash is not `sha256:` plus 64 hex digits.
    #[error("invalid SHA-256 in {field}")]
    Hash {
        /// Field name.
        field: &'static str,
    },

    /// A path is not relative and safe.
    #[error("invalid relative path in {field}")]
    Path {
        /// Field name.
        field: &'static str,
    },

    /// A numeric value is outside its allowed range.
    #[error("value out of range in {field}")]
    Range {
        /// Field name.
        field: &'static str,
    },
}

fn require_nonempty(field: &'static str, value: &str) -> Result<(), SchemaError> {
    if value.trim().is_empty() {
        return Err(SchemaError::Empty { field });
    }

    Ok(())
}

fn require_sha256(field: &'static str, value: &str) -> Result<(), SchemaError> {
    let Some(hex) = value.strip_prefix("sha256:") else {
        return Err(SchemaError::Hash { field });
    };
    if hex.len() != 64 || !hex.chars().all(|character| character.is_ascii_hexdigit()) {
        return Err(SchemaError::Hash { field });
    }

    Ok(())
}

fn require_relative_path(field: &'static str, path: &str) -> Result<(), SchemaError> {
    if !is_relative_path(path) {
        return Err(SchemaError::Path { field });
    }

    Ok(())
}

pub(crate) fn is_relative_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.starts_with('\\')
        && !path.contains(':')
        && !path.split(['/', '\\']).any(|part| part == "..")
}

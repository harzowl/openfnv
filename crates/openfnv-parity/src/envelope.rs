//! State and event envelopes.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{EVENT_SCHEMA, STATE_SCHEMA};

use crate::model::SchemaError;

/// One state snapshot.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateEnvelope {
    /// Schema identifier.
    pub schema: String,

    /// Monotonic tick or boundary number.
    pub tick: u64,

    /// Captured state.
    pub state: Value,
}

impl StateEnvelope {
    /// Validates the schema.
    pub fn validate(&self) -> Result<(), SchemaError> {
        if self.schema != STATE_SCHEMA {
            return Err(SchemaError::Schema {
                expected: STATE_SCHEMA,
                actual: self.schema.clone(),
            });
        }
        if self.state.is_null() {
            return Err(SchemaError::Empty { field: "state" });
        }

        Ok(())
    }
}

/// One event in an ordered stream.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventEnvelope {
    /// Schema identifier.
    pub schema: String,

    /// Monotonic sequence number.
    pub sequence: u64,

    /// Event payload.
    pub event: Value,
}

impl EventEnvelope {
    /// Validates the schema.
    pub fn validate(&self) -> Result<(), SchemaError> {
        if self.schema != EVENT_SCHEMA {
            return Err(SchemaError::Schema {
                expected: EVENT_SCHEMA,
                actual: self.schema.clone(),
            });
        }
        if self.event.is_null() {
            return Err(SchemaError::Empty { field: "event" });
        }

        Ok(())
    }
}

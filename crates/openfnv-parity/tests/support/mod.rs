//! Shared test fixtures.

use std::collections::BTreeMap;

use openfnv_parity::{
    BuildInfo, Capture, MANIFEST_SCHEMA, Manifest, OracleClass, Outcome, PluginHash, Side,
};

pub fn manifest() -> Manifest {
    Manifest {
        schema: MANIFEST_SCHEMA.to_string(),
        scenario: "fnv/base/l0".to_string(),
        scenario_hash: format!("sha256:{}", "a".repeat(64)),
        side: Side::Candidate,
        oracle_class: OracleClass::Runtime,
        build: BuildInfo {
            name: "OpenFNV".to_string(),
            version: "0.1.0".to_string(),
            sha256: format!("sha256:{}", "b".repeat(64)),
        },
        plugins: vec![PluginHash {
            name: "FalloutNV.esm".to_string(),
            sha256: format!("sha256:{}", "c".repeat(64)),
        }],
        settings_hash: format!("sha256:{}", "d".repeat(64)),
        environment: BTreeMap::new(),
        capture: Capture {
            tool: "test".to_string(),
            version: "1".to_string(),
            mode: "clean".to_string(),
        },
        inputs_hash: format!("sha256:{}", "e".repeat(64)),
        started_utc: "2026-12-10T00:00:00Z".to_string(),
        finished_utc: "2026-12-10T00:00:01Z".to_string(),
        result: Outcome::Pass,
        metrics: BTreeMap::new(),
        files: Vec::new(),
    }
}

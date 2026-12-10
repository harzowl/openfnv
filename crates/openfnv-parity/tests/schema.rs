//! Schema validation and exact comparison tests.

use std::collections::BTreeMap;

use openfnv_parity::{
    BuildInfo, Capture, EventEnvelope, FileHash, KnownDifference, MANIFEST_SCHEMA, Manifest,
    Outcome, PluginHash, SCENARIO_SCHEMA, Scenario, SchemaError, Side, StateEnvelope, Tolerance,
    compare_exact,
};
use serde_json::json;

fn manifest() -> Manifest {
    Manifest {
        schema: MANIFEST_SCHEMA.to_string(),
        scenario: "fnv/base/l0".to_string(),
        scenario_hash: format!("sha256:{}", "a".repeat(64)),
        side: Side::Oracle,
        oracle_class: openfnv_parity::OracleClass::Runtime,
        build: BuildInfo {
            name: "FalloutNV".to_string(),
            version: "1.4.0.525".to_string(),
            sha256: format!("sha256:{}", "b".repeat(64)),
        },
        plugins: vec![PluginHash {
            name: "FalloutNV.esm".to_string(),
            sha256: format!("sha256:{}", "c".repeat(64)),
        }],
        settings_hash: format!("sha256:{}", "d".repeat(64)),
        environment: BTreeMap::new(),
        capture: Capture {
            tool: "probe".to_string(),
            version: "1".to_string(),
            mode: "clean".to_string(),
        },
        inputs_hash: format!("sha256:{}", "e".repeat(64)),
        started_utc: "2026-12-10T00:00:00Z".to_string(),
        finished_utc: "2026-12-10T00:00:01Z".to_string(),
        result: Outcome::Pass,
        metrics: BTreeMap::new(),
        files: vec![FileHash {
            path: "state/0001.json".to_string(),
            sha256: format!("sha256:{}", "f".repeat(64)),
        }],
    }
}

fn scenario_json() -> serde_json::Value {
    json!({
        "schema": SCENARIO_SCHEMA,
        "id": "fnv/base/l0",
        "layer": "L0",
        "oracle": "runtime",
        "determinism": "exact",
        "owner": "harzo",
        "issue": 188,
        "start": {"new_game": true},
        "steps": [{"id": "load", "observe": ["forms"]}],
        "negative_control": {"mutate": "one byte"}
    })
}

#[test]
fn manifest_round_trips_and_validates() {
    let encoded = serde_json::to_string(&manifest()).expect("serialise");
    let decoded: Manifest = serde_json::from_str(&encoded).expect("deserialise");

    assert_eq!(decoded, manifest());
    decoded.validate().expect("valid manifest");
}

#[test]
fn manifest_rejects_an_absolute_path() {
    let mut value = manifest();
    value.files[0].path = "/home/user/save.json".to_string();

    assert_eq!(
        value.validate(),
        Err(SchemaError::Path {
            field: "files.path"
        })
    );
}

#[test]
fn manifest_rejects_a_bad_hash() {
    let mut value = manifest();
    value.inputs_hash = "sha256:1234".to_string();

    assert_eq!(
        value.validate(),
        Err(SchemaError::Hash {
            field: "inputs_hash"
        })
    );
}

#[test]
fn scenario_requires_the_determinism_lane() {
    let mut value = scenario_json();
    value.as_object_mut().expect("object").remove("determinism");

    assert!(serde_json::from_value::<Scenario>(value).is_err());
}

#[test]
fn scenario_requires_an_oracle() {
    let mut value = scenario_json();
    value.as_object_mut().expect("object").remove("oracle");

    assert!(serde_json::from_value::<Scenario>(value).is_err());
}

#[test]
fn scenario_rejects_empty_steps() {
    let mut value: Scenario = serde_json::from_value(scenario_json()).expect("scenario");
    value.steps.clear();

    assert_eq!(value.validate(), Err(SchemaError::Empty { field: "steps" }));
}

#[test]
fn changed_field_is_the_first_difference() {
    let expected = json!({"a": 1, "b": 2});
    let actual = json!({"a": 1, "b": 3});

    let difference = compare_exact(&expected, &actual).expect_err("difference");

    assert_eq!(difference.path, "$.b");
}

#[test]
fn extra_event_is_a_difference() {
    let expected = json!([{"id": 1}]);
    let actual = json!([{"id": 1}, {"id": 2}]);

    let difference = compare_exact(&expected, &actual).expect_err("difference");

    assert_eq!(difference.path, "$.length");
}

#[test]
fn state_and_event_envelopes_validate() {
    let state = StateEnvelope {
        schema: openfnv_parity::STATE_SCHEMA.to_string(),
        tick: 1,
        state: json!({"cell": "Goodsprings"}),
    };
    state.validate().expect("state");

    let event = EventEnvelope {
        schema: openfnv_parity::EVENT_SCHEMA.to_string(),
        sequence: 1,
        event: json!({"kind": "pickup"}),
    };
    event.validate().expect("event");
}

#[test]
fn tolerance_and_known_difference_validate() {
    let tolerance = Tolerance {
        schema: openfnv_parity::TOLERANCE_SCHEMA.to_string(),
        channel: "image".to_string(),
        lane: openfnv_parity::DeterminismLane::Bounded,
        bound: 4.0,
        unit: "mae".to_string(),
    };
    tolerance.validate().expect("tolerance");

    let difference = KnownDifference {
        schema: openfnv_parity::KNOWN_DIFFERENCE_SCHEMA.to_string(),
        id: "KD-001".to_string(),
        owner: "harzo".to_string(),
        issue: 188,
        expires: "2027-01-01".to_string(),
        reason: "temporary".to_string(),
    };
    difference.validate().expect("known difference");
}

use super::*;

#[test]
fn command_hints_describe_every_candidate() {
    let get = CompletionHint::builder()
        .input("get")
        .cursor(3)
        .build()
        .expect("get hint");

    assert!(
        get.descriptions
            .iter()
            .all(|description| !description.is_empty())
    );

    let tc = CompletionHint::builder()
        .input("tc")
        .cursor(2)
        .build()
        .expect("tc hint");

    assert!(
        tc.candidates
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case("tcs"))
    );

    for (candidate, description) in tc.candidates.iter().zip(&tc.descriptions) {
        assert!(!description.is_empty(), "{candidate}");

        if candidate.eq_ignore_ascii_case("tcl") {
            assert_eq!(description, "Toggle collision (no clipping).");
        }
    }
}

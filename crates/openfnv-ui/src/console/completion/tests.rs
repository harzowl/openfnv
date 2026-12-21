use super::*;

#[test]
fn command_hints_describe_every_candidate() {
    let get = CompletionHint::for_input("get", 3).expect("get hint");

    assert!(
        get.descriptions
            .iter()
            .all(|description| !description.is_empty())
    );

    let tc = CompletionHint::for_input("tc", 2).expect("tc hint");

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

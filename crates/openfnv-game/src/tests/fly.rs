//! Temporary fly-mode test.

use crate::Input;

use super::settled_session;

#[test]
fn flies_without_gravity() {
    let mut session = settled_session();
    let start = session.pose().expect("pose");

    session.step(
        Input {
            toggle_fly: true,
            vertical: 1.0,
            ..Input::default()
        },
        1.0,
    );

    assert!(session.is_flying());

    let end = session.pose().expect("pose");

    assert!(end.transform.position.z > start.transform.position.z + 500.0);

    session.step(
        Input {
            toggle_fly: true,
            ..Input::default()
        },
        0.0,
    );

    assert!(!session.is_flying());
}

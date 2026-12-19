//! Temporary fly-mode test.

use openfnv_core::Seconds;

use crate::Input;

use super::super::settled_session;

#[test]
fn flies_without_gravity() {
    let mut session = settled_session();
    let start = session.pose().expect("pose");

    session.set_flying(true);
    session.step(
        Input {
            vertical: 1.0,
            ..Input::default()
        },
        Seconds::new(1.0),
    );

    assert!(session.is_flying());

    let end = session.pose().expect("pose");

    assert!(end.transform.position.z > start.transform.position.z + 500.0);

    session.set_flying(false);

    assert!(!session.is_flying());
}

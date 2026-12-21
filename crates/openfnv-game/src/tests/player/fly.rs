//! Temporary fly-mode test.

use super::super::{settled_session, step_flying};

#[test]
fn flies_without_gravity() {
    let mut session = settled_session();
    let start = session.pose().expect("pose");

    session.set_flying(true);
    step_flying(&mut session);

    assert!(session.is_flying());

    let end = session.pose().expect("pose");

    assert!(end.transform.position.z > start.transform.position.z + 500.0);

    session.set_flying(false);

    assert!(!session.is_flying());
}

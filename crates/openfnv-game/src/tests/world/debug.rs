//! Temporary debug control tests.

use openfnv_core::{GameUnitsPerSecond, Seconds};

use crate::Input;

use super::super::{settled_session, walk};

#[test]
fn debug_speed_changes_movement_distance() {
    let mut fast = settled_session();
    fast.set_move_speed(GameUnitsPerSecond::new(616.0));
    assert_eq!(fast.move_speed(), 616.0);

    let start = fast.pose().expect("pose").transform.position;

    walk(&mut fast, 30);

    let end = fast.pose().expect("pose").transform.position;
    let distance = end.y - start.y;

    assert!(distance > 250.0, "{distance}");
}

#[test]
fn debug_flying_can_be_set_directly() {
    let mut session = settled_session();

    session.set_flying(true);
    assert!(session.is_flying());

    let start = session.pose().expect("pose").transform.position.z;

    session.step(
        Input {
            vertical: 1.0,
            ..Input::default()
        },
        Seconds::new(1.0),
    );

    assert!(session.pose().expect("pose").transform.position.z > start + 500.0);

    session.set_flying(false);
    assert!(!session.is_flying());
}

//! Temporary sprint test.

use openfnv_core::Seconds;

use crate::Input;

use super::super::{settled_session, walk};

#[test]
fn sprint_moves_faster() {
    let mut normal = settled_session();
    let normal_start = normal.pose().expect("pose").transform.position;

    walk(&mut normal, 30);

    let normal_end = normal.pose().expect("pose").transform.position;
    let normal_distance = normal_end.y - normal_start.y;

    let mut sprint = settled_session();
    let sprint_start = sprint.pose().expect("pose").transform.position;

    for _ in 0..30 {
        sprint.step(
            Input {
                controls: crate::InputControls {
                    forward: 1.0,
                    sprint: true,
                    ..crate::InputControls::default()
                },
                ..Input::default()
            },
            Seconds::new(1.0 / 60.0),
        );
    }

    let sprint_end = sprint.pose().expect("pose").transform.position;
    let sprint_distance = sprint_end.y - sprint_start.y;

    assert!(
        sprint_distance > normal_distance * 1.8,
        "{sprint_distance} vs {normal_distance}"
    );
}

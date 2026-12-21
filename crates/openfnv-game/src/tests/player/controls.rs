//! Player control gating tests.

use openfnv_obscript::DisabledControls;

use crate::{Input, session::gate_input};

#[test]
fn movement_disables_activation_but_fighting_does_not() {
    let input = Input {
        controls: crate::InputControls {
            forward: 1.0,
            right: 1.0,
            jump: true,
            activate: true,
            vertical: 1.0,
            sprint: true,
        },
        ..Input::default()
    };
    let fighting = gate_input(
        input,
        DisabledControls {
            fighting: true,
            ..DisabledControls::default()
        },
    );

    assert!(fighting.activate);
    assert_eq!(fighting.forward, 1.0);
    assert!(fighting.jump);

    let movement = gate_input(
        input,
        DisabledControls {
            movement: true,
            ..DisabledControls::default()
        },
    );

    assert!(!movement.activate);
    assert_eq!(movement.forward, 0.0);
    assert_eq!(movement.right, 0.0);
    assert!(!movement.jump);
    assert_eq!(movement.vertical, 0.0);
    assert!(movement.sprint);
}

//! Physics replacement tests.

use crate::Input;

use super::settled_session;

#[test]
fn keeps_a_jump_rising_across_a_physics_replacement() {
    let mut session = settled_session();

    session.step(
        Input {
            jump: true,
            ..Input::default()
        },
        1.0 / 60.0,
    );

    let before = session.pose().expect("pose").transform.position.z;
    let mut physics = openfnv_physics::PhysicsWorld::new([0.0, 0.0, -800.0]);
    crate::add_window_terrain(&mut physics, session.world(), session.cell());

    let cell = session.pose().expect("pose").cell;

    assert!(session.replace_physics(physics, cell));

    let mut peak = before;

    for _ in 0..8 {
        session.step(Input::default(), 1.0 / 60.0);

        let height = session.pose().expect("pose").transform.position.z;
        peak = peak.max(height);
    }

    assert!(peak > before + 20.0, "{peak} from {before}");
}

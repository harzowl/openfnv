//! Image-space eye adaptation persistence tests.

use crate::image_space::bloom::{AdaptationState, adaptation_time};

#[test]
fn eye_adaptation_persists_until_the_session_ends() {
    let mut state = AdaptationState::default();

    assert_eq!(state.frame_seconds(false, 1.0 / 60.0), -1.0);
    assert_eq!(state.frame_seconds(true, 1.0 / 60.0), -1.0);

    let eased = adaptation_time(1.0 / 60.0);

    assert!(eased > 0.0);
    assert_eq!(state.frame_seconds(true, 1.0 / 60.0), eased);
    assert_eq!(state.frame_seconds(true, 1.0 / 60.0), eased);

    assert_eq!(state.frame_seconds(false, 1.0 / 60.0), -1.0);
    assert_eq!(state.frame_seconds(true, 1.0 / 60.0), -1.0);
}

use super::*;

#[test]
fn switch_moves_left_when_off_and_right_when_on() {
    let mut track = switch_track_node();

    set_track(&mut track, false);
    assert_eq!(track.justify_content, JustifyContent::FlexStart);

    set_track(&mut track, true);
    assert_eq!(track.justify_content, JustifyContent::FlexEnd);
}

#[test]
fn switch_knob_accents_only_when_on() {
    let mut knob = BackgroundColor(KNOB_OFF);

    set_knob(&mut knob, true, false);
    assert_eq!(knob.0, ACTIVE_BACKGROUND);

    set_knob(&mut knob, false, false);
    assert_eq!(knob.0, KNOB_OFF);
}

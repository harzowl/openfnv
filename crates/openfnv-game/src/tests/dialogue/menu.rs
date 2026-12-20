//! Dialogue menu opening and closing path tests.

use openfnv_obscript::ScriptAction;

use super::super::walk;
use super::{PLAYER, fixture_session};

#[test]
fn say_to_speech_never_opens_the_dialogue_menu() {
    let (mut session, ids) = fixture_session(0, true);

    session.handle_dialogue_action(&ScriptAction::SayTo {
        speaker: ids.speaker,
        target: PLAYER,
        topic: ids.greeting,
    });
    assert!(session.active_dialogue_line().is_some());
    assert!(session.advance_dialogue());
    assert!(session.dialogue_topics().is_empty());
    assert!(!session.dialogue_menu_open());
}

#[test]
fn conversation_opens_the_menu_for_linked_topics() {
    let (mut session, ids) = fixture_session(0, true);

    session.start_conversation_with(ids.speaker, PLAYER, Some(ids.greeting));
    assert!(session.active_dialogue_line().is_some());
    assert!(!session.crosshair_visible());
    session.advance_dialogue();
    assert!(session.dialogue_menu_open());
    assert_eq!(session.dialogue_topics().len(), 1);
    assert_eq!(session.dialogue_topics()[0].topic, ids.follow);
}

#[test]
fn goodbye_lines_close_without_a_menu_for_talk_and_force_greet() {
    for talk in [false, true] {
        let (mut session, ids) = fixture_session(0x0001, true);

        if talk {
            session.talk_to(ids.speaker);
        } else {
            session.start_conversation_with(ids.speaker, PLAYER, Some(ids.greeting));
        }

        assert!(session.active_dialogue_line().is_some());
        assert!(!session.crosshair_visible());
        session.advance_dialogue();
        assert!(session.dialogue_topics().is_empty());
        assert!(!session.dialogue_menu_open());
        assert!(session.crosshair_visible());
    }
}

#[test]
fn player_talk_opens_the_menu_for_a_linked_greeting() {
    let (mut session, ids) = fixture_session(0, true);

    session.talk_to(ids.speaker);
    assert_eq!(
        session.active_dialogue_line().map(|line| line.topic),
        Some(ids.greeting)
    );
    assert!(!session.crosshair_visible());
    session.advance_dialogue();
    assert!(session.dialogue_menu_open());
    assert!(!session.crosshair_visible());
    assert_eq!(session.dialogue_topics()[0].topic, ids.follow);
    session.choose_dialogue_topic(0);
    assert!(session.active_dialogue_line().is_some());
    session.advance_dialogue();
    assert!(!session.dialogue_menu_open());
    assert!(session.crosshair_visible());
}

#[test]
fn dialogue_suppresses_player_movement_until_it_closes() {
    let (mut session, ids) = fixture_session(0, false);
    let start = session.pose().expect("pose").transform.position;

    session.start_conversation_with(ids.speaker, PLAYER, Some(ids.greeting));
    assert!(session.active_dialogue_line().is_some());
    walk(&mut session, 30);

    let during = session.pose().expect("pose").transform.position;

    assert!(
        (during.x - start.x).hypot(during.y - start.y) < 1.0,
        "moved during dialogue: {start:?} -> {during:?}"
    );

    session.advance_dialogue();
    walk(&mut session, 30);

    let after = session.pose().expect("pose").transform.position;

    assert!(
        (after.x - during.x).hypot(after.y - during.y) > 10.0,
        "movement did not resume after dialogue: {during:?} -> {after:?}"
    );
}

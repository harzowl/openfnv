//! Retail opening dialogue sequencing and tutorial-flag presentation tests.

use openfnv_core::Seconds;

use crate::{Input, Session};

use super::{
    Checkpoints, doc_session, drive_dialogue, drive_modal, drive_walking_checkpoints, idle_ui,
};

/// Captures the active multi-response line and advances to its next response.
fn assert_response_sequence(session: &mut Session) -> bool {
    let Some(line) = session.active_dialogue_line() else {
        return false;
    };

    if line.lines.len() < 2 {
        return false;
    }

    let first_text = line.text.clone();
    let first_voice = session
        .active_dialogue_voice_asset()
        .map(|asset| asset.voice_path);

    assert_eq!(line.response_index, 0);
    assert_eq!(first_text, line.lines[0].text.trim());
    assert!(session.advance_dialogue_response());

    let line = session
        .active_dialogue_line()
        .expect("advanced response line");
    let second_voice = session
        .active_dialogue_voice_asset()
        .map(|asset| asset.voice_path);

    assert_eq!(line.response_index, 1);
    assert_eq!(line.text, line.lines[1].text.trim());
    assert_eq!(line.sound, line.lines[1].sound);

    if line.lines[0].response_number != line.lines[1].response_number {
        assert_ne!(
            first_voice, second_voice,
            "voice clip must change per response"
        );
    }

    true
}

/// Drives the retail opening until a multi-response dialogue line is reached.
fn find_multi_response_line(session: &mut Session, checkpoints: &mut Checkpoints) -> bool {
    for _ in 0..5000 {
        let stage = session.opening_quest_stage("VCG01");
        let idle = idle_ui(session);

        drive_walking_checkpoints(session, stage, idle);
        session.step(Input::default(), Seconds::new(1.0 / 60.0));

        if assert_response_sequence(session) {
            return true;
        }

        if drive_dialogue(session, checkpoints) {
            continue;
        }

        if let Some(modal) = session.opening_modal().cloned() {
            drive_modal(session, modal, checkpoints);
            continue;
        }

        if stage == Some(200) {
            break;
        }
    }

    false
}

#[test]
fn retail_opening_sequences_multi_response_dialogue_lines() {
    let Some((mut session, _cell)) = doc_session() else {
        return;
    };

    assert!(session.start_opening());

    let temp = tempfile::tempdir().expect("temp dir");
    let mut checkpoints = Checkpoints::new(temp.path(), 1);

    assert!(
        find_multi_response_line(&mut session, &mut checkpoints),
        "retail opening did not reach a multi-response dialogue line"
    );
}

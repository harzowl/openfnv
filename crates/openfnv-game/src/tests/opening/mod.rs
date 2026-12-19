//! Opening checkpoint state and script-flow tests.

mod checks;
mod text;

use std::path::Path;

use openfnv_core::{FormId, Position, Seconds};
use openfnv_obscript::ScriptAction;

use crate::{Input, OpeningModal, Session, Sex};

use super::retail_world;
use checks::{assert_modal_sequence, assert_starting_inventory};

fn teleport_to_reference(session: &mut Session, editor_id: &str) {
    let pos = session
        .opening_reference_position(editor_id)
        .expect(editor_id);
    session.teleport_player_to(Position::new(pos.x, pos.y, pos.z - 20.0));
}

fn doc_session() -> Option<(Session, FormId)> {
    let world = retail_world()?;
    let cell = FormId::from_raw(0x0010_3df9);
    let session = Session::new(world, cell, 2).expect("Doc Mitchell house session");

    Some((session, cell))
}

/// Saved checkpoint paths and one-shot flags for the opening run.
struct Checkpoints {
    autosave: std::path::PathBuf,
    creation: std::path::PathBuf,
    exit: std::path::PathBuf,
    saved_autosave: bool,
    saved_creation: bool,
    saved_exit: bool,
    actions: Vec<ScriptAction>,
    dialogue_text: Vec<String>,
    objective_trace: Vec<(i32, Vec<String>, bool)>,
    topic_menus: usize,
    hardcore_choice: usize,
}

impl Checkpoints {
    fn new(directory: &Path, hardcore_choice: usize) -> Self {
        Self {
            autosave: directory.join("stage55.ofsave"),
            creation: directory.join("creation.ofsave"),
            exit: directory.join("exit.ofsave"),
            saved_autosave: false,
            saved_creation: false,
            saved_exit: false,
            actions: Vec::new(),
            dialogue_text: Vec::new(),
            objective_trace: Vec::new(),
            topic_menus: 0,
            hardcore_choice,
        }
    }
}

/// Returns whether no dialogue, topic menu or modal is currently blocking the scene.
fn idle_ui(session: &Session) -> bool {
    session.active_dialogue_line().is_none()
        && !session.dialogue_menu_open()
        && session.opening_modal().is_none()
}

/// Walks or activates trigger checkpoints when the scene UI is idle.
fn drive_walking_checkpoints(session: &mut Session, stage: Option<i32>, idle: bool) {
    if !idle {
        return;
    }

    match stage {
        Some(55) => teleport_to_reference(session, "VCG01VigorTesterREF"),
        Some(60) => {
            teleport_to_reference(session, "VCG01VigorTesterREF");
            session.activate();
        }
        Some(80) => teleport_to_reference(session, "DocMitchellCouchREF"),
        Some(110) => teleport_to_reference(session, "VCG01DocMitchellExitMarkerREF"),
        _ => {}
    }
}

/// Advances dialogue or opens a topic menu when one is active.
fn drive_dialogue(session: &mut Session, checkpoints: &mut Checkpoints) -> bool {
    if let Some(line) = session.active_dialogue_line() {
        let text = line.text.clone();

        if checkpoints.dialogue_text.last() != Some(&text) {
            checkpoints.dialogue_text.push(text);
        }

        session.advance_dialogue();

        return true;
    }

    if !session.dialogue_topics().is_empty() {
        checkpoints.topic_menus += 1;
        session.choose_dialogue_topic(0);

        return true;
    }

    false
}

/// Applies the next input for the active modal, if any.
fn drive_modal(session: &mut Session, modal: OpeningModal, checkpoints: &mut Checkpoints) {
    match modal {
        OpeningModal::Message { modal } => {
            assert!(!modal.title.contains('&'));
            assert!(!modal.body.contains('&'));
            checkpoints.dialogue_text.push(format!(
                "MESSAGE: {} buttons={:?}",
                modal.title, modal.buttons
            ));

            if modal.title == "Hardcore Mode" {
                assert_eq!(modal.buttons, ["No (Recommended)", "Yes"]);
            }

            let button = modal.waits_for_script.then_some(
                checkpoints
                    .hardcore_choice
                    .min(modal.buttons.len().saturating_sub(1)),
            );
            session.confirm_opening_message(button);
        }
        OpeningModal::Name { .. } => drive_name_modal(session, checkpoints),
        OpeningModal::Appearance { modal } => {
            checkpoints
                .dialogue_text
                .push("APPEARANCE MODAL".to_string());
            assert!(!modal.hair_styles.is_empty() && !modal.eye_colors.is_empty());
            assert!(session.opening_appearance_adjust(1));
            session.opening_appearance_move(3, crate::AppearanceModal::field_count());
            assert!(session.opening_appearance_adjust(1));
            session.opening_appearance_move(4, crate::AppearanceModal::field_count());
            assert!(session.opening_appearance_adjust(1));
            session.opening_appearance_move(1, crate::AppearanceModal::field_count());
            assert!(session.opening_appearance_adjust(1));
            assert!(session.confirm_opening_appearance());
        }
        OpeningModal::Special { .. } => {
            checkpoints.dialogue_text.push("SPECIAL MODAL".to_string());
            assert!(session.opening_special_adjust(0, 5));
            assert!(session.confirm_opening_special());
        }
        OpeningModal::Tags { modal } => drive_tags_modal(session, &modal, checkpoints),
        OpeningModal::Traits { modal } => drive_traits_modal(session, &modal, checkpoints),
    }
}

/// Enters a fresh name and confirms the name modal.
fn drive_name_modal(session: &mut Session, checkpoints: &mut Checkpoints) {
    checkpoints.dialogue_text.push("NAME MODAL".to_string());

    for _ in 0..7 {
        session.opening_name_backspace();
    }

    for ch in "Vault".chars() {
        session.opening_name_push(ch);
    }

    assert!(session.confirm_opening_name());
}

/// Selects three tag skills when needed and confirms the tag modal.
fn drive_tags_modal(
    session: &mut Session,
    modal: &crate::TagsModal,
    checkpoints: &mut Checkpoints,
) {
    checkpoints
        .dialogue_text
        .push(format!("TAGS MODAL {:?}", modal.selected));

    if modal.selected.len() < 3 {
        for skill in crate::Skill::ALL {
            if session.opening_tags_toggle(skill)
                && session.opening_modal().is_some_and(
                    |m| matches!(m, OpeningModal::Tags { modal: t } if t.selected.len() == 3),
                )
            {
                break;
            }
        }
    }

    assert!(session.confirm_opening_tags());
}

/// Selects two traits when needed and confirms the trait modal.
fn drive_traits_modal(
    session: &mut Session,
    modal: &crate::TraitsModal,
    checkpoints: &mut Checkpoints,
) {
    checkpoints
        .dialogue_text
        .push(format!("TRAITS MODAL {}", modal.eligible.len()));

    if modal.selected.len() < 2 && !modal.eligible.is_empty() {
        assert!(session.opening_traits_toggle_row());

        if modal.eligible.len() > 1 {
            session.opening_traits_move(1);
            assert!(session.opening_traits_toggle_row());
        }
    }

    assert_eq!(session.character().traits().len(), 2);
    assert!(session.confirm_opening_traits());
}

/// Saves the stage-55 autosave, post-creation and post-exit checkpoints once.
fn drive_checkpoint_saves(
    session: &mut Session,
    stage: Option<i32>,
    checkpoints: &mut Checkpoints,
) {
    if stage.is_some_and(|stage| stage >= 105) && stage != Some(200) && !checkpoints.saved_creation
    {
        session.save(&checkpoints.creation).expect("creation save");
        checkpoints.saved_creation = true;
    }

    if stage == Some(55) && session.take_autosave_request() {
        checkpoints
            .dialogue_text
            .push("AUTOSAVE REQUESTED".to_string());

        if !checkpoints.saved_autosave {
            session.save(&checkpoints.autosave).expect("autosave save");
            checkpoints.saved_autosave = true;
        }
    }
}

/// Runs frames until the player leaves Doc Mitchell's house.
fn play_opening(
    session: &mut Session,
    cell: FormId,
    directory: &Path,
    hardcore_choice: usize,
) -> Checkpoints {
    let mut checkpoints = Checkpoints::new(directory, hardcore_choice);

    for _frame in 0..5000 {
        let stage = session.opening_quest_stage("VCG01");
        let idle = idle_ui(session);

        if checkpoints.objective_trace.last().map(|row| row.0) != stage
            && let Some(stage) = stage
        {
            checkpoints.objective_trace.push((
                stage,
                session.displayed_objectives(),
                session.auto_display_objectives(),
            ));
        }

        drive_checkpoint_saves(session, stage, &mut checkpoints);
        drive_walking_checkpoints(session, stage, idle);
        session.step(Input::default(), Seconds::new(1.0 / 60.0));
        checkpoints.actions.extend(session.take_script_actions());

        if drive_dialogue(session, &mut checkpoints) {
            continue;
        }

        if let Some(modal) = session.opening_modal().cloned() {
            drive_modal(session, modal, &mut checkpoints);
            continue;
        }

        if exit_reached(session, stage, cell, idle, &mut checkpoints) {
            break;
        }
    }

    checkpoints
}

/// Activates the exit door or records the post-exit save once outside the house.
fn exit_reached(
    session: &mut Session,
    stage: Option<i32>,
    cell: FormId,
    idle: bool,
    checkpoints: &mut Checkpoints,
) -> bool {
    if stage != Some(200) {
        return false;
    }

    if session
        .pose()
        .is_some_and(|pose| pose.cell.raw() != cell.raw())
    {
        if !checkpoints.saved_exit {
            session.save(&checkpoints.exit).expect("exit save");
            checkpoints.saved_exit = true;
        }

        return true;
    }

    if idle {
        teleport_to_reference(session, "GSDocMitchellHouseIntDoorREF");
        session.activate();
    }

    false
}

/// Asserts the final quest, clock and cell state plus saved checkpoints.
fn assert_opening_complete(session: &mut Session) {
    assert_eq!(session.opening_quest_stage("VCG01"), Some(200));
    assert_eq!(session.opening_quest_stage("VMQ01"), Some(10));
    assert!((session.game_hour().hours() - 8.0).abs() < 1e-3);
}

fn assert_final_scene(session: &mut Session) {
    let final_cell = session.pose().map(|pose| pose.cell);
    assert_opening_complete(session);
    assert!(final_cell.is_some_and(|cell| cell != FormId::from_raw(0x0010_3df9)));
}

fn assert_final_state(session: &mut Session, checkpoints: &Checkpoints) {
    assert_final_scene(session);
    assert!(checkpoints.saved_autosave && checkpoints.saved_creation && checkpoints.saved_exit);
}

/// Reloads the three checkpoint saves and checks restored character progress.
fn assert_checkpoint_loads(session: &mut Session, checkpoints: &Checkpoints) {
    session.load(&checkpoints.autosave).expect("load autosave");
    assert_eq!(session.opening_quest_stage("VCG01"), Some(55));
    assert_eq!(
        session.displayed_objectives(),
        ["Walk to the Vit-o-matic Vigor Tester."]
    );
    assert!(session.auto_display_objectives());
    assert_eq!(session.character().name(), "Vault");
    assert_eq!(session.character().special().strength, 5);
    assert!(session.character().tags().is_empty());

    assert_eq!(session.character().sex(), Sex::Female);

    session.load(&checkpoints.creation).expect("load creation");
    assert!(
        session
            .opening_quest_stage("VCG01")
            .is_some_and(|s| s >= 105)
    );
    assert!(session.auto_display_objectives());
    assert_eq!(session.character().name(), "Vault");
    assert_eq!(session.character().tags().len(), 3);
    assert_eq!(session.character().traits().len(), 2);

    session.load(&checkpoints.exit).expect("load exit");
    assert_opening_complete(session);
    assert!(!session.auto_display_objectives());
    assert_eq!(session.character().name(), "Vault");
    assert_eq!(session.character().sex(), Sex::Female);
    assert_eq!(session.character().traits().len(), 2);
    assert!(session.character().hardcore());
    assert!(
        session
            .pose()
            .is_some_and(|pose| pose.cell != FormId::from_raw(0x0010_3df9))
    );
}

/// Asserts each opening stage shows only its active objective while HUD display is on.
fn assert_objective_stages(checkpoints: &Checkpoints) {
    let rows = &checkpoints.objective_trace;
    let find = |stage: i32| rows.iter().find(|row| row.0 == stage);
    let expected = [
        (55, "Walk to the Vit-o-matic Vigor Tester."),
        (60, "Use the Vit-o-matic Vigor Tester."),
        (80, "Sit down on the couch in Doc Mitchell's living room."),
        (110, "Follow Doc Mitchell to the exit."),
    ];

    for (stage, text) in expected {
        let row = find(stage).unwrap_or_else(|| panic!("missing stage {stage}: {rows:?}"));
        assert_eq!(row.1, [text], "stage {stage}");
        assert!(row.2, "stage {stage} HUD display");
    }

    assert_eq!(find(200).map(|row| row.2), Some(false));
}

/// Runs the opening from retail data with the chosen Hardcore button.
fn run_retail_opening(hardcore_choice: usize) -> Option<(Session, tempfile::TempDir, Checkpoints)> {
    let (mut session, cell) = doc_session()?;

    assert!(session.start_opening());

    let temp = tempfile::tempdir().expect("temp dir");
    let checkpoints = play_opening(&mut session, cell, temp.path(), hardcore_choice);

    Some((session, temp, checkpoints))
}

#[test]
fn opening_hardcore_no_path_leaves_hardcore_off() {
    let Some((mut session, _temp, checkpoints)) = run_retail_opening(0) else {
        return;
    };

    assert_final_state(&mut session, &checkpoints);
    assert_modal_sequence(&checkpoints);
    assert!(!session.character().hardcore());
    assert_starting_inventory(&mut session);
}

#[test]
fn opening_runs_the_wakeup_sequence_from_retail_scripts() {
    let Some((mut session, _temp, checkpoints)) = run_retail_opening(1) else {
        return;
    };

    assert_final_state(&mut session, &checkpoints);
    assert_modal_sequence(&checkpoints);
    assert_objective_stages(&checkpoints);
    assert_checkpoint_loads(&mut session, &checkpoints);

    let (mut fresh, _) = doc_session().expect("retail world must be available");
    assert_checkpoint_loads(&mut fresh, &checkpoints);
    assert_starting_inventory(&mut session);
}

#[test]
fn opening_resumes_from_the_stage55_autosave() {
    let Some((mut session, cell)) = doc_session() else {
        return;
    };

    assert!(session.start_opening());

    let first_temp = tempfile::tempdir().expect("temp dir");
    let first = play_opening(&mut session, cell, first_temp.path(), 1);

    assert_final_state(&mut session, &first);

    let Some((mut resumed, _)) = doc_session() else {
        return;
    };

    resumed
        .load(&first.autosave)
        .expect("load autosave into fresh session");
    assert_eq!(resumed.opening_quest_stage("VCG01"), Some(55));

    let resumed_temp = tempfile::tempdir().expect("resumed temp dir");
    let resumed_checkpoints = play_opening(&mut resumed, cell, resumed_temp.path(), 1);

    assert_final_scene(&mut resumed);
    assert!(resumed_checkpoints.saved_creation && resumed_checkpoints.saved_exit);
    assert_starting_inventory(&mut resumed);
}

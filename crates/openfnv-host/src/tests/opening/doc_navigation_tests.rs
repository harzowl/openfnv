//! Real Doc Mitchell house package routes.

use std::collections::BTreeSet;

use openfnv_core::{FormId, Position, Seconds};
use openfnv_game::{Input, OpeningModal, Session};

use super::doc_house_session_with_collision;

/// Progress tracked while driving the opening with real collision.
#[derive(Default)]
struct DriveState {
    /// Previous quest stage for edge-triggered player teleports.
    last_stage: Option<i32>,

    /// Package editor IDs observed on Doc.
    packages: BTreeSet<String>,

    /// Whether Doc reached the exam chair marker and took the chair.
    chair_arrived: bool,

    /// Whether Doc reached the exit marker.
    exit_arrived: bool,

    /// Whether the exit trigger teleport was sent.
    exit_teleported: bool,
}

/// Advances the opening scene until the player leaves the house.
fn drive_opening(session: &mut Session) -> BTreeSet<String> {
    let doc = FormId::from_raw(0x0010_4c0f);
    let chair = session
        .with_world(|world| world.reference_by_editor_id("DocMitchellChairREF"))
        .expect("chair reference");
    let mut state = DriveState::default();

    for _ in 0..5000 {
        if !drive_ui(session) {
            drive_stage_checkpoint(session, &mut state);
        }

        observe_packages(session, doc, chair, &mut state);
        session.step(Input::default(), Seconds::new(1.0 / 30.0));

        if session.opening_quest_stage("VCG01") == Some(200) {
            assert!(
                state.chair_arrived,
                "Doc never reached the exam chair marker"
            );
            assert!(state.exit_arrived, "Doc never reached the exit marker");

            return state.packages;
        }
    }

    panic!("opening did not finish");
}

/// Advances one blocking dialogue or creation modal, if present.
fn drive_ui(session: &mut Session) -> bool {
    if session.active_dialogue_line().is_some() {
        session.advance_dialogue();

        return true;
    }

    if session.dialogue_menu_open() {
        session.choose_dialogue_topic(0);

        return true;
    }

    if let Some(modal) = session.opening_modal().cloned() {
        confirm_modal(session, modal);

        return true;
    }

    false
}

/// Confirms one opening creation modal with valid choices.
fn confirm_modal(session: &mut Session, modal: OpeningModal) {
    match modal {
        OpeningModal::Message { .. } => {
            session.confirm_opening_message(Some(0));
        }
        OpeningModal::Name { .. } => {
            for ch in "Vault".chars() {
                session.opening_name_push(ch);
            }

            session.confirm_opening_name();
        }
        OpeningModal::Appearance { .. } => {
            session.confirm_opening_appearance();
        }
        OpeningModal::Special { .. } => {
            session.opening_special_adjust(0, 5);
            session.confirm_opening_special();
        }
        OpeningModal::Tags { .. } => confirm_tags(session),
        OpeningModal::Traits { modal } => confirm_traits(session, modal),
    }
}

/// Selects three tag skills when needed and confirms the tag modal.
fn confirm_tags(session: &mut Session) {
    if session.opening_modal().is_some_and(
        |modal| matches!(modal, OpeningModal::Tags { modal } if modal.selected.len() == 3),
    ) {
        session.confirm_opening_tags();

        return;
    }

    for skill in openfnv_game::Skill::ALL {
        if session.opening_tags_toggle(skill)
            && session.opening_modal().is_some_and(
                |modal| matches!(modal, OpeningModal::Tags { modal } if modal.selected.len() == 3),
            )
        {
            break;
        }
    }

    session.confirm_opening_tags();
}

/// Selects two traits when needed and confirms the trait modal.
fn confirm_traits(session: &mut Session, modal: openfnv_game::TraitsModal) {
    if modal.selected.len() < 2 && !modal.eligible.is_empty() {
        session.opening_traits_toggle_row();

        if modal.eligible.len() > 1 {
            session.opening_traits_move(1);
            session.opening_traits_toggle_row();
        }
    }

    session.confirm_opening_traits();
}

/// Teleports the player to reference script checkpoints driven by quest stage.
fn drive_stage_checkpoint(session: &mut Session, state: &mut DriveState) {
    let stage = session.opening_quest_stage("VCG01");

    match stage {
        Some(55) if state.last_stage != Some(55) => {
            teleport_to_reference(session, "VCG01VigorTesterREF");
        }
        Some(60) => {
            teleport_to_reference(session, "VCG01VigorTesterREF");
            session.activate();
        }
        Some(80) if state.last_stage != Some(80) => {
            teleport_to_reference(session, "DocMitchellCouchREF");
        }
        _ => {}
    }

    state.last_stage = stage;
}

/// Places the player feet near one scripted reference position.
fn teleport_to_reference(session: &mut Session, editor_id: &str) {
    let position = session
        .opening_reference_position(editor_id)
        .unwrap_or_else(|| panic!("missing reference {editor_id}"));

    session.teleport_player_to(Position::new(position.x, position.y, position.z - 20.0));
}

/// Tracks active packages and Doc's marker arrivals.
fn observe_packages(session: &mut Session, doc: FormId, chair: FormId, state: &mut DriveState) {
    let label = active_package_name(session, doc);

    if let Some(name) = label.as_deref() {
        state.packages.insert(name.to_string());
    }

    if session.actor_is_moving(doc) {
        return;
    }

    match label.as_deref() {
        Some("VCG01DocMitchellTravelToExamSpot") => {
            assert_chair_arrival(session, doc, chair);
            state.chair_arrived = true;
        }
        Some("VCG01DocMitchellTravelToExit") => {
            assert_exit_arrival(session, doc);
            state.exit_arrived = true;
        }
        _ => {}
    }

    if state.exit_arrived
        && !state.exit_teleported
        && session.opening_quest_stage("VCG01") == Some(110)
    {
        teleport_to_reference(session, "VCG01DocMitchellExitMarkerREF");
        state.exit_teleported = true;
    }
}

/// Returns the active package editor ID for an actor.
fn active_package_name(session: &Session, actor: FormId) -> Option<String> {
    let package = session.active_actor_package(actor)?;

    session.with_world(|world| {
        world
            .package_by_form(package)
            .and_then(|package| package.editor_id.clone())
    })
}

/// Asserts Doc stopped inside the chair marker radius and took the chair.
fn assert_chair_arrival(session: &Session, doc: FormId, chair: FormId) {
    let distance = target_distance(session, doc, "chair marker");

    assert!(
        distance <= 10.5,
        "Doc stopped {distance} from the chair marker"
    );
    assert_eq!(session.actor_furniture_ref(doc), Some(chair));
}

/// Asserts Doc stopped inside the exit marker radius.
fn assert_exit_arrival(session: &Session, doc: FormId) {
    let distance = target_distance(session, doc, "exit marker");

    assert!(
        distance <= 20.5,
        "Doc stopped {distance} from the exit marker"
    );
}

/// Returns the planar distance from an actor to its current package target.
fn target_distance(session: &Session, actor: FormId, label: &str) -> f32 {
    let target = session
        .actor_package_target(actor)
        .unwrap_or_else(|| panic!("missing {label} target"));
    let position = session
        .actor_world_transform(actor)
        .expect("Doc transform")
        .position;

    (target.x - position.x).hypot(target.y - position.y)
}

#[test]
fn doc_house_opening_actor_packages_reach_their_targets() {
    let Some((mut session, _cell)) = doc_house_session_with_collision() else {
        return;
    };

    assert!(session.start_opening());

    let packages = drive_opening(&mut session);

    for expected in [
        "VCG01DocMitchellBedsideStandingPackage",
        "VCG01DocMitchellTravelToPlayerAtTester",
        "VCG01DocMitchellTravelToExamSpot",
        "VCG01DocMitchellTravelToExit",
        "VCG01DocMitchellFarewellDialogueStart",
    ] {
        assert!(
            packages.contains(expected),
            "missing package {expected}: {packages:?}"
        );
    }
}

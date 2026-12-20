//! Opening checkpoint assertions for inventory, modals and saved state.

use openfnv_core::FormId;

use crate::{Session, Sex};

use super::Checkpoints;

/// Counts one item form across a reference's inventory stacks.
pub(super) fn item_count(stacks: &[openfnv_obscript::InventoryStack], item: u32) -> i32 {
    stacks
        .iter()
        .filter(|stack| stack.item.raw() == item)
        .map(|stack| stack.count)
        .sum()
}

/// Counts starting items carried by the player after the opening.
pub(super) fn assert_starting_inventory(session: &mut Session) {
    let player = FormId::from_raw(0x0000_0014);
    let stacks = session.inventory(player);
    let count = |item: u32| item_count(&stacks, item);

    assert_eq!(count(0x0001_5038), 1, "Pip-Boy");
    assert_eq!(count(0x0002_5b83), 1, "Pip-Boy glove");
    assert_eq!(count(0x0010_4184), 1, "Vault 21 jumpsuit");
    assert_eq!(count(0x0010_5bcd), 1, "Courier note");
    assert_eq!(count(0x0001_5169), 4, "Stimpaks");
    assert_eq!(count(0x0000_000f), 18, "caps");
    assert_eq!(count(0x0000_000a), 6, "lockpicks");
}

/// Asserts every character-creation screen and the Hardcore prompt appeared.
pub(super) fn assert_modal_sequence(checkpoints: &Checkpoints) {
    for expected in [
        "NAME MODAL",
        "APPEARANCE MODAL",
        "SPECIAL MODAL",
        "TAGS MODAL",
        "TRAITS MODAL",
        "MESSAGE: Hardcore Mode buttons=[\"No (Recommended)\", \"Yes\"]",
    ] {
        assert!(
            checkpoints
                .dialogue_text
                .iter()
                .any(|line| line.starts_with(expected)),
            "missing {expected:?} in {:?}",
            checkpoints.dialogue_text
        );
    }
}

/// Asserts the final quest, clock and cell state plus saved checkpoints.
pub(super) fn assert_opening_complete(session: &mut Session) {
    assert_eq!(session.opening_quest_stage("VCG01"), Some(200));
    assert_eq!(session.opening_quest_stage("VMQ01"), Some(10));
    assert!((session.game_hour().hours() - 8.0).abs() < 1e-3);
}

pub(super) fn assert_final_scene(session: &mut Session) {
    let final_cell = session.pose().map(|pose| pose.cell);
    assert_opening_complete(session);
    assert!(final_cell.is_some_and(|cell| cell != FormId::from_raw(0x0010_3df9)));
}

pub(super) fn assert_final_state(session: &mut Session, checkpoints: &Checkpoints) {
    assert_final_scene(session);
    assert!(checkpoints.saved_autosave && checkpoints.saved_creation && checkpoints.saved_exit);
}

/// Reloads the stage-55 autosave and checks restored identity and actor AI.
fn assert_autosave_loaded(session: &mut Session, checkpoints: &Checkpoints) {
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
    assert_eq!(
        session.tutorial_flags(),
        checkpoints.autosave_tutorial_flags
    );
    assert!(!session.tutorial_flags().is_empty());

    let doc = FormId::from_raw(0x0010_4c0f);
    assert_eq!(
        session.active_actor_package(doc),
        session.with_world(|world| {
            world.package_form_by_editor_id("VCG01DocMitchellTravelToPlayerAtTester")
        })
    );
    assert_eq!(
        session.active_actor_idle_model(doc).as_deref(),
        Some(r"Characters\_Male\IdleAnims\SmokingStanding.kf")
    );
}

/// Reloads the three checkpoint saves and checks restored character progress.
pub(super) fn assert_checkpoint_loads(session: &mut Session, checkpoints: &Checkpoints) {
    assert_autosave_loaded(session, checkpoints);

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

    let doc = FormId::from_raw(0x0010_4c0f);
    let chair = session
        .with_world(|world| world.reference_by_editor_id("DocMitchellChairREF"))
        .expect("chair reference");
    assert_eq!(
        session
            .with_script_world(|script, _world, _view| script.current_furniture_ref(doc))
            .flatten(),
        Some(chair)
    );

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
pub(super) fn assert_objective_stages(checkpoints: &Checkpoints) {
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

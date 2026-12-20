//! Non-modal opening notification display checks.

use openfnv_core::FormId;
use openfnv_data::{Message, Quest, RecordKind, Script, ScriptHeader, ScriptReference};
use openfnv_game::Session;
use openfnv_test_support::script::{arguments, begin_end_bytecode, line, ref_arg};
use openfnv_world::World;

use super::super::{advance, app_with_session, flat_cell, marked_entity, texts_under};
use crate::ui::toast::ToastRoot;

fn add_message(world: &mut World) -> FormId {
    let message_form = FormId::from_raw(0x840);
    let message_handle = world
        .add_form(message_form, RecordKind::Message, 0)
        .expect("message form");

    world
        .set_message(
            message_handle,
            Message {
                editor_id: Some("TutorialMove".to_string()),
                title: Some("Movement".to_string()),
                body: Some("Move with WASD.".to_string()),
                flags: 0,
                ..Message::default()
            },
        )
        .expect("message data");

    message_form
}

fn add_show_message_script(world: &mut World, message_form: FormId) -> FormId {
    let bytecode = begin_end_bytecode(&[line(None, 0x1059, &arguments(&[ref_arg(1)]))]);
    let header = ScriptHeader {
        is_compiled: true,
        data_size: bytecode.len() as u32,
        is_quest: true,
        ..ScriptHeader::default()
    };
    let script = Script {
        editor_id: Some("ShowTutorial".to_string()),
        header,
        bytecode,
        references: vec![ScriptReference::Form { form: message_form }],
        ..Script::default()
    };
    let script_form = FormId::from_raw(0x841);
    let handle = world
        .add_form(script_form, RecordKind::Script, 0)
        .expect("script form");

    world.set_script(handle, script).expect("script data");

    script_form
}

fn add_show_message_quest(world: &mut World, script_form: FormId) {
    let quest_form = world
        .add_form(FormId::from_raw(0x842), RecordKind::Quest, 0)
        .expect("quest form");

    world
        .set_quest(
            quest_form,
            Quest {
                editor_id: Some("ShowTutorialQuest".to_string()),
                script: Some(script_form),
                flags: 0x01,
                priority: 50,
                script_delay: 0.1,
                ..Quest::default()
            },
        )
        .expect("quest data");
}

fn notification_session() -> Session {
    let (mut world, cell_id) = flat_cell();
    let message_form = add_message(&mut world);
    let script_form = add_show_message_script(&mut world, message_form);

    add_show_message_quest(&mut world, script_form);

    Session::new(world, cell_id, 0).expect("session")
}

#[test]
fn non_modal_opening_notifications_are_shown_without_a_modal() {
    let session = notification_session();
    let mut app = app_with_session(session);

    app.update();

    for _ in 0..5 {
        advance(&mut app, 1.0 / 60.0);
    }

    let host = app.world().resource::<crate::SessionHost>();
    let session = host.session.as_ref().expect("session");

    assert!(session.opening_modal().is_none());
    assert!(!session.disabled_controls().movement);

    let root = marked_entity::<ToastRoot>(&mut app);
    let texts = texts_under(&mut app, root);

    assert!(
        texts.contains(&"Movement\nMove with WASD.".to_string()),
        "missing notification toast: {texts:?}"
    );
}

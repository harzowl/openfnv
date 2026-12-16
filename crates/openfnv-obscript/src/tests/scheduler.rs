//! Quest scheduler, delay and remote-variable tests.

use openfnv_core::FormId;
use openfnv_data::{Global, Quest, RecordKind, Script, ScriptReference};
use openfnv_test_support::script::line;

use super::{expression_bytes, script_with_body, set_local, text};
use crate::vm::bytecode::FLOW_SET;
use crate::{ScriptRuntime, ScriptView};

fn add_quest_script(world: &mut openfnv_world::World, script: Script) {
    add_quest_script_with(world, 0x0100_0100, script, 0.1);
}

fn add_quest_script_with(
    world: &mut openfnv_world::World,
    raw_base: u32,
    script: Script,
    script_delay: f32,
) {
    let script_id = FormId::from_raw(raw_base);
    let script_form = world
        .add_form(script_id, RecordKind::Script, 0)
        .expect("script form");
    world.set_script(script_form, script).expect("script");

    let quest_form = world
        .add_form(FormId::from_raw(raw_base + 1), RecordKind::Quest, 0)
        .expect("quest form");
    world
        .set_quest(
            quest_form,
            Quest {
                script: Some(script_id),
                flags: 1,
                script_delay,
                ..Quest::default()
            },
        )
        .expect("quest");
}

#[test]
fn rejected_quest_commands_are_left_out_of_runtime_instances() {
    let mut world = openfnv_world::World::default();
    let bad = script_with_body(line(None, 0x1020, &0u16.to_le_bytes()), Vec::new());

    add_quest_script(&mut world, bad);

    let runtime = ScriptRuntime::new(&world);
    assert_eq!(runtime.quest_count(), 0);
}

#[test]
fn quest_scripts_with_unsupported_reference_kinds_are_screened_out() {
    let mut world = openfnv_world::World::default();
    let other = FormId::from_raw(0x0100_0010);
    world
        .add_form(other, RecordKind::Other, 0)
        .expect("other form");

    let script = script_with_body(Vec::new(), vec![ScriptReference::Form { form: other }]);

    add_quest_script(&mut world, script);

    let runtime = ScriptRuntime::new(&world);
    assert_eq!(runtime.quest_count(), 0);
}

#[test]
fn double_to_int_uses_the_x86_indefinite_value_for_invalid_casts() {
    use crate::vm::double_to_int;

    assert_eq!(double_to_int(1.9), 1);
    assert_eq!(double_to_int(-1.9), -1);
    assert_eq!(double_to_int(2_147_483_647.0), i32::MAX);
    assert_eq!(double_to_int(2_147_483_648.0), i32::MIN);
    assert_eq!(double_to_int(-2_147_483_648.0), i32::MIN);
    assert_eq!(double_to_int(-2_147_483_649.0), i32::MIN);
    assert_eq!(double_to_int(f64::NAN), i32::MIN);
    assert_eq!(double_to_int(f64::INFINITY), i32::MIN);
}

#[test]
fn quest_delays_follow_the_retail_startup_stagger_and_default_setting() {
    let mut world = openfnv_world::World::default();
    let script = |marker: u16| {
        script_with_body(
            set_local(b'f', marker.min(2), &expression_bytes(&[text("1")])),
            Vec::new(),
        )
    };

    add_quest_script_with(&mut world, 0x0200, script(1), 0.0);
    add_quest_script_with(&mut world, 0x0210, script(2), 0.0);
    add_quest_script_with(&mut world, 0x0220, script(1), 0.0);
    add_quest_script_with(&mut world, 0x0230, script(2), 0.25);

    let mut runtime = ScriptRuntime::new(&world);
    assert_eq!(runtime.default_delay(), 5.0);
    assert_eq!(runtime.quest_delays(), vec![5.0, 2.5, 1.25, 0.0]);

    runtime.set_default_delay(4.0);
    assert_eq!(runtime.default_delay(), 4.0);
    assert_eq!(runtime.quest_delays(), vec![4.0, 2.0, 1.0, 0.0]);
}

#[test]
fn quest_scripts_can_read_another_quests_locals() {
    let mut world = openfnv_world::World::default();
    let quest_a = FormId::from_raw(0x0300);
    let script_a = script_with_body(
        set_local(b'f', 1, &expression_bytes(&[text("3")])),
        Vec::new(),
    );
    add_quest_script_with(&mut world, 0x0300, script_a, 0.1);

    let global = FormId::from_raw(0x0320);
    let global_form = world
        .add_form(global, RecordKind::Global, 0)
        .expect("global form");
    world
        .set_global(
            global_form,
            Global {
                editor_id: Some("RemoteResult".to_string()),
                value: 0.0,
            },
        )
        .expect("global");

    let mut remote_expr = vec![b' ', b'r'];
    remote_expr.extend_from_slice(&1u16.to_le_bytes());
    remote_expr.push(b'f');
    remote_expr.extend_from_slice(&1u16.to_le_bytes());

    let mut body = vec![b'G'];
    body.extend_from_slice(&2u16.to_le_bytes());
    body.extend_from_slice(&(remote_expr.len() as u16).to_le_bytes());
    body.extend_from_slice(&remote_expr);

    let script_b = script_with_body(
        line(None, FLOW_SET, &body),
        vec![
            ScriptReference::Form { form: quest_a },
            ScriptReference::Form { form: global },
        ],
    );
    add_quest_script_with(&mut world, 0x0310, script_b, 0.1);

    let mut runtime = ScriptRuntime::new(&world);
    let view = ScriptView {
        feet: [0.0; 3],
        rotation: openfnv_data::Rotation::ZERO,
        interior: false,
        raining: false,
    };
    runtime.update(&world, 0.1, &view);
    runtime.update(&world, 0.1, &view);

    assert_eq!(runtime.global_override(global), Some(3.0));
}

//! Quest scheduler, delay and remote-variable tests.

use openfnv_core::Seconds;
use openfnv_core::{FormId, Position};
use openfnv_data::{Global, Quest, RecordKind, Script, ScriptReference};
use openfnv_test_support::script::{line, ref_arg, z_number};

use super::{expression_bytes, script_with_body, set_local, text};
use crate::vm::bytecode::FlowOpcode;
use crate::{ScriptRuntime, ScriptView};

fn add_quest_script(world: &mut openfnv_world::World, script: Script) {
    add_quest_script_with(world, 0x0100_0100, script, 0.1);
}

pub(super) fn add_quest_script_with(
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
    let bad = script_with_body(line(None, 0x1026, &[]), Vec::new());

    add_quest_script(&mut world, bad);

    let runtime = ScriptRuntime::new(&world);
    assert_eq!(runtime.quest_count(), 0);
}

#[test]
fn quest_scripts_with_missing_direct_forms_are_screened_out() {
    let mut world = openfnv_world::World::default();
    let missing = FormId::from_raw(0x0100_0010);

    let script = script_with_body(Vec::new(), vec![ScriptReference::Form { form: missing }]);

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

    runtime.set_default_delay(Seconds::new(4.0));
    assert_eq!(runtime.default_delay(), 4.0);
    assert_eq!(runtime.quest_delays(), vec![4.0, 2.0, 1.0, 0.0]);
}

/// Adds one global form with an initial zero value for scheduled scripts.
fn add_global(world: &mut openfnv_world::World, raw: u32, name: &str) -> FormId {
    let global = FormId::from_raw(raw);
    let global_form = world
        .add_form(global, RecordKind::Global, 0)
        .expect("global form");
    world
        .set_global(
            global_form,
            Global {
                data: openfnv_data::GlobalData {
                    editor_id: Some(name.to_string()),
                    value: 0.0,
                },
                ..Global::default()
            },
        )
        .expect("global");

    global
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

    let global = add_global(&mut world, 0x0320, "RemoteResult");

    let mut remote_expr = vec![b' ', b'r'];
    remote_expr.extend_from_slice(&1u16.to_le_bytes());
    remote_expr.push(b'f');
    remote_expr.extend_from_slice(&1u16.to_le_bytes());

    let mut body = vec![b'G'];
    body.extend_from_slice(&2u16.to_le_bytes());
    body.extend_from_slice(&(remote_expr.len() as u16).to_le_bytes());
    body.extend_from_slice(&remote_expr);

    let script_b = script_with_body(
        line(None, FlowOpcode::Set.index(), &body),
        vec![
            ScriptReference::Form { form: quest_a },
            ScriptReference::Form { form: global },
        ],
    );
    add_quest_script_with(&mut world, 0x0310, script_b, 0.1);

    let mut runtime = ScriptRuntime::new(&world);
    let view = view();
    runtime.update(&mut world, Seconds::new(0.1), &view);
    runtime.update(&mut world, Seconds::new(0.1), &view);

    assert_eq!(runtime.global_override(global), Some(3.0));
}

fn ensure_reference_cell(world: &mut openfnv_world::World) {
    let cell_id = FormId::from_raw(0x0900);

    if world.cell_by_id(cell_id).is_some() {
        return;
    }

    let cell_form = world
        .add_form(cell_id, RecordKind::Cell, 0)
        .expect("cell form");
    world
        .add_cell(cell_form, openfnv_data::Cell::default(), None)
        .expect("cell");
}

fn ensure_reference_base(world: &mut openfnv_world::World, base_id: FormId) {
    if world.form(base_id).is_none() {
        world
            .add_form(base_id, RecordKind::Static, 0)
            .expect("base form");
    }
}

pub(super) fn add_reference(
    world: &mut openfnv_world::World,
    raw: u32,
    position: Position,
    disabled: bool,
) -> FormId {
    use openfnv_data::{Reference as ReferenceData, Transform};

    let cell_id = FormId::from_raw(0x0900);
    let base_id = FormId::from_raw(0x0800);

    ensure_reference_cell(world);
    ensure_reference_base(world, base_id);

    let cell = world.cell_by_id(cell_id).expect("cell");
    let form = world
        .add_form(FormId::from_raw(raw), RecordKind::Reference, 0)
        .expect("ref form");
    world
        .place_reference(
            form,
            world.form(base_id).expect("base form"),
            cell,
            ReferenceData {
                editor_id: None,
                base: base_id,
                transform: Transform::new(position, openfnv_data::Rotation::ZERO),
                metadata: openfnv_data::ReferenceMetadata {
                    initially_disabled: disabled,
                    ..openfnv_data::ReferenceMetadata::default()
                },
                enable_parent: None,
                teleport: None,
                ..Default::default()
            },
        )
        .expect("reference");

    FormId::from_raw(raw)
}

fn fade_arg(fade: bool) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&1u16.to_le_bytes());
    data.push(b'n');
    data.extend_from_slice(&i32::from(fade).to_le_bytes());

    data
}

pub(super) fn enable_line(owner: u16, fade: bool) -> Vec<u8> {
    line(Some(owner), 0x1021, &fade_arg(fade))
}

pub(super) fn disable_line(owner: u16, fade: bool) -> Vec<u8> {
    line(Some(owner), 0x1022, &fade_arg(fade))
}

fn move_line(owner: u16, target: u16) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&1u16.to_le_bytes());
    data.extend_from_slice(&ref_arg(target));

    line(Some(owner), 0x109e, &data)
}

pub(super) fn view() -> ScriptView {
    ScriptView {
        feet: Position::ZERO,
        rotation: openfnv_data::Rotation::ZERO,
        context: crate::ScriptViewContext {
            interior: false,
            raining: false,
            snowing: false,
            weather_percent: 0.0,
            day_of_week: 0,
            player_level: 1,
            frame_delta: 0.1,
        },
        current_weather: None,
        game_time: openfnv_core::GameTime::from_hours(12.0),
        container: None,
        player_cell: Some(FormId::from_raw(0x900)),
    }
}

fn run_script_once(
    world: &mut openfnv_world::World,
    body: Vec<u8>,
    references: Vec<ScriptReference>,
    processor_count: u32,
) -> ScriptRuntime {
    add_quest_script_with(world, 0x0100_0100, script_with_body(body, references), 0.1);

    let mut runtime = ScriptRuntime::new(world);
    runtime.set_processor_count(processor_count);
    runtime.update(world, Seconds::new(0.1), &view());

    runtime
}

#[test]
fn enable_and_disable_apply_after_the_script_run_in_lifo_order() {
    let mut world = openfnv_world::World::default();
    let first = add_reference(&mut world, 0x0a00, Position::ZERO, true);
    let second = add_reference(&mut world, 0x0a01, Position::ZERO, true);
    let references = vec![
        ScriptReference::Form { form: first },
        ScriptReference::Form { form: second },
    ];
    let body = [enable_line(1, false), enable_line(2, false)].concat();
    let runtime = run_script_once(&mut world, body, references, 1);

    assert_eq!(runtime.reference_enabled_override(first), Some(true));
    assert_eq!(runtime.reference_enabled_override(second), Some(true));
}

#[test]
fn enable_cancels_a_pending_fade_disable() {
    let mut world = openfnv_world::World::default();
    let reference = add_reference(&mut world, 0x0a00, Position::ZERO, false);
    let body = [disable_line(1, true), enable_line(1, false)].concat();
    let references = vec![ScriptReference::Form { form: reference }];
    let runtime = run_script_once(&mut world, body, references, 1);

    assert_ne!(runtime.reference_enabled_override(reference), Some(false));
}

#[test]
fn queued_moves_drain_in_fifo_order_after_the_delay_lists() {
    let mut world = openfnv_world::World::default();
    let first = add_reference(&mut world, 0x0a00, Position::ZERO, false);
    let second = add_reference(&mut world, 0x0a01, Position::from_xz(10.0, 0.0), false);
    let third = add_reference(&mut world, 0x0a02, Position::from_xz(20.0, 0.0), false);
    let references = vec![
        ScriptReference::Form { form: first },
        ScriptReference::Form { form: second },
        ScriptReference::Form { form: third },
    ];
    let body = [move_line(1, 2), move_line(2, 3)].concat();
    let runtime = run_script_once(&mut world, body, references, 2);

    let moved_first = runtime.reference_transform(first).expect("first move");
    let moved_second = runtime.reference_transform(second).expect("second move");
    assert!(
        (moved_first.position.x - 10.0).abs() < 1e-5,
        "{}",
        moved_first.position.x
    );
    assert!(
        (moved_second.position.x - 20.0).abs() < 1e-5,
        "{}",
        moved_second.position.x
    );
}

#[test]
fn set_quest_delay_stores_a_processing_delay_override() {
    let mut world = openfnv_world::World::default();
    let quest = FormId::from_raw(0x0100_0200);
    let target_form = world
        .add_form(quest, RecordKind::Quest, 0)
        .expect("target quest form");
    world
        .set_quest(target_form, Quest::default())
        .expect("target quest");

    let script = script_with_body(
        line(None, 0x11dc, &{
            let mut data = Vec::new();
            data.extend_from_slice(&2u16.to_le_bytes());
            data.extend_from_slice(&ref_arg(1));
            data.extend_from_slice(&z_number(0.25));

            data
        }),
        vec![ScriptReference::Form { form: quest }],
    );
    add_quest_script_with(&mut world, 0x0100_0100, script, 0.1);

    let mut runtime = ScriptRuntime::new(&world);
    runtime.update(&mut world, Seconds::new(0.1), &view());

    assert!(
        (runtime
            .quest_delay_overrides()
            .get(&quest)
            .copied()
            .unwrap_or(0.0)
            - 0.25)
            .abs()
            < 1e-6
    );
}

#[test]
fn toggle_script_processing_pauses_and_resumes_quest_runs() {
    let mut world = openfnv_world::World::default();
    let reference = add_reference(&mut world, 0x0a00, Position::ZERO, true);
    let script = script_with_body(
        enable_line(1, false),
        vec![ScriptReference::Form { form: reference }],
    );
    add_quest_script_with(&mut world, 0x0100_0100, script, 0.1);

    let mut runtime = ScriptRuntime::new(&world);
    assert!(runtime.script_processing_enabled());
    assert!(!runtime.toggle_script_processing());

    runtime.update(&mut world, Seconds::new(0.1), &view());
    assert_eq!(runtime.reference_enabled_override(reference), None);

    assert!(runtime.toggle_script_processing());
    runtime.update(&mut world, Seconds::new(0.1), &view());
    assert_eq!(runtime.reference_enabled_override(reference), Some(true));
}

#[test]
fn script_requests_global_time_multiplier_changes() {
    let mut world = openfnv_world::World::default();
    let body = line(None, 0x1186, &{
        let mut data = Vec::new();
        data.extend_from_slice(&2u16.to_le_bytes());
        data.extend_from_slice(&z_number(0.5));
        data.push(b'n');
        data.extend_from_slice(&1i32.to_le_bytes());

        data
    });
    add_quest_script_with(
        &mut world,
        0x0100_0100,
        script_with_body(body, Vec::new()),
        0.1,
    );

    let mut runtime = ScriptRuntime::new(&world);
    runtime.update(&mut world, Seconds::new(0.1), &view());

    assert_eq!(
        runtime.take_time_multiplier_action(),
        Some(crate::TimeMultiplierAction {
            multiplier: 0.5,
            ignore_audio: true,
        })
    );
    assert_eq!(runtime.take_time_multiplier_action(), None);
}

#[test]
fn script_random_percent_uses_the_shared_generator() {
    let mut world = openfnv_world::World::default();
    let global = add_global(&mut world, 0x0321, "RandomResult");

    let expression = [b' ', b'X', 0x4d, 0x10, 0, 0];
    let mut data = vec![b'G'];
    data.extend_from_slice(&1u16.to_le_bytes());
    data.extend_from_slice(&(expression.len() as u16).to_le_bytes());
    data.extend_from_slice(&expression);

    let script = script_with_body(
        line(None, FlowOpcode::Set.index(), &data),
        vec![ScriptReference::Form { form: global }],
    );
    add_quest_script_with(&mut world, 0x0100_0100, script, 0.1);

    let mut runtime = ScriptRuntime::new(&world);
    runtime.set_random_seed(1);
    runtime.update(&mut world, Seconds::new(0.1), &view());
    assert_eq!(runtime.global_override(global), Some(80.0));
    runtime.update(&mut world, Seconds::new(0.1), &view());
    assert_eq!(runtime.global_override(global), Some(50.0));
}

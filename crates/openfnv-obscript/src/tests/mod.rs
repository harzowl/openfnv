//! Unit tests for script bytecode, expressions, commands and support screening.

mod actor_commands;
mod commands;
mod inventory;
mod inventory_fixture;
mod inventory_leveled;
mod mock;
mod primitives;
mod scheduler;
mod stress;
mod variables;
mod world_commands;

use mock::MockHost;

use openfnv_core::FormId;
use openfnv_data::{Script, ScriptHeader, ScriptReference, ScriptVariable};
use openfnv_test_support::script::{condition, line};

use crate::error::ScriptError;
use crate::vm;
use crate::vm::bytecode::{FIRST_FUNCTION, FlowOpcode, Token, script_supported};
use crate::vm::expression;
use crate::vm::locals::Locals;

fn prepare_script(body: Vec<u8>, references: Vec<ScriptReference>) -> (Script, Locals, MockHost) {
    let script = script_with_body(body, references);
    let locals = Locals::from_script(&script);

    (script, locals, MockHost::default())
}

fn run_prepared(script: &Script, locals: &mut Locals, host: &mut MockHost) {
    vm::run_script(script, locals, host).expect("run");
}

fn call_command(
    code: u16,
    owner: Option<FormId>,
    params: &[u8],
    script: &Script,
    locals: &Locals,
    host: &mut MockHost,
) -> Result<f64, ScriptError> {
    vm::command::call_function(code, owner, params, script, locals, host)
}

fn command_fixture() -> (FormId, Script, Locals, MockHost) {
    let form = FormId::from_raw(0x0100_0a01);
    let script = script_with_body(Vec::new(), vec![ScriptReference::Form { form }]);
    let locals = Locals::from_script(&script);

    (form, script, locals, MockHost::default())
}

pub(super) fn local(tag: u8, id: u16) -> Vec<u8> {
    let mut out = vec![b' ', tag];
    out.extend_from_slice(&id.to_le_bytes());

    out
}

pub(super) fn text(value: &str) -> Vec<u8> {
    let mut out = vec![b' '];
    out.extend_from_slice(value.as_bytes());

    out
}

pub(super) fn expression_bytes(parts: &[Vec<u8>]) -> Vec<u8> {
    parts.iter().flatten().copied().collect()
}

pub(super) fn set_local(kind: u8, id: u16, expression: &[u8]) -> Vec<u8> {
    let mut data = vec![kind];
    data.extend_from_slice(&id.to_le_bytes());
    data.extend_from_slice(&(expression.len() as u16).to_le_bytes());
    data.extend_from_slice(expression);

    line(None, FlowOpcode::Set.index(), &data)
}

pub(super) fn script_with_body(body: Vec<u8>, references: Vec<ScriptReference>) -> Script {
    let mut block = body.clone();
    block.extend_from_slice(&line(None, FlowOpcode::End.index(), &[]));

    let mut begin = Vec::new();
    begin.extend_from_slice(&0i16.to_le_bytes());
    begin.extend_from_slice(&(block.len() as u32).to_le_bytes());

    let mut bytecode = line(None, FlowOpcode::ScriptName.index(), &[]);
    bytecode.extend_from_slice(&line(None, FlowOpcode::Begin.index(), &begin));
    bytecode.extend_from_slice(&block);

    Script {
        editor_id: Some("TestScript".to_string()),
        header: ScriptHeader {
            is_quest: true,
            is_compiled: true,
            data_size: bytecode.len() as u32,
            ..ScriptHeader::default()
        },
        source: None,
        bytecode,
        variables: vec![
            ScriptVariable {
                id: 1,
                initial_value: 0.0,
                is_string: false,
                name: Some("fOne".to_string()),
            },
            ScriptVariable {
                id: 2,
                initial_value: 0.0,
                is_string: false,
                name: Some("sTwo".to_string()),
            },
        ],
        references,
    }
}

#[test]
fn evaluates_postfix_locals_operators_and_function_calls() {
    let script = script_with_body(Vec::new(), Vec::new());
    let mut locals = Locals::from_script(&script);
    let mut host = MockHost::default();
    locals.set(1, 2.0);

    let expr = expression_bytes(&[local(b'f', 1), text("40"), text("+")]);
    let value = expression::Value::evaluate(&script, &locals, &mut host, &expr).expect("value");
    assert_eq!(value.to_f64(), 42.0);

    let compare = expression_bytes(&[
        local(b'f', 1),
        text("2"),
        text("=="),
        local(b'f', 1),
        text("3"),
        text("!="),
        text("&&"),
    ]);
    let compare_value =
        expression::Value::evaluate(&script, &locals, &mut host, &compare).expect("compare");

    assert!(compare_value.truthy());

    let seconds = [b' ', b'X', 0x0c, 0x10, 0, 0];
    let value =
        expression::Value::evaluate(&script, &locals, &mut host, &seconds).expect("seconds");
    assert_eq!(value.to_f64(), 0.5);
}

#[test]
fn rejects_division_by_zero_and_malformed_expressions() {
    let script = script_with_body(Vec::new(), Vec::new());
    let locals = Locals::from_script(&script);
    let mut host = MockHost::default();
    let divide = expression_bytes(&[text("1"), text("0"), text("/")]);
    assert_eq!(
        expression::Value::evaluate(&script, &locals, &mut host, &divide),
        Err(ScriptError::DivisionByZero)
    );

    let extra = expression_bytes(&[text("1"), text("2")]);
    assert_eq!(
        expression::Value::evaluate(&script, &locals, &mut host, &extra),
        Err(ScriptError::BadExpression)
    );
}

#[test]
fn tokenizer_classifies_owner_reference_global_and_local_tokens() {
    let mut bytes = vec![b' ', b'r'];
    bytes.extend_from_slice(&3u16.to_le_bytes());
    bytes.extend_from_slice(b"X");
    bytes.extend_from_slice(&0x1023u16.to_le_bytes());
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(b" Z");
    bytes.extend_from_slice(&1u16.to_le_bytes());

    let tokens = Token::tokenize(&bytes).expect("tokens");

    assert_eq!(tokens.len(), 3);
    assert!(matches!(
        tokens[0],
        crate::vm::bytecode::Token::Owner { index: 3 }
    ));
    assert!(matches!(
        tokens[1],
        crate::vm::bytecode::Token::Call { code: 0x1023, .. }
    ));
    assert!(matches!(
        tokens[2],
        crate::vm::bytecode::Token::Reference { index: 1 }
    ));
}

#[test]
fn remote_script_variables_are_tokenized_supported_and_evaluated() {
    let mut bytes = vec![b' ', b'r'];
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.push(b's');
    bytes.extend_from_slice(&15u16.to_le_bytes());
    bytes.extend_from_slice(b" 1 ==");

    let tokens = Token::tokenize(&bytes).expect("tokens");
    assert!(matches!(
        tokens[0],
        crate::vm::bytecode::Token::RemoteVariable {
            index: 1,
            kind: b's',
            id: 15,
        }
    ));
    assert!(expression::supported(&bytes));

    let script = script_with_body(
        Vec::new(),
        vec![ScriptReference::Form {
            form: FormId::from_raw(0x0100_0200),
        }],
    );
    let locals = Locals::from_script(&script);
    let mut host = MockHost::default();
    let compare = expression_bytes(&[
        vec![b' ', b'r'],
        1u16.to_le_bytes().to_vec(),
        vec![b's'],
        15u16.to_le_bytes().to_vec(),
        text("2.5"),
        text("=="),
    ]);
    assert!(
        expression::Value::evaluate(&script, &locals, &mut host, &compare)
            .expect("compare")
            .truthy()
    );
}

#[test]
fn runs_if_else_with_line_skip_counts() {
    let if_expr = expression_bytes(&[local(b's', 2), text("0"), text("==")]);
    let mut body = line(None, FlowOpcode::If.index(), &condition(1, &if_expr));
    body.extend_from_slice(&set_local(b's', 2, &expression_bytes(&[text("1")])));
    body.extend_from_slice(&line(None, FlowOpcode::Else.index(), &1i16.to_le_bytes()));
    body.extend_from_slice(&set_local(b's', 2, &expression_bytes(&[text("2")])));
    body.extend_from_slice(&line(None, FlowOpcode::EndIf.index(), &[]));

    let (script, mut locals, mut host) = prepare_script(body, Vec::new());
    run_prepared(&script, &mut locals, &mut host);
    assert_eq!(locals.get(2), 1.0);

    run_prepared(&script, &mut locals, &mut host);
    assert_eq!(locals.get(2), 2.0);
}

#[test]
fn executes_reference_commands_and_move_offsets() {
    let moved = FormId::from_raw(0x0100_0a01);
    let target = FormId::from_raw(0x0100_0002);
    let global = FormId::from_raw(0x0100_0003);
    let references = vec![
        ScriptReference::Form { form: moved },
        ScriptReference::Form { form: target },
        ScriptReference::Form { form: global },
    ];
    let mut body = line(Some(1), FIRST_FUNCTION + 0x21, &0u16.to_le_bytes());
    let mut move_data = vec![4u16.to_le_bytes().to_vec()];
    let mut ref_arg = vec![b'r'];
    ref_arg.extend_from_slice(&2u16.to_le_bytes());
    move_data.push(ref_arg);

    for _ in 0..2 {
        move_data.push(vec![b'z']);
        move_data.push(0.15f64.to_le_bytes().to_vec());
    }

    move_data.push(vec![b'G']);
    move_data.push(3u16.to_le_bytes().to_vec());

    let move_args: Vec<u8> = move_data.into_iter().flatten().collect();
    body.extend_from_slice(&line(Some(1), FIRST_FUNCTION + 0x9e, &move_args));

    let (script, mut locals, mut host) = prepare_script(body, references);
    run_prepared(&script, &mut locals, &mut host);
    assert_eq!(host.enabled, Some((true, false)));

    let (form, target_form, offset) = host.moved.expect("move");
    assert_eq!(form, moved);
    assert_eq!(target_form, target);
    assert_eq!(offset, openfnv_core::Offset::new(0.15, 0.15, 0.25));
}

#[test]
fn support_screen_accepts_known_commands_and_rejects_others() {
    let mut body = set_local(b'f', 1, &expression_bytes(&[local(b'f', 1)]));
    body.extend_from_slice(&line(
        None,
        FlowOpcode::If.index(),
        &condition(0, &expression_bytes(&[text("1")])),
    ));
    body.extend_from_slice(&line(None, FlowOpcode::EndIf.index(), &[]));

    let supported = script_with_body(body, Vec::new());
    assert!(script_supported(&supported));

    let unsupported = script_with_body(line(None, FIRST_FUNCTION + 0x026, &[]), Vec::new());
    assert!(!script_supported(&unsupported));
}

#[test]
fn executes_transform_scale_and_self_commands() {
    use openfnv_test_support::script::z_number;

    let (form, script, locals, mut host) = command_fixture();

    let position: Vec<u8> = [2u16.to_le_bytes().to_vec(), vec![b'Z'], z_number(7.5)].concat();
    call_command(
        FIRST_FUNCTION + 0x007,
        Some(form),
        &position,
        &script,
        &locals,
        &mut host,
    )
    .expect("set pos");
    assert_eq!(host.position.z, 7.5);

    let scale = [1u16.to_le_bytes().to_vec(), z_number(2.0)].concat();
    call_command(
        FIRST_FUNCTION + 0x13c,
        Some(form),
        &scale,
        &script,
        &locals,
        &mut host,
    )
    .expect("set scale");
    assert_eq!(host.scale, 2.0);

    let self_ref = call_command(
        FIRST_FUNCTION + 0x0ce,
        Some(form),
        &[],
        &script,
        &locals,
        &mut host,
    )
    .expect("self");
    assert_eq!(self_ref.to_bits() as u32, form.raw());
}

#[test]
fn executes_game_setting_query_with_string_argument() {
    use openfnv_data::GameSettingValue;
    use openfnv_test_support::script::string_arg;

    let (_form, script, locals, mut host) = command_fixture();
    host.game_setting = Some(GameSettingValue::Float { value: 12.5 });

    let params = [1u16.to_le_bytes().to_vec(), string_arg("fTestValue")].concat();
    let value = call_command(
        FIRST_FUNCTION + 0x100,
        None,
        &params,
        &script,
        &locals,
        &mut host,
    )
    .expect("get game setting");
    assert_eq!(value, 12.5);

    host.game_setting = Some(GameSettingValue::Int { value: 7 });

    let int_params = [1u16.to_le_bytes().to_vec(), string_arg("iTestValue")].concat();
    let value = call_command(
        FIRST_FUNCTION + 0x100,
        None,
        &int_params,
        &script,
        &locals,
        &mut host,
    )
    .expect("get int game setting");
    assert_eq!(value, 7.0);

    host.game_setting = None;

    let missing = call_command(
        FIRST_FUNCTION + 0x100,
        None,
        &params,
        &script,
        &locals,
        &mut host,
    )
    .expect("missing game setting");
    assert_eq!(missing, 0.0);
}

#[test]
fn executes_weather_commands() {
    use openfnv_test_support::script::ref_arg;

    let (form, script, locals, mut host) = command_fixture();

    let set_weather = [
        2u16.to_le_bytes().to_vec(),
        ref_arg(1),
        vec![b'n'],
        1i32.to_le_bytes().to_vec(),
    ]
    .concat();
    call_command(
        FIRST_FUNCTION + 0x104,
        None,
        &set_weather,
        &script,
        &locals,
        &mut host,
    )
    .expect("set weather");
    assert_eq!(host.set_weather, Some((form, true)));

    let force_weather = [1u16.to_le_bytes().to_vec(), ref_arg(1)].concat();
    call_command(
        FIRST_FUNCTION + 0x12d,
        None,
        &force_weather,
        &script,
        &locals,
        &mut host,
    )
    .expect("force weather");
    assert_eq!(host.force_weather, Some((form, false)));

    call_command(
        FIRST_FUNCTION + 0x158,
        None,
        &[],
        &script,
        &locals,
        &mut host,
    )
    .expect("release weather");
    assert!(host.released);
}

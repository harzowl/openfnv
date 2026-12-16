//! Unit tests for script bytecode, expressions, commands and support screening.

use openfnv_core::FormId;
use openfnv_data::{Quest, RecordKind, Script, ScriptHeader, ScriptReference, ScriptVariable};
use openfnv_test_support::script::{condition, line};

use crate::error::ScriptError;
use crate::vm;
use crate::vm::bytecode::{
    FIRST_FUNCTION, FLOW_BEGIN, FLOW_ELSE, FLOW_END, FLOW_END_IF, FLOW_IF, FLOW_SCRIPT_NAME,
    FLOW_SET, script_supported, tokenize_expression,
};
use crate::vm::expression;
use crate::vm::locals::Locals;
use crate::{ScriptHost, ScriptRuntime};

struct MockHost {
    raining: bool,
    seconds: f64,
    global: f64,
    position: [f32; 3],
    angles: [f64; 3],
    disabled: bool,
    enabled: Option<bool>,
    moved: Option<(FormId, FormId, [f32; 3])>,
}

impl Default for MockHost {
    fn default() -> Self {
        Self {
            raining: false,
            seconds: 0.5,
            global: 0.25,
            position: [1.0, 2.0, 3.0],
            angles: [-40.0, 0.0, 90.0],
            disabled: false,
            enabled: None,
            moved: None,
        }
    }
}

impl ScriptHost for MockHost {
    fn is_raining(&self) -> bool {
        self.raining
    }

    fn seconds_passed(&self) -> f64 {
        self.seconds
    }

    fn is_in_interior(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(false)
    }

    fn global_value(&self, _form: FormId) -> Result<f64, ScriptError> {
        Ok(self.global)
    }

    fn set_global(&mut self, _form: FormId, value: f32) -> Result<(), ScriptError> {
        self.global = f64::from(value);

        Ok(())
    }

    fn reference_position(&self, _form: FormId) -> Result<[f32; 3], ScriptError> {
        Ok(self.position)
    }

    fn reference_angles(&self, _form: FormId) -> Result<[f64; 3], ScriptError> {
        Ok(self.angles)
    }

    fn reference_disabled(&self, _form: FormId) -> Result<bool, ScriptError> {
        Ok(self.disabled)
    }

    fn move_reference(
        &mut self,
        form: FormId,
        target: FormId,
        offset: [f32; 3],
    ) -> Result<(), ScriptError> {
        self.moved = Some((form, target, offset));

        Ok(())
    }

    fn set_reference_enabled(&mut self, _form: FormId, enabled: bool) -> Result<(), ScriptError> {
        self.enabled.replace(enabled);

        Ok(())
    }
}

fn prepare_script(body: Vec<u8>, references: Vec<ScriptReference>) -> (Script, Locals, MockHost) {
    let script = script_with_body(body, references);
    let locals = Locals::from_script(&script);

    (script, locals, MockHost::default())
}

fn run_prepared(script: &Script, locals: &mut Locals, host: &mut MockHost) {
    vm::run_script(script, locals, host).expect("run");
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
    line(None, FLOW_SET, &data)
}

pub(super) fn script_with_body(body: Vec<u8>, references: Vec<ScriptReference>) -> Script {
    let mut block = body.clone();
    block.extend_from_slice(&line(None, FLOW_END, &[]));

    let mut begin = Vec::new();
    begin.extend_from_slice(&0i16.to_le_bytes());
    begin.extend_from_slice(&(block.len() as u32).to_le_bytes());

    let mut bytecode = line(None, FLOW_SCRIPT_NAME, &[]);
    bytecode.extend_from_slice(&line(None, FLOW_BEGIN, &begin));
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
    let value = expression::evaluate(&script, &locals, &mut host, &expr).expect("value");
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
    assert!(
        expression::evaluate(&script, &locals, &mut host, &compare)
            .expect("compare")
            .truthy()
    );

    let seconds = [b' ', b'X', 0x0c, 0x10, 0, 0];
    let value = expression::evaluate(&script, &locals, &mut host, &seconds).expect("seconds");
    assert_eq!(value.to_f64(), 0.5);
}

#[test]
fn rejects_division_by_zero_and_malformed_expressions() {
    let script = script_with_body(Vec::new(), Vec::new());
    let locals = Locals::from_script(&script);
    let mut host = MockHost::default();
    let divide = expression_bytes(&[text("1"), text("0"), text("/")]);
    assert_eq!(
        expression::evaluate(&script, &locals, &mut host, &divide),
        Err(ScriptError::DivisionByZero)
    );

    let extra = expression_bytes(&[text("1"), text("2")]);
    assert_eq!(
        expression::evaluate(&script, &locals, &mut host, &extra),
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

    let tokens = tokenize_expression(&bytes).expect("tokens");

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
fn remote_script_variables_are_tokenized_and_screened_out() {
    let mut bytes = vec![b' ', b'r'];
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.push(b's');
    bytes.extend_from_slice(&15u16.to_le_bytes());
    bytes.extend_from_slice(b" 1 ==");

    let tokens = tokenize_expression(&bytes).expect("tokens");
    assert!(matches!(
        tokens[0],
        crate::vm::bytecode::Token::RemoteVariable {
            index: 1,
            kind: b's',
            id: 15,
        }
    ));
    assert!(!expression::supported(&bytes));
}

#[test]
fn runs_if_else_with_line_skip_counts() {
    let if_expr = expression_bytes(&[local(b's', 2), text("0"), text("==")]);
    let mut body = line(None, FLOW_IF, &condition(1, &if_expr));
    body.extend_from_slice(&set_local(b's', 2, &expression_bytes(&[text("1")])));
    body.extend_from_slice(&line(None, FLOW_ELSE, &1i16.to_le_bytes()));
    body.extend_from_slice(&set_local(b's', 2, &expression_bytes(&[text("2")])));
    body.extend_from_slice(&line(None, FLOW_END_IF, &[]));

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
    assert_eq!(host.enabled, Some(true));

    let (form, target_form, offset) = host.moved.expect("move");
    assert_eq!(form, moved);
    assert_eq!(target_form, target);
    assert_eq!(offset, [0.15, 0.15, 0.25]);
}

#[test]
fn support_screen_accepts_known_commands_and_rejects_others() {
    let mut body = set_local(b'f', 1, &expression_bytes(&[local(b'f', 1)]));
    body.extend_from_slice(&line(
        None,
        FLOW_IF,
        &condition(0, &expression_bytes(&[text("1")])),
    ));
    body.extend_from_slice(&line(None, FLOW_END_IF, &[]));

    let supported = script_with_body(body, Vec::new());
    assert!(script_supported(&supported));

    let unsupported = script_with_body(
        line(None, FIRST_FUNCTION + 0x20, &0u16.to_le_bytes()),
        Vec::new(),
    );
    assert!(!script_supported(&unsupported));
}

fn add_quest_script(world: &mut openfnv_world::World, script: Script) {
    let script_id = FormId::from_raw(0x0100_0100);
    let script_form = world
        .add_form(script_id, RecordKind::Script, 0)
        .expect("script form");
    world.set_script(script_form, script).expect("script");

    let quest_form = world
        .add_form(FormId::from_raw(0x0100_0101), RecordKind::Quest, 0)
        .expect("quest form");
    world
        .set_quest(
            quest_form,
            Quest {
                script: Some(script_id),
                flags: 1,
                script_delay: 0.1,
                ..Quest::default()
            },
        )
        .expect("quest");
}

#[test]
fn rejected_quest_commands_are_left_out_of_runtime_instances() {
    let mut world = openfnv_world::World::default();
    let bad = script_with_body(
        line(None, FIRST_FUNCTION + 0x20, &0u16.to_le_bytes()),
        Vec::new(),
    );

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

//! Time, random, global and math primitive command tests.

use openfnv_core::GameTime;
use openfnv_test_support::script::{ref_arg, z_number};

use super::{call_command, command_fixture};
use crate::vm::bytecode::FIRST_FUNCTION;

fn params(parts: &[Vec<u8>]) -> Vec<u8> {
    let mut out = (parts.len() as u16).to_le_bytes().to_vec();

    for part in parts {
        out.extend_from_slice(part);
    }

    out
}

fn integer_arg(value: i32) -> Vec<u8> {
    let mut out = vec![b'n'];
    out.extend_from_slice(&value.to_le_bytes());

    out
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-4,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn queries_time_day_of_week_and_random_percent() {
    let (_form, script, locals, mut host) = command_fixture();
    host.game_time = GameTime::from_hours(19.75);
    host.day_of_week = 6;
    host.random_percent = 99;

    let time = call_command(
        FIRST_FUNCTION + 0x012,
        None,
        &[],
        &script,
        &locals,
        &mut host,
    )
    .expect("GetCurrentTime");
    assert_eq!(time, 19.75);

    let day = call_command(
        FIRST_FUNCTION + 0x0aa,
        None,
        &[],
        &script,
        &locals,
        &mut host,
    )
    .expect("GetDayOfWeek");
    assert_eq!(day, 6.0);

    let percent = call_command(
        FIRST_FUNCTION + 0x04d,
        None,
        &[],
        &script,
        &locals,
        &mut host,
    )
    .expect("GetRandomPercent");
    assert_eq!(percent, 99.0);
}

#[test]
fn reads_globals_and_requests_time_multiplier_changes() {
    let (_form, script, locals, mut host) = command_fixture();

    host.global = Some(4.5);

    let global = params(&[ref_arg(1)]);
    let value = call_command(
        FIRST_FUNCTION + 0x04a,
        None,
        &global,
        &script,
        &locals,
        &mut host,
    )
    .expect("GetGlobalValue");
    assert_eq!(value, 4.5);

    host.global = None;

    let missing = call_command(
        FIRST_FUNCTION + 0x04a,
        None,
        &global,
        &script,
        &locals,
        &mut host,
    )
    .expect("missing GetGlobalValue");
    assert_eq!(missing, -1.0);

    let with_audio = params(&[z_number(0.5), integer_arg(1)]);
    call_command(
        FIRST_FUNCTION + 0x186,
        None,
        &with_audio,
        &script,
        &locals,
        &mut host,
    )
    .expect("SetGlobalTimeMultiplier");
    assert_eq!(host.time_multiplier, Some((0.5, true)));

    let without_audio = params(&[z_number(2.0)]);
    call_command(
        FIRST_FUNCTION + 0x186,
        None,
        &without_audio,
        &script,
        &locals,
        &mut host,
    )
    .expect("SetGlobalTimeMultiplier default");
    assert_eq!(host.time_multiplier, Some((2.0, false)));
}

#[test]
fn executes_trigonometric_logarithm_and_absolute_commands() {
    let (_form, script, locals, mut host) = command_fixture();

    let cases = [
        (0x21c, vec![z_number(90.0)], 1.0),
        (0x21c, vec![z_number(0.5), integer_arg(1)], 30.0),
        (0x21d, vec![z_number(60.0)], 0.5),
        (0x21d, vec![z_number(0.5), integer_arg(1)], 60.0),
        (0x21e, vec![z_number(45.0)], 1.0),
        (0x21e, vec![z_number(1.0), integer_arg(1)], 45.0),
        (0x21f, vec![z_number(9.0)], 3.0),
        (0x221, vec![z_number(-3.5)], 3.5),
        (0x220, vec![z_number(std::f64::consts::E)], 1.0),
        (0x220, vec![z_number(8.0), z_number(2.0)], 3.0),
        (0x220, vec![z_number(5.0), z_number(1.0)], 0.0),
    ];

    for (opcode, parts, expected) in cases {
        let args = params(&parts);
        let value = call_command(
            FIRST_FUNCTION + opcode,
            None,
            &args,
            &script,
            &locals,
            &mut host,
        )
        .expect("math command");
        assert_close(value, expected);
    }
}

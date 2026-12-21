//! Stress and copy-avoidance tests for quest locals and pending actions.

use openfnv_core::{FormId, Position, Seconds};
use openfnv_data::ScriptReference;
use openfnv_world::World;

use super::scheduler::{add_quest_script_with, add_reference, disable_line, enable_line, view};
use super::{expression_bytes, local, script_with_body, set_local, text};
use crate::ScriptRuntime;
use crate::state::SharedState;

#[test]
fn pending_enable_list_drains_newest_first_without_duplicates() {
    let mut shared = SharedState::default();
    let forms: Vec<FormId> = (0..64)
        .map(|index| FormId::from_raw(0x1000 + index))
        .collect();

    for form in &forms {
        shared.add_pending_enabled(*form);
    }

    shared.add_pending_enabled(forms[0]);
    shared.remove_delayed(forms[1]);

    let mut drained = Vec::new();

    while let Some(form) = shared.reference_state.pending_enabled.pop_newest() {
        drained.push(form);
    }

    let mut expected = vec![forms[0]];
    expected.extend(forms[2..].iter().rev().copied());

    assert_eq!(drained, expected);
    assert!(!shared.is_pending_enabled(forms[1]));
}

#[test]
fn pending_disable_lists_drain_newest_first_and_keep_one_action_per_form() {
    let mut shared = SharedState::default();
    let forms: Vec<FormId> = (0..512)
        .map(|index| FormId::from_raw(0x2000 + index))
        .collect();

    for _ in 0..8 {
        for form in &forms {
            shared.add_pending_disabled(*form, false);
            shared.add_pending_disabled(*form, true);
            shared.add_pending_disabled(*form, false);
            shared.remove_delayed(*form);
            shared.add_pending_disabled(*form, false);
        }
    }

    for form in &forms[..256] {
        shared.add_pending_disabled(*form, true);
    }

    let mut disabled = Vec::new();

    while let Some(form) = shared.reference_state.pending_disabled.pop_newest() {
        disabled.push(form);
    }

    let mut fade_disabled = Vec::new();

    while let Some(form) = shared.reference_state.pending_fade_disabled.pop_newest() {
        fade_disabled.push(form);
    }

    assert_eq!(
        disabled,
        forms[256..].iter().rev().copied().collect::<Vec<_>>()
    );
    assert_eq!(
        fade_disabled,
        forms[..256].iter().rev().copied().collect::<Vec<_>>()
    );
}

#[test]
fn unchanged_quests_skip_local_copies_and_snapshot_publications() {
    let mut world = World::default();
    let writer = script_with_body(
        set_local(
            b'f',
            1,
            &expression_bytes(&[local(b'f', 1), text("1"), text("+")]),
        ),
        Vec::new(),
    );
    let idle = script_with_body(Vec::new(), Vec::new());
    let total = 64usize;
    let mut writers = 0usize;

    for index in 0..total {
        let base = u32::try_from(index).expect("quest index") * 0x10 + 0x1000;
        let script = if index % 2 == 0 {
            writers += 1;

            writer.clone()
        } else {
            idle.clone()
        };
        add_quest_script_with(&mut world, base, script, 0.1);
    }

    let mut runtime = ScriptRuntime::new(&world);
    assert_eq!(runtime.quest_count(), total);
    assert_eq!(runtime.local_map_copies(), 0);

    let initial_updates = runtime.quest_local_snapshot_updates();
    assert_eq!(initial_updates, total);

    let view = view();
    let frames = 10usize;

    for _ in 0..frames {
        runtime.update(&mut world, Seconds::new(0.1), &view);
    }

    assert_eq!(runtime.local_map_copies(), writers * frames);
    assert_eq!(
        runtime.quest_local_snapshot_updates(),
        initial_updates + writers * frames
    );
}

fn add_pending_reference_forms(
    world: &mut World,
    count: u32,
    start: u32,
    disabled: bool,
    references: &mut Vec<ScriptReference>,
) -> Vec<FormId> {
    let mut forms = Vec::new();

    for index in 0..count {
        let form = add_reference(world, start + index, Position::ZERO, disabled);
        forms.push(form);
        references.push(ScriptReference::Form { form });
    }

    forms
}

#[test]
fn many_pending_reference_actions_apply_after_the_run() {
    let mut world = World::default();
    let count = 128u32;
    let mut references = Vec::new();
    let initially_disabled =
        add_pending_reference_forms(&mut world, count, 0x2000, true, &mut references);
    let initially_enabled =
        add_pending_reference_forms(&mut world, count, 0x3000, false, &mut references);

    let mut body = Vec::new();

    for index in 0..count {
        let owner = u16::try_from(index + 1).expect("owner index");
        body.extend_from_slice(&enable_line(owner, false));
        body.extend_from_slice(&disable_line(owner, true));
        body.extend_from_slice(&enable_line(owner, false));
    }

    for index in 0..count {
        let owner = u16::try_from(index + count + 1).expect("owner index");
        body.extend_from_slice(&disable_line(owner, false));
        body.extend_from_slice(&enable_line(owner, false));
        body.extend_from_slice(&disable_line(owner, true));
    }

    let script = script_with_body(body, references);

    add_quest_script_with(&mut world, 0x1000_0100, script, 0.1);

    let mut script_runtime = ScriptRuntime::new(&world);
    script_runtime.update(&mut world, Seconds::new(0.1), &view());

    for form in initially_disabled {
        assert_eq!(script_runtime.reference_enabled_override(form), Some(true));
    }

    for form in initially_enabled {
        assert_eq!(script_runtime.reference_enabled_override(form), Some(false));
    }
}

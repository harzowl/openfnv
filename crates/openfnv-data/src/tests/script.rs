//! Script and quest decoder tests.

use openfnv_core::FormId;

use super::fields;
use crate::{DataError, DialogueInfo, DialogueTopic, Quest, Script, ScriptReference};

fn script_header() -> Vec<u8> {
    let mut data = vec![0u8; 20];
    data[0..4].copy_from_slice(&0u32.to_le_bytes());
    data[4..8].copy_from_slice(&2u32.to_le_bytes());
    data[8..12].copy_from_slice(&9u32.to_le_bytes());
    data[12..16].copy_from_slice(&7u32.to_le_bytes());
    data[16] = 1;
    data[18] = 1;

    data
}

fn local_variable(id: u32, value: f64, is_string: bool) -> Vec<u8> {
    let mut data = vec![0u8; 24];
    data[0..4].copy_from_slice(&id.to_le_bytes());
    data[8..16].copy_from_slice(&value.to_le_bytes());
    data[16] = u8::from(is_string);

    data
}

#[test]
fn decodes_script_header_bytecode_variables_and_references() {
    let header = script_header();
    let bytecode = [0x1d, 0x00, 0x00, 0x00];
    let first = local_variable(7, 1.5, false);
    let second = local_variable(9, 0.0, true);
    let form = 0x0100_0abc_u32.to_le_bytes();
    let variable = 7u32.to_le_bytes();
    let script = Script::decode(fields([
        (b"EDID", b"RainScript\0"),
        (b"SCHR", &header),
        (b"SCDA", &bytecode),
        (b"SCTX", b"scn RainScript\0"),
        (b"SLSD", &first),
        (b"SCVR", b"fTimer\0"),
        (b"SLSD", &second),
        (b"SCVR", b"label\0"),
        (b"SCRO", &form),
        (b"SCRV", &variable),
    ]))
    .expect("script");

    assert_eq!(script.editor_id.as_deref(), Some("RainScript"));
    assert_eq!(script.header.reference_count, 2);
    assert_eq!(script.header.data_size, 9);
    assert_eq!(script.header.last_variable_id, 7);
    assert!(script.header.is_quest);
    assert!(!script.header.is_magic_effect);
    assert!(script.header.is_compiled);
    assert_eq!(script.bytecode, bytecode);
    assert_eq!(script.source.as_deref(), Some("scn RainScript"));
    assert_eq!(script.variables.len(), 2);
    assert_eq!(script.variables[0].id, 7);
    assert_eq!(script.variables[0].initial_value, 1.5);
    assert_eq!(script.variables[0].name.as_deref(), Some("fTimer"));
    assert!(script.variables[1].is_string);
    assert_eq!(script.variables[1].name.as_deref(), Some("label"));
    assert_eq!(
        script.references,
        [
            ScriptReference::Form {
                form: FormId::from_raw(0x0100_0abc)
            },
            ScriptReference::Variable { variable_id: 7 },
        ]
    );
}

#[test]
fn script_requires_a_full_header() {
    let error = Script::decode(fields([(b"SCHR", &[0u8; 19])])).expect_err("header");

    assert!(matches!(error, DataError::WrongSize { expected: 20, .. }));
}

#[test]
fn script_requires_the_header_subrecord() {
    let error = Script::decode(fields([(b"EDID", b"NoHeader\0")])).expect_err("header");

    assert!(matches!(error, DataError::MissingScriptHeader));
}

#[test]
fn script_rejects_short_local_variable_payloads() {
    let header = script_header();
    let error = Script::decode(fields([
        (b"SCHR", &header),
        (b"SLSD", &[0u8; 23]),
        (b"SCVR", b"x\0"),
    ]))
    .expect_err("variable");

    assert!(matches!(error, DataError::WrongSize { expected: 24, .. }));
}

#[test]
fn decodes_quest_flags_priority_delay_and_script_link() {
    let script = 0x0100_0def_u32.to_le_bytes();
    let delay = 0.1f32.to_le_bytes();
    let data = [0x11, 0x32, 0, 0, delay[0], delay[1], delay[2], delay[3]];
    let quest = Quest::decode(fields([
        (b"EDID", b"RainQuest\0"),
        (b"FULL", b"Rain\0"),
        (b"SCRI", &script),
        (b"DATA", &data),
    ]))
    .expect("quest");

    assert_eq!(quest.editor_id.as_deref(), Some("RainQuest"));
    assert_eq!(quest.name.as_deref(), Some("Rain"));
    assert_eq!(quest.script, Some(FormId::from_raw(0x0100_0def)));
    assert!(quest.is_start_game_enabled());
    assert_eq!(quest.priority, 0x32);
    assert!((quest.script_delay - 0.1).abs() < 1e-6);
    assert_eq!(quest.flags, 0x11);
}

#[test]
fn quest_flag_without_start_bit_is_not_auto_enabled() {
    let quest = Quest::decode(fields([(b"DATA", &[0x10, 0, 0, 0, 0, 0, 0, 0])])).expect("quest");

    assert!(!quest.is_start_game_enabled());
    assert_eq!(quest.script_delay, 0.0);
}

#[test]
fn script_source_accepts_non_utf8_bytes_lossily() {
    let header = script_header();
    let script = Script::decode(fields([
        (b"SCHR", &header),
        (b"SCTX", b"scn Rain\r\n; caf\xe9\0"),
    ]))
    .expect("script");

    assert!(
        script
            .source
            .as_deref()
            .is_some_and(|text| text.contains("caf"))
    );
}

fn response_data(
    emotion_type: u32,
    emotion_value: i32,
    response_number: u8,
    sound: u32,
    flags: u8,
) -> Vec<u8> {
    let mut data = vec![0u8; 24];
    data[0..4].copy_from_slice(&emotion_type.to_le_bytes());
    data[4..8].copy_from_slice(&emotion_value.to_le_bytes());
    data[12] = response_number;
    data[16..20].copy_from_slice(&sound.to_le_bytes());
    data[20] = flags;

    data
}

#[test]
fn decodes_trdt_at_its_documented_word_offsets() {
    let data = response_data(5, 20, 2, 0x0012_3456, 1);
    let info = DialogueInfo::decode(
        Some(FormId::from_raw(0x0010_5531)),
        fields([
            (b"TRDT", &data),
            (b"NAM1", b"Spoken line\0"),
            (b"ANAM", &0x0010_4c0cu32.to_le_bytes()),
        ]),
    )
    .expect("info");

    assert_eq!(info.lines.len(), 1);

    let line = &info.lines[0];
    assert_eq!(line.text, "Spoken line");
    assert_eq!(line.emotion_type, 5);
    assert_eq!(line.emotion_value, 20);
    assert_eq!(line.response_number, 2);
    assert_eq!(line.response_flags, 1);
    assert_eq!(line.sound, Some(FormId::from_raw(0x0012_3456)));
}

#[test]
fn keeps_speaker_and_listener_idle_links_out_of_voice_sound_fields() {
    let info = DialogueInfo::decode(
        Some(FormId::from_raw(0x0010_5531)),
        fields([
            (b"TRDT", &response_data(0, 0, 1, 0, 0)),
            (b"NAM1", b"Line\0"),
            (b"SNAM", &0x0010_2001u32.to_le_bytes()),
            (b"LNAM", &0x0010_2002u32.to_le_bytes()),
        ]),
    )
    .expect("info");

    assert_eq!(info.lines[0].sound, None);
    assert_eq!(info.speaker_animation, Some(FormId::from_raw(0x0010_2001)));
    assert_eq!(info.listener_animation, Some(FormId::from_raw(0x0010_2002)));
}

#[test]
fn rejects_truncated_trdt_payloads() {
    let error = DialogueInfo::decode(
        Some(FormId::from_raw(0x0010_5531)),
        fields([(b"TRDT", &[0u8; 23])]),
    )
    .expect_err("truncated TRDT");

    assert!(matches!(
        error,
        DataError::WrongSize {
            expected: 24,
            size: 23,
            ..
        }
    ));
}

#[test]
fn decodes_dialogue_topic_data_and_info_flags_and_added_topics() {
    let topic = DialogueTopic::decode(fields([
        (b"DATA", &[3, 2, 0, 0]),
        (b"FULL", b"Top level\0"),
    ]))
    .expect("topic");

    assert_eq!(topic.topic_type, 3);
    assert_eq!(topic.flags, 0x0002);
    assert!(topic.is_top_level());
    assert!(!topic.is_remapped_rumors());

    let added = 0x0010_1234u32.to_le_bytes();
    let info = DialogueInfo::decode(
        Some(FormId::from_raw(0x0010_5531)),
        fields([(b"DATA", &[0, 0, 1, 0]), (b"NAME", &added)]),
    )
    .expect("info");

    assert!(info.is_goodbye());
    assert!(!info.is_random());
    assert_eq!(info.add_topics, [FormId::from_raw(0x0010_1234)]);
}

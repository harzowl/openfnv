//! Dialogue topic (`DIAL`), response (`INFO`) and condition (`CTDA`) records.

use super::record::Script;
use crate::bytes::{f32_value, text, u32_value};
use crate::error::{DataError, Result};
use crate::field::OwnedRecordField;
use crate::signature::{
    CTDA, DATA, EDID, FULL, LNAM, NAM1, NEXT, PNAM, QSTI, SCDA, SCHR, SCRO, SCRV, SCTX, SCVR, SLSD,
    SNAM, TCFU, TCLT, TRDT,
};
use openfnv_core::FormId;

/// One compiled condition from a `CTDA` subrecord.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DialogueCondition {
    /// Raw condition flags byte; bits 5..7 select the comparison operator.
    pub flags: u8,

    /// Comparison value when the comparison-global bit is clear.
    pub comparison: f32,

    /// Comparison global form from the same word when the global bit is set.
    pub comparison_global: Option<FormId>,

    /// Script function code (gameplay opcode number).
    pub function: u16,

    /// Primary function argument from bytes 12..16 of the payload.
    pub first_arg: u32,

    /// Secondary function argument from bytes 16..20 of the payload.
    pub second_arg: u32,

    /// Run-on target selector.
    pub run_on: u32,

    /// Run-on reference form, when non-zero.
    pub reference: Option<FormId>,
}

impl DialogueCondition {
    /// Decodes one 28-byte `CTDA` payload.
    pub fn decode(data: &[u8]) -> Result<Self> {
        if data.len() < 28 {
            return Err(DataError::wrong_size(CTDA, data.len(), 28));
        }

        let flags = data[0];
        let raw_compare = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
        let use_global = flags & 0x04 != 0;
        let function = u16::from_le_bytes([data[8], data[9]]);
        let first_arg = u32::from_le_bytes([data[12], data[13], data[14], data[15]]);
        let second_arg = u32::from_le_bytes([data[16], data[17], data[18], data[19]]);
        let run_on = u32::from_le_bytes([data[20], data[21], data[22], data[23]]);
        let raw_ref = u32::from_le_bytes([data[24], data[25], data[26], data[27]]);

        Ok(Self {
            flags,
            comparison: if use_global {
                0.0
            } else {
                f32_value(CTDA, &data[4..8])?
            },
            comparison_global: use_global.then(|| FormId::from_raw(raw_compare)),
            function,
            first_arg,
            second_arg,
            run_on,
            reference: (raw_ref != 0).then(|| FormId::from_raw(raw_ref)),
        })
    }

    /// Returns the numeric comparison operator code (bits 5..7).
    #[must_use]
    pub const fn comparison_code(self) -> u8 {
        (self.flags & 0xe0) >> 5
    }

    /// Returns whether this condition ORs with the previous result.
    #[must_use]
    pub const fn is_or(self) -> bool {
        self.flags & 0x01 != 0
    }
}

/// One spoken line inside an `INFO` response list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DialogueResponseLine {
    /// Spoken text from `NAM1`.
    pub text: String,

    /// Emotion type word from the preceding `TRDT`.
    pub emotion_type: u32,

    /// Emotion value from `TRDT`.
    pub emotion_value: i32,

    /// Response number from `TRDT`.
    pub response_number: u8,

    /// Response flags byte from `TRDT`.
    pub response_flags: u8,

    /// Voice sound form from the preceding `TRDT`.
    pub sound: Option<FormId>,
}

/// One dialogue topic (`DIAL`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogueTopic {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Display name or player prompt from `FULL`.
    pub name: Option<String>,

    /// Owning quests from `QSTI`.
    pub quests: Vec<FormId>,

    /// Topic priority from `PNAM`.
    pub priority: f32,

    /// Topic category and flags from `DATA`.
    pub topic_type: u8,

    /// Raw topic flags word.
    pub flags: u16,
}

impl DialogueTopic {
    /// Decodes a `DIAL` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut topic = Self::default();

        for crate::RecordField { signature, data } in fields {
            match signature {
                EDID => topic.editor_id = Some(text(signature, data)?),
                FULL => topic.name = Some(text(signature, data)?),
                QSTI if data.len() >= 4 => {
                    topic
                        .quests
                        .push(FormId::from_raw(u32_value(signature, data)?));
                }
                PNAM if data.len() >= 4 => topic.priority = f32_value(signature, data)?,
                DATA => {
                    topic.topic_type = data.first().copied().unwrap_or(0);

                    if data.len() >= 2 {
                        topic.flags = u16::from_le_bytes([data[0], data[1]]);
                        topic.topic_type = if data.len() >= 4 { data[3] } else { data[0] };
                    }
                }
                _ => {}
            }
        }

        Ok(topic)
    }
}

/// Response flags carried in the four-byte `INFO` `DATA` payload.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DialogueInfoData {
    /// Leading word from `DATA` bytes 0..2, retained verbatim.
    pub header: u16,

    /// Response flag word from `DATA` bytes 2..4 in little-endian order.
    pub flags: u16,
}

impl DialogueInfoData {
    /// Decodes four raw `DATA` bytes into header and flag words.
    #[must_use]
    pub const fn decode(data: &[u8]) -> Self {
        Self {
            header: u16::from_le_bytes([data[0], data[1]]),
            flags: u16::from_le_bytes([data[2], data[3]]),
        }
    }
}

/// One dialogue response (`INFO`) belonging to a topic.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DialogueInfo {
    /// Owning topic form, resolved from the enclosing `TopicChildren` group.
    pub topic: Option<FormId>,

    /// Quests this response belongs to from `QSTI`.
    pub quests: Vec<FormId>,

    /// Response flags decoded from the `DATA` payload.
    pub data: DialogueInfoData,

    /// Spoken response lines in record order.
    pub lines: Vec<DialogueResponseLine>,

    /// Display conditions from `CTDA`.
    pub conditions: Vec<DialogueCondition>,

    /// Result scripts embedded in `SCHR`/`SCDA` subrecord groups.
    pub scripts: Vec<Script>,

    /// Follow-up topics from `NEXT` and topic-choice links from `TCLT`.
    pub next_topics: Vec<FormId>,

    /// Follow-up infos from `TCFU` played after this response.
    pub follow_up_infos: Vec<FormId>,

    /// Speaker animation idle from the response `SNAM`.
    pub speaker_animation: Option<FormId>,

    /// Listener animation idle from the response `LNAM`.
    pub listener_animation: Option<FormId>,
}

/// Decoded 24-byte `TRDT` response data payload.
#[derive(Default)]
struct DialogueResponseData {
    /// Emotion type word copied from payload bytes 0..4.
    emotion_type: u32,

    /// Signed emotion value copied from payload bytes 4..8.
    emotion_value: i32,

    /// Response number byte copied from payload byte 12.
    response_number: u8,

    /// Response flags byte copied from payload byte 20.
    response_flags: u8,

    /// Raw sound form word copied from payload bytes 16..20.
    sound: u32,
}

/// Decodes the 24-byte `TRDT` response data payload.
fn decode_response_data(data: &[u8]) -> Result<DialogueResponseData> {
    if data.len() < 24 {
        return Err(DataError::wrong_size(TRDT, data.len(), 24));
    }

    Ok(DialogueResponseData {
        emotion_type: u32::from_le_bytes([data[0], data[1], data[2], data[3]]),
        emotion_value: i32::from_le_bytes([data[4], data[5], data[6], data[7]]),
        response_number: data[12],
        response_flags: data[20],
        sound: u32::from_le_bytes([data[16], data[17], data[18], data[19]]),
    })
}

#[bon::bon]
impl DialogueInfo {
    /// Decodes an `INFO` subrecord stream.
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn decode<'a>(
        #[builder(required)] topic: Option<FormId>,
        fields: impl IntoIterator<Item = crate::RecordField<'a>>,
    ) -> Result<Self> {
        let mut info = Self {
            topic,
            ..Self::default()
        };
        let mut script_fields: Vec<OwnedRecordField> = Vec::new();
        let mut completed_scripts = Vec::new();
        let mut pending_emotion: Option<DialogueResponseData> = None;

        for crate::RecordField { signature, data } in fields {
            match signature {
                QSTI if data.len() >= 4 => {
                    info.quests
                        .push(FormId::from_raw(u32_value(signature, data)?));
                }
                DATA if data.len() >= 4 => {
                    info.data = DialogueInfoData::decode(&data[..4]);
                }
                TRDT => pending_emotion = Some(decode_response_data(data)?),
                NAM1 => {
                    let text = text(NAM1, data)?;
                    let response = pending_emotion.take().unwrap_or_default();
                    info.lines.push(DialogueResponseLine {
                        text,
                        emotion_type: response.emotion_type,
                        emotion_value: response.emotion_value,
                        response_number: response.response_number,
                        response_flags: response.response_flags,
                        sound: (response.sound != 0).then(|| FormId::from_raw(response.sound)),
                    });
                }
                SNAM if data.len() >= 4 => {
                    let raw = u32_value(SNAM, data)?;
                    info.speaker_animation = (raw != 0).then(|| FormId::from_raw(raw));
                }
                LNAM if data.len() >= 4 => {
                    let raw = u32_value(LNAM, data)?;
                    info.listener_animation = (raw != 0).then(|| FormId::from_raw(raw));
                }
                NEXT | TCLT if data.len() >= 4 => {
                    let raw = u32_value(signature, data)?;

                    if raw != 0 {
                        info.next_topics.push(FormId::from_raw(raw));
                    }
                }
                TCFU if data.len() >= 4 => {
                    let raw = u32_value(TCFU, data)?;

                    if raw != 0 {
                        info.follow_up_infos.push(FormId::from_raw(raw));
                    }
                }
                CTDA => info.conditions.push(DialogueCondition::decode(data)?),
                SCHR => {
                    if script_fields.iter().any(|field| field.signature == SCDA) {
                        completed_scripts.push(std::mem::take(&mut script_fields));
                    }

                    script_fields.push(OwnedRecordField::new(crate::RecordField::new(
                        signature, data,
                    )));
                }
                SCDA | SCTX | SLSD | SCVR | SCRO | SCRV => {
                    script_fields.push(OwnedRecordField::new(crate::RecordField::new(
                        signature, data,
                    )));
                }
                _ => {}
            }
        }

        if script_fields.iter().any(|field| field.signature == SCDA) {
            completed_scripts.push(script_fields);
        }

        for fields in completed_scripts {
            info.scripts.push(Script::decode(
                fields.iter().map(OwnedRecordField::as_field),
            )?);
        }

        Ok(info)
    }

    /// Returns whether the response is marked say-once.
    #[must_use]
    pub const fn is_say_once(&self) -> bool {
        self.data.flags & 0x0004 != 0
    }

    /// Returns whether the response lists random lines.
    #[must_use]
    pub const fn is_random(&self) -> bool {
        self.data.flags & 0x0200 != 0
    }

    /// Returns whether the response is a goodbye line.
    #[must_use]
    pub const fn is_goodbye(&self) -> bool {
        self.data.flags & 0x0100 != 0
    }

    /// Returns the first spoken line text, or an empty string.
    #[must_use]
    pub fn text(&self) -> &str {
        self.lines.first().map_or("", |line| line.text.as_str())
    }

    /// Returns the speaker condition base form when present.
    #[must_use]
    pub fn speaker_condition(&self) -> Option<FormId> {
        self.conditions
            .iter()
            .find(|condition| condition.function == 0x0048)
            .map(|condition| FormId::from_raw(condition.first_arg))
    }
}

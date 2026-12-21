//! Message box (`MESG`) records.

use crate::bytes::text;
use crate::error::Result;
use crate::signature::{DESC, DNAM, EDID, FULL, INAM, ITXT, TNAM};
use openfnv_core::FormId;

/// One message box (`MESG`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Message {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Box title from `FULL`.
    pub title: Option<String>,

    /// Body text from `DESC`.
    pub body: Option<String>,

    /// Button captions from `ITXT`.
    pub buttons: Vec<String>,

    /// Message icon form from `INAM`.
    pub icon: Option<FormId>,

    /// Raw `DNAM` flags word.
    pub flags: u32,

    /// Raw `TNAM` type word.
    pub kind: u32,
}

impl Message {
    /// Decodes a `MESG` subrecord stream.
    pub fn decode<'a>(fields: impl IntoIterator<Item = crate::RecordField<'a>>) -> Result<Self> {
        let mut message = Self::default();
        let mut full = None;
        let mut body = None;

        for crate::RecordField {
            signature: tag,
            data,
        } in fields
        {
            match tag {
                EDID => message.editor_id = Some(text(tag, data)?),
                FULL => full = Some(text(tag, data)?),
                DESC => body = Some(text(tag, data)?),
                ITXT => message.buttons.push(text(tag, data)?),
                INAM if data.len() >= 4 => {
                    let raw = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
                    message.icon = (raw != 0).then(|| FormId::from_raw(raw));
                }
                DNAM => {
                    message.flags = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
                }
                TNAM if data.len() >= 4 => {
                    message.kind = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
                }
                _ => {}
            }
        }

        message.title = full;
        message.body = body;

        Ok(message)
    }

    /// Returns the resolved title, falling back to the editor ID.
    #[must_use]
    pub fn title_text(&self) -> &str {
        self.title
            .as_deref()
            .or(self.editor_id.as_deref())
            .unwrap_or("")
    }
}

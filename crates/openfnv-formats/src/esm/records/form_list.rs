//! `FLST` form-ID lists.

use super::super::error::Result as FormatResult;
use super::super::signature::Signature;
use super::parse::RecordData;
use crate::FormId;

/// An `FLST` form-ID list.
#[derive(Debug, Clone, PartialEq)]
pub struct FormList {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The editor identifier.
    pub editor_id: Option<super::super::game_string::GameString>,

    /// Referenced forms in order.
    pub items: Vec<FormId>,
}

impl RecordData<'_> {
    /// Parses an `FLST` record.
    pub(super) fn form_list(self) -> FormatResult<FormList> {
        Ok(FormList {
            form_id: self.form_id,
            editor_id: self.fields.string(Signature::EDID),
            items: self
                .fields
                .all(Signature::LNAM)
                .filter_map(|field| field.form_id().ok())
                .collect(),
        })
    }
}

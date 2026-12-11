//! `CONT` container bases and their item lists.

use crate::FormId;

use super::super::{error::Result, game_string::GameString, signature::Signature};
use super::parse::RecordData;
use super::types::ObjectBounds;

/// One item stack stored in a container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContainerItem {
    /// The item base FormID.
    pub item: FormId,

    /// The stack count.
    pub count: i32,
}

/// A `CONT` container base.
#[derive(Debug, Clone, PartialEq)]
pub struct Container {
    /// The file-local FormID.
    pub form_id: FormId,

    /// The editor identifier.
    pub editor_id: Option<GameString>,

    /// The display name from `FULL`.
    pub full_name: Option<GameString>,

    /// The model path from `MODL`.
    pub model: Option<GameString>,

    /// The `OBND` object bounds.
    pub object_bounds: Option<ObjectBounds>,

    /// The base item list from `CNTO`.
    pub items: Vec<ContainerItem>,
}

impl<'a> RecordData<'a> {
    /// Parses a `CONT` record.
    pub(super) fn container(self) -> Result<Container> {
        let mut items = Vec::new();

        for field in self.fields.all(Signature::CNTO) {
            for entry in field.data.chunks_exact(8) {
                let count = i32::from_le_bytes(entry[4..8].try_into().expect("four bytes"));

                if count > 0 {
                    items.push(ContainerItem {
                        item: FormId::from_raw(u32::from_le_bytes(
                            entry[0..4].try_into().expect("four bytes"),
                        )),
                        count,
                    });
                }
            }
        }

        Ok(Container {
            form_id: self.form_id,
            editor_id: self.editor_id(),
            full_name: self.fields.string(Signature::FULL),
            model: self.fields.string(Signature::MODL),
            object_bounds: self.object_bounds(Signature::OBND)?,
            items,
        })
    }
}

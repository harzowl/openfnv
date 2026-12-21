//! Group headers, kinds and labels in the plugin tree.

use crate::error::{EsmError, Result};
use crate::record::signature::Signature;
use openfnv_core::FormId;

/// A group type from the 24-byte group header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GroupKind {
    /// Raw type `0`; the label is a record signature.
    TopLevel,

    /// Raw type `1`; the label is a `WRLD` FormID.
    WorldChildren,

    /// Raw type `2`; the label is the block number.
    InteriorCellBlock,

    /// Raw type `3`; the label is the sub-block number.
    InteriorSubBlock,

    /// Raw type `4`; the label is a signed grid coordinate pair.
    ExteriorCellBlock,

    /// Raw type `5`; the label is a signed grid coordinate pair.
    ExteriorSubBlock,

    /// Raw type `6`; the label is a `CELL` FormID.
    CellChildren,

    /// Raw type `7`; the label is a `DIAL` FormID.
    TopicChildren,

    /// Raw type `8`; the label is a `CELL` FormID.
    CellPersistentChildren,

    /// Raw type `9`; the label is a `CELL` FormID.
    CellTemporaryChildren,

    /// Raw type `10`; the label is a `CELL` FormID.
    CellVisibleDistantChildren,
}

impl GroupKind {
    /// Converts the raw group type, rejecting values outside the documented set.
    pub(crate) fn from_raw(raw: i32, offset: usize) -> Result<Self> {
        match raw {
            0 => Ok(Self::TopLevel),
            1 => Ok(Self::WorldChildren),
            2 => Ok(Self::InteriorCellBlock),
            3 => Ok(Self::InteriorSubBlock),
            4 => Ok(Self::ExteriorCellBlock),
            5 => Ok(Self::ExteriorSubBlock),
            6 => Ok(Self::CellChildren),
            7 => Ok(Self::TopicChildren),
            8 => Ok(Self::CellPersistentChildren),
            9 => Ok(Self::CellTemporaryChildren),
            10 => Ok(Self::CellVisibleDistantChildren),
            kind => Err(EsmError::UnknownGroupType { offset, kind }),
        }
    }
}

/// The label of a group, interpreted through its [`GroupKind`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GroupLabel {
    /// A four-character record signature, used by top-level groups.
    Signature {
        /// Record type carried by a top-level group.
        ///
        /// The signature also selects how the group's children are parsed.
        signature: Signature,
    },

    /// A FormID, used by world, cell and topic child groups.
    FormId {
        /// The parent record's file-local FormID.
        form_id: FormId,
    },

    /// An exterior cell block or sub-block coordinate pair.
    Grid {
        /// Signed coordinate from the high 16 bits of the label.
        x: i32,

        /// Signed coordinate from the low 16 bits of the label.
        y: i32,
    },

    /// An interior cell block number.
    InteriorBlock {
        /// Signed view of the raw label word.
        index: i32,
    },

    /// An interior cell sub-block number.
    InteriorSubBlock {
        /// Signed view of the raw label word.
        index: i32,
    },
}

impl GroupLabel {
    /// Reads a label using the layout required by its group kind.
    pub(crate) fn parse(kind: GroupKind, raw: u32) -> Self {
        match kind {
            GroupKind::TopLevel => {
                let bytes = raw.to_le_bytes();

                Self::Signature {
                    signature: Signature::new(bytes[0], bytes[1], bytes[2], bytes[3]),
                }
            }
            GroupKind::WorldChildren
            | GroupKind::CellChildren
            | GroupKind::TopicChildren
            | GroupKind::CellPersistentChildren
            | GroupKind::CellTemporaryChildren
            | GroupKind::CellVisibleDistantChildren => Self::FormId {
                form_id: FormId::from_raw(raw),
            },
            GroupKind::ExteriorCellBlock | GroupKind::ExteriorSubBlock => Self::grid(raw),
            GroupKind::InteriorCellBlock => Self::InteriorBlock { index: raw as i32 },
            GroupKind::InteriorSubBlock => Self::InteriorSubBlock { index: raw as i32 },
        }
    }

    /// Unpacks the exterior cell coordinate label.
    ///
    /// The label is two signed 16-bit grid coordinates: X in the high half and
    /// Y in the low half. Retail exterior blocks use both halves, so a
    /// byte-sized reading loses the sign and the upper coordinate.
    fn grid(raw: u32) -> Self {
        let bytes = raw.to_le_bytes();
        let y = i32::from(i16::from_le_bytes([bytes[0], bytes[1]]));
        let x = i32::from(i16::from_le_bytes([bytes[2], bytes[3]]));

        Self::Grid { x, y }
    }
}

/// Position, size and nesting depth of one group header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupLocation {
    /// Byte offset of the group header.
    pub offset: usize,

    /// Size of the group including its header.
    pub size: u32,

    /// Nesting depth, with top-level groups at zero.
    pub depth: usize,
}

/// A group in the plugin index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Group {
    /// Group type at header offset `0x0c`, decoded from the raw type word.
    pub kind: GroupKind,

    /// The label bytes decoded according to `kind`.
    pub label: GroupLabel,

    /// Header offset, size and nesting depth.
    pub location: GroupLocation,

    /// Index of the parent group, or `None` for a top-level group.
    pub parent: Option<usize>,
}

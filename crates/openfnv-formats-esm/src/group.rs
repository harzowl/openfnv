//! Group headers, kinds and labels in the plugin tree.

use crate::error::{EsmError, Result};
use crate::form_id::FormId;
use crate::signature::Signature;

/// A group type from the 24-byte group header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GroupKind {
    /// A top-level group; the label is a record signature.
    TopLevel,

    /// Children of a worldspace; the label is a `WRLD` FormID.
    WorldChildren,

    /// An interior cell block.
    InteriorCellBlock,

    /// An interior cell sub-block.
    InteriorSubBlock,

    /// An exterior cell block.
    ExteriorCellBlock,

    /// An exterior cell sub-block.
    ExteriorSubBlock,

    /// The container for one cell's children.
    CellChildren,

    /// Children of a dialogue topic.
    TopicChildren,

    /// A cell's persistent children.
    CellPersistentChildren,

    /// A cell's temporary children.
    CellTemporaryChildren,

    /// A cell's visible-distant children.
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
        /// The record type the group holds.
        signature: Signature,
    },

    /// A FormID, used by world, cell and topic child groups.
    FormId {
        /// The parent record's file-local FormID.
        form_id: FormId,
    },

    /// An exterior cell block or sub-block coordinate pair.
    Grid {
        /// The X coordinate.
        x: i32,

        /// The Y coordinate.
        y: i32,
    },

    /// An interior cell block number.
    InteriorBlock {
        /// The block number.
        index: i32,
    },

    /// An interior cell sub-block number.
    InteriorSubBlock {
        /// The sub-block number.
        index: i32,
    },
}

impl GroupLabel {
    /// Reads a label using the layout required by its group kind.
    pub(crate) fn parse(kind: GroupKind, raw: u32) -> Self {
        match kind {
            GroupKind::TopLevel => Self::Signature {
                signature: Signature::new(raw.to_le_bytes()),
            },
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

/// A group in the plugin index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Group {
    /// The group type.
    pub kind: GroupKind,

    /// The typed label.
    pub label: GroupLabel,

    /// Byte offset of the group header.
    pub offset: usize,

    /// Size of the group including its header.
    pub size: u32,

    /// Nesting depth, with top-level groups at zero.
    pub depth: usize,

    /// Index of the parent group, or `None` for a top-level group.
    pub parent: Option<usize>,
}

//! Typed groups in the plugin tree.

use crate::FormId;

use super::error::{FormatError, Result};
use super::signature::Signature;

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
    /// Top-level type group.
    const TOP_LEVEL: i32 = 0;

    /// World children group.
    const WORLD_CHILDREN: i32 = 1;

    /// Interior cell block group.
    const INTERIOR_CELL_BLOCK: i32 = 2;

    /// Interior cell sub-block group.
    const INTERIOR_SUB_BLOCK: i32 = 3;

    /// Exterior cell block group.
    const EXTERIOR_CELL_BLOCK: i32 = 4;

    /// Exterior cell sub-block group.
    const EXTERIOR_SUB_BLOCK: i32 = 5;

    /// Cell children container.
    const CELL_CHILDREN: i32 = 6;

    /// Topic children group.
    const TOPIC_CHILDREN: i32 = 7;

    /// Cell persistent children group.
    const CELL_PERSISTENT_CHILDREN: i32 = 8;

    /// Cell temporary children group.
    const CELL_TEMPORARY_CHILDREN: i32 = 9;

    /// Cell visible-distant children group.
    const CELL_VISIBLE_DISTANT_CHILDREN: i32 = 10;

    /// Converts the raw group type, rejecting values outside the documented set.
    pub(crate) fn from_raw(raw: i32, offset: usize) -> Result<Self> {
        match raw {
            Self::TOP_LEVEL => Ok(Self::TopLevel),
            Self::WORLD_CHILDREN => Ok(Self::WorldChildren),
            Self::INTERIOR_CELL_BLOCK => Ok(Self::InteriorCellBlock),
            Self::INTERIOR_SUB_BLOCK => Ok(Self::InteriorSubBlock),
            Self::EXTERIOR_CELL_BLOCK => Ok(Self::ExteriorCellBlock),
            Self::EXTERIOR_SUB_BLOCK => Ok(Self::ExteriorSubBlock),
            Self::CELL_CHILDREN => Ok(Self::CellChildren),
            Self::TOPIC_CHILDREN => Ok(Self::TopicChildren),
            Self::CELL_PERSISTENT_CHILDREN => Ok(Self::CellPersistentChildren),
            Self::CELL_TEMPORARY_CHILDREN => Ok(Self::CellTemporaryChildren),
            Self::CELL_VISIBLE_DISTANT_CHILDREN => Ok(Self::CellVisibleDistantChildren),
            kind => Err(FormatError::UnknownGroupType { offset, kind }),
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

    /// A FormID, used by world, cell, and topic child groups.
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
                signature: Signature::from_raw(raw),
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
    /// The label is two signed bytes ordered Y then X, with the upper two
    /// bytes unused. Public sources describe the pair as `int16` values but
    /// agree that the low bytes carry the coordinates; cell traversal should
    /// prefer a cell's `XCLC` over this label.
    fn grid(raw: u32) -> Self {
        let bytes = raw.to_le_bytes();
        let y = i32::from(bytes[0] as i8);
        let x = i32::from(bytes[1] as i8);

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

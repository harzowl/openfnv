//! Record and subrecord signatures used by the typed layer.

use openfnv_formats_esm::Signature;

/// A record type the typed layer can decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecordKind {
    /// A static object.
    Static,

    /// A worldspace.
    Worldspace,

    /// A cell.
    Cell,

    /// A placed reference.
    Reference,

    /// A record type the typed layer does not decode yet.
    Other,
}

impl RecordKind {
    /// Returns the record kind for a signature.
    #[must_use]
    pub fn from_signature(signature: Signature) -> Option<Self> {
        match signature {
            STAT => Some(Self::Static),
            WRLD => Some(Self::Worldspace),
            CELL => Some(Self::Cell),
            REFR => Some(Self::Reference),
            _ => None,
        }
    }

    /// Returns the record signature, or `None` for another record type.
    #[must_use]
    pub const fn signature(self) -> Option<Signature> {
        match self {
            Self::Static => Some(STAT),
            Self::Worldspace => Some(WRLD),
            Self::Cell => Some(CELL),
            Self::Reference => Some(REFR),
            Self::Other => None,
        }
    }
}

/// The `STAT` record signature.
const STAT: Signature = Signature::new(*b"STAT");

/// The `WRLD` record signature.
const WRLD: Signature = Signature::new(*b"WRLD");

/// The `CELL` record signature.
const CELL: Signature = Signature::new(*b"CELL");

/// The `REFR` record signature.
const REFR: Signature = Signature::new(*b"REFR");

/// The editor-ID subrecord.
pub(crate) const EDID: Signature = Signature::new(*b"EDID");

/// The display-name subrecord.
pub(crate) const FULL: Signature = Signature::new(*b"FULL");

/// The record-specific data subrecord.
pub(crate) const DATA: Signature = Signature::new(*b"DATA");

/// The exterior cell grid subrecord.
pub(crate) const XCLC: Signature = Signature::new(*b"XCLC");

/// The reference base-form subrecord.
pub(crate) const NAME: Signature = Signature::new(*b"NAME");

/// The reference scale subrecord.
pub(crate) const XSCL: Signature = Signature::new(*b"XSCL");

/// The static model-path subrecord.
pub(crate) const MODL: Signature = Signature::new(*b"MODL");

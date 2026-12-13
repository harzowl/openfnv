//! Record and subrecord signatures used by the typed layer.

use openfnv_formats_esm::Signature;

/// A record type the typed layer can decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecordKind {
    /// A static object.
    Static,

    /// A static collection: parts and their placements.
    StaticCollection,

    /// A load door.
    Door,

    /// A weather record.
    Weather,

    /// A climate record.
    Climate,

    /// A game global.
    Global,

    /// A worldspace.
    Worldspace,

    /// A cell.
    Cell,

    /// A placed reference.
    Reference,

    /// A cell's landscape.
    Landscape,

    /// A landscape texture.
    LandTexture,

    /// A texture set.
    TextureSet,

    /// A record type the typed layer does not decode yet.
    Other,
}

impl RecordKind {
    /// Returns the record kind for a signature.
    #[must_use]
    pub fn from_signature(signature: Signature) -> Option<Self> {
        match signature {
            STAT | MSTT => Some(Self::Static),
            SCOL => Some(Self::StaticCollection),
            DOOR => Some(Self::Door),
            WTHR => Some(Self::Weather),
            CLMT => Some(Self::Climate),
            GLOB => Some(Self::Global),
            WRLD => Some(Self::Worldspace),
            CELL => Some(Self::Cell),
            REFR => Some(Self::Reference),
            LAND => Some(Self::Landscape),
            LTEX => Some(Self::LandTexture),
            TXST => Some(Self::TextureSet),
            _ => None,
        }
    }

    /// Returns the record signature, or `None` for another record type.
    #[must_use]
    pub const fn signature(self) -> Option<Signature> {
        match self {
            Self::Static => Some(STAT),
            Self::StaticCollection => Some(SCOL),
            Self::Door => Some(DOOR),
            Self::Weather => Some(WTHR),
            Self::Climate => Some(CLMT),
            Self::Global => Some(GLOB),
            Self::Worldspace => Some(WRLD),
            Self::Cell => Some(CELL),
            Self::Reference => Some(REFR),
            Self::Landscape => Some(LAND),
            Self::LandTexture => Some(LTEX),
            Self::TextureSet => Some(TXST),
            Self::Other => None,
        }
    }
}

/// The `STAT` record signature.
const STAT: Signature = Signature::new(*b"STAT");

/// The static-collection record signature.
const SCOL: Signature = Signature::new(*b"SCOL");

/// The movable-static record signature.
const MSTT: Signature = Signature::new(*b"MSTT");

/// The door record signature.
const DOOR: Signature = Signature::new(*b"DOOR");

/// The `WRLD` record signature.
const WRLD: Signature = Signature::new(*b"WRLD");

/// The weather record signature.
const WTHR: Signature = Signature::new(*b"WTHR");

/// The climate record signature.
const CLMT: Signature = Signature::new(*b"CLMT");

/// The game-global record signature.
const GLOB: Signature = Signature::new(*b"GLOB");

/// The `CELL` record signature.
const CELL: Signature = Signature::new(*b"CELL");

/// The `LAND` record signature.
const LAND: Signature = Signature::new(*b"LAND");

/// The `LTEX` record signature.
const LTEX: Signature = Signature::new(*b"LTEX");

/// The `TXST` record signature.
const TXST: Signature = Signature::new(*b"TXST");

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

/// The static-collection part base-form subrecord.
pub(crate) const ONAM: Signature = Signature::new(*b"ONAM");

/// The weather colour group subrecord.
pub(crate) const NAM0: Signature = Signature::new(*b"NAM0");

/// The climate weather-list subrecord.
pub(crate) const WLST: Signature = Signature::new(*b"WLST");

/// The worldspace climate subrecord.
pub(crate) const CNAM: Signature = Signature::new(*b"CNAM");

/// The reference teleport-link subrecord.
pub(crate) const XTEL: Signature = Signature::new(*b"XTEL");

/// The interior cell lighting subrecord.
pub(crate) const XCLL: Signature = Signature::new(*b"XCLL");

/// The game-global value subrecord.
pub(crate) const FLTV: Signature = Signature::new(*b"FLTV");

/// The landscape height field.
pub(crate) const VHGT: Signature = Signature::new(*b"VHGT");

/// The landscape vertex normals.
pub(crate) const VNML: Signature = Signature::new(*b"VNML");

/// The landscape vertex colours.
pub(crate) const VCLR: Signature = Signature::new(*b"VCLR");

/// A landscape base texture.
pub(crate) const BTXT: Signature = Signature::new(*b"BTXT");

/// A landscape alpha texture.
pub(crate) const ATXT: Signature = Signature::new(*b"ATXT");

/// Sparse landscape texture weights.
pub(crate) const VTXT: Signature = Signature::new(*b"VTXT");

/// A landscape texture's texture set.
pub(crate) const TNAM: Signature = Signature::new(*b"TNAM");

/// A texture set's diffuse path.
pub(crate) const TX00: Signature = Signature::new(*b"TX00");

/// A texture set's normal path.
pub(crate) const TX01: Signature = Signature::new(*b"TX01");

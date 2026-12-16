//! Record and subrecord signatures used by the typed layer.

use openfnv_formats_esm::Signature;

/// A record type the typed layer can decode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RecordKind {
    /// `STAT` or `MSTT`; both use the static model component.
    Static,

    /// `SCOL`: parts and their placements.
    StaticCollection,

    /// `DOOR`; shares the static model component.
    Door,

    /// `ACTI`; activates an object and uses the static model component.
    Activator,

    /// `WTHR`; supplies the colour tables used by the world.
    Weather,

    /// `CLMT`; supplies the weather rotation list.
    Climate,

    /// `REGN`; map regions and their weather areas.
    Region,

    /// `GLOB`; a named scalar that other records can reference.
    Global,

    /// `GMST`; engine defaults and named game settings.
    GameSetting,

    /// `IMAD`; full-screen colour parameters attached to weather slots.
    ImageSpaceModifier,

    /// `IMGS`; the base cinematic image-space parameters for a cell or worldspace.
    ImageSpace,

    /// `WRLD`; the space that exterior cells belong to.
    Worldspace,

    /// `CELL`; an interior or exterior space.
    Cell,

    /// `REFR`; an object placed in a cell.
    Reference,

    /// `LAND`; terrain heights, normals and layers.
    Landscape,

    /// `LTEX`; links a terrain layer to a texture set.
    LandTexture,

    /// `TXST`; diffuse and normal texture paths.
    TextureSet,

    /// `SCPT`; compiled ObScript source, bytecode and variable tables.
    Script,

    /// `QUST`; quest flags, delay and attached script.
    Quest,

    /// A record type the typed layer does not decode yet.
    Other,
}

impl RecordKind {
    /// `None` for records the typed layer does not decode yet.
    #[must_use]
    pub fn from_signature(signature: Signature) -> Option<Self> {
        match signature {
            STAT | MSTT => Some(Self::Static),
            SCOL => Some(Self::StaticCollection),
            DOOR => Some(Self::Door),
            ACTI => Some(Self::Activator),
            WTHR => Some(Self::Weather),
            CLMT => Some(Self::Climate),
            REGN => Some(Self::Region),
            GLOB => Some(Self::Global),
            GMST => Some(Self::GameSetting),
            IMAD => Some(Self::ImageSpaceModifier),
            IMGS => Some(Self::ImageSpace),
            WRLD => Some(Self::Worldspace),
            CELL => Some(Self::Cell),
            REFR => Some(Self::Reference),
            LAND => Some(Self::Landscape),
            LTEX => Some(Self::LandTexture),
            TXST => Some(Self::TextureSet),
            SCPT => Some(Self::Script),
            QUST => Some(Self::Quest),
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
            Self::Activator => Some(ACTI),
            Self::Weather => Some(WTHR),
            Self::Climate => Some(CLMT),
            Self::Region => Some(REGN),
            Self::Global => Some(GLOB),
            Self::GameSetting => Some(GMST),
            Self::ImageSpaceModifier => Some(IMAD),
            Self::ImageSpace => Some(IMGS),
            Self::Worldspace => Some(WRLD),
            Self::Cell => Some(CELL),
            Self::Reference => Some(REFR),
            Self::Landscape => Some(LAND),
            Self::LandTexture => Some(LTEX),
            Self::TextureSet => Some(TXST),
            Self::Script => Some(SCPT),
            Self::Quest => Some(QUST),
            Self::Other => None,
        }
    }
}

/// Signature used to match `STAT` records.
const STAT: Signature = Signature::new(*b"STAT");

/// The static-collection record signature.
const SCOL: Signature = Signature::new(*b"SCOL");

/// The movable-static record signature.
const MSTT: Signature = Signature::new(*b"MSTT");

/// The activator record signature.
const ACTI: Signature = Signature::new(*b"ACTI");

/// The script record signature.
const SCPT: Signature = Signature::new(*b"SCPT");

/// The quest record signature.
const QUST: Signature = Signature::new(*b"QUST");

/// Signature used to match `DOOR` records.
const DOOR: Signature = Signature::new(*b"DOOR");

/// Signature used to match `WRLD` records.
const WRLD: Signature = Signature::new(*b"WRLD");

/// The weather record signature.
const WTHR: Signature = Signature::new(*b"WTHR");

/// The climate record signature.
const CLMT: Signature = Signature::new(*b"CLMT");

/// The region record signature.
const REGN: Signature = Signature::new(*b"REGN");

/// The game-global record signature.
const GLOB: Signature = Signature::new(*b"GLOB");

/// The game-setting record signature.
const GMST: Signature = Signature::new(*b"GMST");

/// The image-space modifier record signature.
const IMAD: Signature = Signature::new(*b"IMAD");

/// The image-space record signature.
const IMGS: Signature = Signature::new(*b"IMGS");

/// Signature used to match `CELL` records.
const CELL: Signature = Signature::new(*b"CELL");

/// Signature used to match `LAND` records.
const LAND: Signature = Signature::new(*b"LAND");

/// Signature used to match `LTEX` records.
const LTEX: Signature = Signature::new(*b"LTEX");

/// Signature used to match `TXST` records.
const TXST: Signature = Signature::new(*b"TXST");

/// Signature used to match `REFR` records.
const REFR: Signature = Signature::new(*b"REFR");

/// The editor-ID subrecord.
pub(crate) const EDID: Signature = Signature::new(*b"EDID");

/// The display-name subrecord.
pub(crate) const FULL: Signature = Signature::new(*b"FULL");

/// The record-specific data subrecord.
pub(crate) const DATA: Signature = Signature::new(*b"DATA");

/// The region or worldspace parent-worldspace subrecord.
pub(crate) const WNAM: Signature = Signature::new(*b"WNAM");

/// A region polygon header carrying the edge falloff.
pub(crate) const RPLI: Signature = Signature::new(*b"RPLI");

/// A region polygon's point list.
pub(crate) const RPLD: Signature = Signature::new(*b"RPLD");

/// Region data entry header.
pub(crate) const RDAT: Signature = Signature::new(*b"RDAT");

/// Region weather list.
pub(crate) const RDWT: Signature = Signature::new(*b"RDWT");

/// Legacy weather image-space modifier slot for the day slot.
pub(crate) const MNAM: Signature = Signature::new(*b"MNAM");

/// Fade colour keys in an image-space modifier.
pub(crate) const NAM3: Signature = Signature::new(*b"NAM3");

/// The exterior cell grid subrecord.
pub(crate) const XCLC: Signature = Signature::new(*b"XCLC");

/// The exterior cell region list.
pub(crate) const XCLR: Signature = Signature::new(*b"XCLR");

/// The interior cell climate form link.
pub(crate) const XCCM: Signature = Signature::new(*b"XCCM");

/// The cell image-space form link.
pub(crate) const XCIM: Signature = Signature::new(*b"XCIM");

/// The cell water-height subrecord.
pub(crate) const XCLW: Signature = Signature::new(*b"XCLW");

/// The worldspace image-space form link.
pub(crate) const INAM: Signature = Signature::new(*b"INAM");

/// The reference base-form subrecord.
pub(crate) const NAME: Signature = Signature::new(*b"NAME");

/// The reference scale subrecord.
pub(crate) const XSCL: Signature = Signature::new(*b"XSCL");

/// A model-path subrecord, used by statics and the climate night-sky model.
pub(crate) const MODL: Signature = Signature::new(*b"MODL");

/// A subrecord whose meaning depends on the record: a static-collection part
/// base form or a weather cloud-speed table.
pub(crate) const ONAM: Signature = Signature::new(*b"ONAM");

/// The weather colour group subrecord.
pub(crate) const NAM0: Signature = Signature::new(*b"NAM0");

/// The worldspace default land and water height pair.
pub(crate) const NAMD: Signature = Signature::new(*b"NAMD");

/// A weather sound entry.
pub(crate) const SNAM: Signature = Signature::new(*b"SNAM");

/// The climate weather-list subrecord.
pub(crate) const WLST: Signature = Signature::new(*b"WLST");

/// A subrecord whose meaning depends on the record: a worldspace climate or a
/// weather cloud-layer texture.
pub(crate) const CNAM: Signature = Signature::new(*b"CNAM");

/// A weather cloud-layer texture.
pub(crate) const ANAM: Signature = Signature::new(*b"ANAM");

/// A weather cloud-layer texture.
pub(crate) const BNAM: Signature = Signature::new(*b"BNAM");

/// A weather cloud-layer texture.
pub(crate) const DNAM: Signature = Signature::new(*b"DNAM");

/// A climate sun texture or weather fog-distance table.
pub(crate) const FNAM: Signature = Signature::new(*b"FNAM");

/// A climate sun texture.
pub(crate) const GNAM: Signature = Signature::new(*b"GNAM");

/// A weather cloud-layer count.
pub(crate) const LNAM: Signature = Signature::new(*b"LNAM");

/// A weather cloud-layer colour table.
pub(crate) const PNAM: Signature = Signature::new(*b"PNAM");

/// The weather HDR parameter table.
pub(crate) const HNAM: Signature = Signature::new(*b"HNAM");

/// The reference enable-state parent subrecord.
pub(crate) const XESP: Signature = Signature::new(*b"XESP");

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

/// The compiled script bytecode subrecord.
pub(crate) const SCDA: Signature = Signature::new(*b"SCDA");

/// The script source text subrecord.
pub(crate) const SCTX: Signature = Signature::new(*b"SCTX");

/// A script header subrecord.
pub(crate) const SCHR: Signature = Signature::new(*b"SCHR");

/// A script local variable header subrecord.
pub(crate) const SLSD: Signature = Signature::new(*b"SLSD");

/// A script local variable name subrecord.
pub(crate) const SCVR: Signature = Signature::new(*b"SCVR");

/// A script referenced-object form subrecord.
pub(crate) const SCRO: Signature = Signature::new(*b"SCRO");

/// A script referenced-object local-variable subrecord.
pub(crate) const SCRV: Signature = Signature::new(*b"SCRV");

/// The quest script submission-link subrecord.
pub(crate) const SCRI: Signature = Signature::new(*b"SCRI");

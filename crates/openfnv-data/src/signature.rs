//! Record and subrecord signatures used by the typed layer.

use openfnv_formats_esm::Signature;

/// Declares the record-kind enum and its signature mapping from one variant list.
macro_rules! record_kinds {
    (
        $(
            $(#[$meta:meta])*
            $variant:ident => [$($signature:ident),* $(,)?],
        )*
    ) => {
        /// A record type the typed layer can decode.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum RecordKind {
            $(
                $(#[$meta])*
                $variant,
            )*
        }

        impl RecordKind {
            /// `None` for records the typed layer does not decode yet.
            #[must_use]
            pub fn from_signature(signature: Signature) -> Option<Self> {
                match signature {
                    $(
                        $($signature => Some(Self::$variant),)*
                    )*
                    _ => None,
                }
            }

            /// Returns the record signature, or `None` for another record type.
            #[must_use]
            pub const fn signature(self) -> Option<Signature> {
                match self {
                    $(
                        Self::$variant => record_kinds!(@first [$($signature),*]),
                    )*
                }
            }
        }
    };
    (@first [$first:ident $(, $rest:ident)*]) => {
        Some($first)
    };
    (@first []) => {
        None
    };
}

mod script;

pub(crate) use script::*;

record_kinds! {
    /// `STAT` or `MSTT`; both use the static model component.
    Static => [STAT, MSTT],

    /// `SCOL`: parts and their placements.
    StaticCollection => [SCOL],

    /// `DOOR`; shares the static model component.
    Door => [DOOR],

    /// `ACTI`; activates an object and uses the static model component.
    Activator => [ACTI],

    /// `WATR`; water type records used by remapping commands.
    Water => [WATR],

    /// `WTHR`; supplies the colour tables used by the world.
    Weather => [WTHR],

    /// `CLMT`; supplies the weather rotation list.
    Climate => [CLMT],

    /// `REGN`; map regions and their weather areas.
    Region => [REGN],

    /// `GLOB`; a named scalar that other records can reference.
    Global => [GLOB],

    /// `FLST`; ordered form lists used by inventory commands.
    FormList => [FLST],

    /// `LVLI`; leveled item selection lists.
    LeveledItem => [LVLI],

    /// `ARMA`; armor addon display names for biped model lists.
    ArmorAddon => [ARMA],

    /// `NPC_` or `CREA`; actor base configuration including barter gold.
    ActorBase => [NPC_, CREA],

    /// `FACT`; faction names, flags, reactions and ranks.
    Faction => [FACT],

    /// `RACE`; race names, playable flags and default voices.
    Race => [RACE],

    /// `HAIR`; selectable hair styles and their models.
    Hair => [HAIR],

    /// `EYES`; selectable eye colours and their textures.
    Eyes => [EYES],

    /// `CLAS`; class tag skills, attributes and service flags.
    Class => [CLAS],

    /// `PERK`; perk ranks and availability metadata.
    Perk => [PERK],

    /// `VTYP`; voice type metadata used by actor queries.
    VoiceType => [VTYP],

    /// Inventory item and container records sharing one item component.
    Item => [
        ARMO, BOOK, CONT, INGR, MISC, WEAP, AMMO, KEYM, ALCH, NOTE, IMOD, CMNY, CCRD, LIGH, CHIP,
    ],

    /// `GMST`; engine defaults and named game settings.
    GameSetting => [GMST],

    /// `IMAD`; full-screen colour parameters attached to weather slots.
    ImageSpaceModifier => [IMAD],

    /// `IMGS`; the base cinematic image-space parameters for a cell or worldspace.
    ImageSpace => [IMGS],

    /// `WRLD`; the space that exterior cells belong to.
    Worldspace => [WRLD],

    /// `CELL`; an interior or exterior space.
    Cell => [CELL],

    /// `REFR`; an object placed in a cell.
    Reference => [REFR],

    /// `ACHR`; an actor placed in a cell.
    ActorReference => [ACHR],

    /// `ACRE`; a creature placed in a cell.
    CreatureReference => [ACRE],

    /// `LAND`; terrain heights, normals and layers.
    Landscape => [LAND],

    /// `LTEX`; links a terrain layer to a texture set.
    LandTexture => [LTEX],

    /// `TXST`; diffuse and normal texture paths.
    TextureSet => [TXST],

    /// `SCPT`; compiled ObScript source, bytecode and variable tables.
    Script => [SCPT],

    /// `QUST`; quest flags, delay and attached script.
    Quest => [QUST],

    /// `DIAL`; dialogue topic names, owners and priorities.
    Dialogue => [DIAL],

    /// `INFO`; dialogue responses, conditions and result scripts.
    DialogueInfo => [INFO],

    /// `MESG`; message box title, body and buttons.
    Message => [MESG],

    /// A record type the typed layer does not decode yet.
    Other => [],
}

impl RecordKind {
    /// Returns whether this kind is a placed reference (`REFR`, `ACHR` or `ACRE`).
    #[must_use]
    pub const fn is_reference(self) -> bool {
        matches!(
            self,
            Self::Reference | Self::ActorReference | Self::CreatureReference
        )
    }
}

/// Signature used to match `STAT` records.
const STAT: Signature = record_signature(b'S', b'T', b'A', b'T');

/// The static-collection record signature.
const SCOL: Signature = record_signature(b'S', b'C', b'O', b'L');

/// The movable-static record signature.
const MSTT: Signature = record_signature(b'M', b'S', b'T', b'T');

/// The activator record signature.
const ACTI: Signature = record_signature(b'A', b'C', b'T', b'I');

/// The water type record signature.
const WATR: Signature = record_signature(b'W', b'A', b'T', b'R');

/// The script record signature.
const SCPT: Signature = record_signature(b'S', b'C', b'P', b'T');

/// The quest record signature.
const QUST: Signature = record_signature(b'Q', b'U', b'S', b'T');

/// Signature used to match `DOOR` records.
const DOOR: Signature = record_signature(b'D', b'O', b'O', b'R');

/// Signature used to match `WRLD` records.
const WRLD: Signature = record_signature(b'W', b'R', b'L', b'D');

/// The weather record signature.
const WTHR: Signature = record_signature(b'W', b'T', b'H', b'R');

/// The climate record signature.
const CLMT: Signature = record_signature(b'C', b'L', b'M', b'T');

/// The region record signature.
const REGN: Signature = record_signature(b'R', b'E', b'G', b'N');

/// The game-global record signature.
const GLOB: Signature = record_signature(b'G', b'L', b'O', b'B');

/// The form-list record signature.
const FLST: Signature = record_signature(b'F', b'L', b'S', b'T');

/// The leveled-item record signature.
const LVLI: Signature = record_signature(b'L', b'V', b'L', b'I');

/// The armor-addon record signature.
const ARMA: Signature = record_signature(b'A', b'R', b'M', b'A');

/// The faction record signature.
const FACT: Signature = record_signature(b'F', b'A', b'C', b'T');

/// The race record signature.
const RACE: Signature = record_signature(b'R', b'A', b'C', b'E');

/// The hair-style record signature.
const HAIR: Signature = record_signature(b'H', b'A', b'I', b'R');

/// The eye-colour record signature.
const EYES: Signature = record_signature(b'E', b'Y', b'E', b'S');

/// The class record signature.
const CLAS: Signature = record_signature(b'C', b'L', b'A', b'S');

/// The perk record signature.
const PERK: Signature = record_signature(b'P', b'E', b'R', b'K');

/// The voice-type record signature.
const VTYP: Signature = record_signature(b'V', b'T', b'Y', b'P');

/// The non-player-character base record signature.
pub(crate) const NPC_: Signature = record_signature(b'N', b'P', b'C', b'_');

/// The creature base record signature.
pub(crate) const CREA: Signature = record_signature(b'C', b'R', b'E', b'A');

/// Armor item record signature.
pub(crate) const ARMO: Signature = record_signature(b'A', b'R', b'M', b'O');

/// Book item record signature.
pub(crate) const BOOK: Signature = record_signature(b'B', b'O', b'O', b'K');

/// Container item record signature.
pub(crate) const CONT: Signature = record_signature(b'C', b'O', b'N', b'T');

/// Ingredient item record signature.
pub(crate) const INGR: Signature = record_signature(b'I', b'N', b'G', b'R');

/// Miscellaneous item record signature.
pub(crate) const MISC: Signature = record_signature(b'M', b'I', b'S', b'C');

/// Weapon item record signature.
pub(crate) const WEAP: Signature = record_signature(b'W', b'E', b'A', b'P');

/// Ammunition item record signature.
pub(crate) const AMMO: Signature = record_signature(b'A', b'M', b'M', b'O');

/// Key item record signature.
pub(crate) const KEYM: Signature = record_signature(b'K', b'E', b'Y', b'M');

/// Ingestible item record signature.
pub(crate) const ALCH: Signature = record_signature(b'A', b'L', b'C', b'H');

/// Note item record signature.
pub(crate) const NOTE: Signature = record_signature(b'N', b'O', b'T', b'E');

/// Weapon mod item record signature.
pub(crate) const IMOD: Signature = record_signature(b'I', b'M', b'O', b'D');

/// Caravan money item record signature.
pub(crate) const CMNY: Signature = record_signature(b'C', b'M', b'N', b'Y');

/// Caravan card item record signature.
pub(crate) const CCRD: Signature = record_signature(b'C', b'C', b'R', b'D');

/// Light item record signature.
pub(crate) const LIGH: Signature = record_signature(b'L', b'I', b'G', b'H');

/// Casino chip item record signature.
pub(crate) const CHIP: Signature = record_signature(b'C', b'H', b'I', b'P');

/// The game-setting record signature.
const GMST: Signature = record_signature(b'G', b'M', b'S', b'T');

/// The image-space modifier record signature.
const IMAD: Signature = record_signature(b'I', b'M', b'A', b'D');

/// The image-space record signature.
const IMGS: Signature = record_signature(b'I', b'M', b'G', b'S');

/// Signature used to match `CELL` records.
const CELL: Signature = record_signature(b'C', b'E', b'L', b'L');

/// Signature used to match `LAND` records.
const LAND: Signature = record_signature(b'L', b'A', b'N', b'D');

/// Signature used to match `LTEX` records.
const LTEX: Signature = record_signature(b'L', b'T', b'E', b'X');

/// Signature used to match `TXST` records.
const TXST: Signature = record_signature(b'T', b'X', b'S', b'T');

/// Signature used to match `REFR` records.
const REFR: Signature = record_signature(b'R', b'E', b'F', b'R');

/// Signature used to match placed-actor `ACHR` records.
const ACHR: Signature = record_signature(b'A', b'C', b'H', b'R');

/// Signature used to match placed-creature `ACRE` records.
const ACRE: Signature = record_signature(b'A', b'C', b'R', b'E');

/// The editor-ID subrecord.
pub(crate) const EDID: Signature = record_signature(b'E', b'D', b'I', b'D');

/// The display-name subrecord.
pub(crate) const FULL: Signature = record_signature(b'F', b'U', b'L', b'L');

/// The record-specific data subrecord.
pub(crate) const DATA: Signature = record_signature(b'D', b'A', b'T', b'A');

/// The region or worldspace parent-worldspace subrecord.
pub(crate) const WNAM: Signature = record_signature(b'W', b'N', b'A', b'M');

/// A region polygon header carrying the edge falloff.
pub(crate) const RPLI: Signature = record_signature(b'R', b'P', b'L', b'I');

/// A region polygon's point list.
pub(crate) const RPLD: Signature = record_signature(b'R', b'P', b'L', b'D');

/// Region data entry header.
pub(crate) const RDAT: Signature = record_signature(b'R', b'D', b'A', b'T');

/// Region weather list.
pub(crate) const RDWT: Signature = record_signature(b'R', b'D', b'W', b'T');

/// Region imposter reference list.
pub(crate) const RDID: Signature = record_signature(b'R', b'D', b'I', b'D');

/// Legacy weather image-space modifier slot for the day slot.
pub(crate) const MNAM: Signature = record_signature(b'M', b'N', b'A', b'M');

/// Fade colour keys in an image-space modifier.
pub(crate) const NAM3: Signature = record_signature(b'N', b'A', b'M', b'3');

/// The exterior cell grid subrecord.
pub(crate) const XCLC: Signature = record_signature(b'X', b'C', b'L', b'C');

/// The exterior cell region list.
pub(crate) const XCLR: Signature = record_signature(b'X', b'C', b'L', b'R');

/// The interior cell climate form link.
pub(crate) const XCCM: Signature = record_signature(b'X', b'C', b'C', b'M');

/// The cell image-space form link.
pub(crate) const XCIM: Signature = record_signature(b'X', b'C', b'I', b'M');

/// The cell water-height subrecord.
pub(crate) const XCLW: Signature = record_signature(b'X', b'C', b'L', b'W');

/// The worldspace image-space form link.
pub(crate) const INAM: Signature = record_signature(b'I', b'N', b'A', b'M');

/// The reference base-form subrecord.
pub(crate) const NAME: Signature = record_signature(b'N', b'A', b'M', b'E');

/// The reference scale subrecord.
pub(crate) const XSCL: Signature = record_signature(b'X', b'S', b'C', b'L');

/// Reference special render flags.
pub(crate) const XSRF: Signature = record_signature(b'X', b'S', b'R', b'F');

/// A model-path subrecord, used by statics and the climate night-sky model.
pub(crate) const MODL: Signature = record_signature(b'M', b'O', b'D', b'L');

/// A collection part base form or a weather cloud-speed table.
pub(crate) const ONAM: Signature = record_signature(b'O', b'N', b'A', b'M');

/// Linked reference subrecord.
pub(crate) const XLKR: Signature = record_signature(b'X', b'L', b'K', b'R');

/// Reference or cell ownership form subrecord.
pub(crate) const XOWN: Signature = record_signature(b'X', b'O', b'W', b'N');

/// Reference or cell ownership faction rank subrecord.
pub(crate) const XRNK: Signature = record_signature(b'X', b'R', b'N', b'K');

/// Reference lock data subrecord.
pub(crate) const XLOC: Signature = record_signature(b'X', b'L', b'O', b'C');

/// The weather colour group or race head-model marker subrecord.
pub(crate) const NAM0: Signature = record_signature(b'N', b'A', b'M', b'0');

/// The worldspace default land and water height pair.
pub(crate) const NAMD: Signature = record_signature(b'N', b'A', b'M', b'D');

/// Sound or default voice form subrecord.
pub(crate) const SNAM: Signature = record_signature(b'S', b'N', b'A', b'M');

/// The climate weather-list subrecord.
pub(crate) const WLST: Signature = record_signature(b'W', b'L', b'S', b'T');

/// A subrecord whose meaning depends on the record: a worldspace climate or a
/// weather cloud-layer texture.
pub(crate) const CNAM: Signature = record_signature(b'C', b'N', b'A', b'M');

/// A weather cloud-layer texture.
pub(crate) const ANAM: Signature = record_signature(b'A', b'N', b'A', b'M');

/// A weather cloud-layer texture.
pub(crate) const BNAM: Signature = record_signature(b'B', b'N', b'A', b'M');

/// A weather cloud-layer texture.
pub(crate) const DNAM: Signature = record_signature(b'D', b'N', b'A', b'M');

/// A climate sun texture or weather fog-distance table.
pub(crate) const FNAM: Signature = record_signature(b'F', b'N', b'A', b'M');

/// A climate sun texture.
pub(crate) const GNAM: Signature = record_signature(b'G', b'N', b'A', b'M');

/// A form-list entry or weather cloud-layer count.
pub(crate) const LNAM: Signature = record_signature(b'L', b'N', b'A', b'M');

/// A weather cloud-layer colour table.
pub(crate) const PNAM: Signature = record_signature(b'P', b'N', b'A', b'M');

/// The weather HDR parameter table.
pub(crate) const HNAM: Signature = record_signature(b'H', b'N', b'A', b'M');

/// The reference enable-state parent subrecord.
pub(crate) const XESP: Signature = record_signature(b'X', b'E', b'S', b'P');

/// The reference teleport-link subrecord.
pub(crate) const XTEL: Signature = record_signature(b'X', b'T', b'E', b'L');

/// The interior cell lighting subrecord.
pub(crate) const XCLL: Signature = record_signature(b'X', b'C', b'L', b'L');

/// Race eye-color list subrecord.
pub(crate) const ENAM: Signature = record_signature(b'E', b'N', b'A', b'M');

/// Model preview icon path subrecord.
pub(crate) const ICON: Signature = record_signature(b'I', b'C', b'O', b'N');

/// The game-global value subrecord.
pub(crate) const FLTV: Signature = record_signature(b'F', b'L', b'T', b'V');

/// The landscape height field.
pub(crate) const VHGT: Signature = record_signature(b'V', b'H', b'G', b'T');

/// The landscape vertex normals.
pub(crate) const VNML: Signature = record_signature(b'V', b'N', b'M', b'L');

/// The landscape vertex colours.
pub(crate) const VCLR: Signature = record_signature(b'V', b'C', b'L', b'R');

/// A landscape base texture.
pub(crate) const BTXT: Signature = record_signature(b'B', b'T', b'X', b'T');

/// A landscape alpha texture.
pub(crate) const ATXT: Signature = record_signature(b'A', b'T', b'X', b'T');

/// Sparse landscape texture weights.
pub(crate) const VTXT: Signature = record_signature(b'V', b'T', b'X', b'T');

/// A landscape texture's texture set.
pub(crate) const TNAM: Signature = record_signature(b'T', b'N', b'A', b'M');

/// A texture set's diffuse path.
pub(crate) const TX00: Signature = record_signature(b'T', b'X', b'0', b'0');

/// A texture set's normal path.
pub(crate) const TX01: Signature = record_signature(b'T', b'X', b'0', b'1');

/// The compiled script bytecode subrecord.
pub(crate) const SCDA: Signature = record_signature(b'S', b'C', b'D', b'A');

/// The script source text subrecord.
pub(crate) const SCTX: Signature = record_signature(b'S', b'C', b'T', b'X');

/// A script header subrecord.
pub(crate) const SCHR: Signature = record_signature(b'S', b'C', b'H', b'R');

/// A script local variable header subrecord.
pub(crate) const SLSD: Signature = record_signature(b'S', b'L', b'S', b'D');

/// A script local variable name subrecord.
pub(crate) const SCVR: Signature = record_signature(b'S', b'C', b'V', b'R');

/// A script referenced-object form subrecord.
pub(crate) const SCRO: Signature = record_signature(b'S', b'C', b'R', b'O');

/// A script referenced-object local-variable subrecord.
pub(crate) const SCRV: Signature = record_signature(b'S', b'C', b'R', b'V');

/// The quest script submission-link subrecord.
pub(crate) const SCRI: Signature = record_signature(b'S', b'C', b'R', b'I');

/// Armor and armor-addon biped flags subrecord.
pub(crate) const BMDT: Signature = record_signature(b'B', b'M', b'D', b'T');

/// Equipment type subrecord.
pub(crate) const ETYP: Signature = record_signature(b'E', b'T', b'Y', b'P');

/// Consumable effect data subrecord.
pub(crate) const ENIT: Signature = record_signature(b'E', b'N', b'I', b'T');

/// Ammunition secondary data subrecord.
pub(crate) const DAT2: Signature = record_signature(b'D', b'A', b'T', b'2');

/// Container item stack subrecord.
pub(crate) const CNTO: Signature = record_signature(b'C', b'N', b'T', b'O');

/// Container item extra data subrecord.
pub(crate) const COED: Signature = record_signature(b'C', b'O', b'E', b'D');

/// Biped model form-list link subrecord.
pub(crate) const BIPL: Signature = record_signature(b'B', b'I', b'P', b'L');

/// Leveled-list chance-none subrecord.
pub(crate) const LVLD: Signature = record_signature(b'L', b'V', b'L', b'D');

/// Leveled-list flags subrecord.
pub(crate) const LVLF: Signature = record_signature(b'L', b'V', b'L', b'F');

/// Leveled-list chance global form subrecord.
pub(crate) const LVLG: Signature = record_signature(b'L', b'V', b'L', b'G');

/// Leveled-list entry subrecord.
pub(crate) const LVLO: Signature = record_signature(b'L', b'V', b'L', b'O');

/// Actor base configuration subrecord.
pub(crate) const ACBS: Signature = record_signature(b'A', b'C', b'B', b'S');

/// Faction or race relation subrecord.
pub(crate) const XNAM: Signature = record_signature(b'X', b'N', b'A', b'M');

/// Class attribute block subrecord.
pub(crate) const ATTR: Signature = record_signature(b'A', b'T', b'T', b'R');

/// Voice-type link subrecord on actor bases and races.
pub(crate) const VTCK: Signature = record_signature(b'V', b'T', b'C', b'K');

/// Actor template form subrecord.
pub(crate) const TPLT: Signature = record_signature(b'T', b'P', b'L', b'T');

/// Perk effect header subrecord.
pub(crate) const PRKE: Signature = record_signature(b'P', b'R', b'K', b'E');

/// Race link subrecord on actor bases.
pub(crate) const RNAM: Signature = record_signature(b'R', b'N', b'A', b'M');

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

mod kinds;
mod script;

pub(crate) use script::*;

record_kinds! {
    /// `STAT` or `MSTT`; both use the static model component.
    Static => [STAT, MSTT],

    /// `SCOL`: parts and their placements.
    StaticCollection => [SCOL],

    /// `DOOR`; shares the static model component.
    Door => [DOOR],

    /// `FURN`; furniture base model and marker flags.
    Furniture => [FURN],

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

    /// `IDLE`; actor idle animation definitions.
    Idle => [IDLE],

    /// `PACK`; AI package definitions.
    Package => [PACK],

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

/// Signature used to match `STAT` records.
const STAT: Signature = Signature::new(*b"STAT");

/// The static-collection record signature.
const SCOL: Signature = Signature::new(*b"SCOL");

/// The movable-static record signature.
const MSTT: Signature = Signature::new(*b"MSTT");

/// The activator record signature.
const ACTI: Signature = Signature::new(*b"ACTI");

/// The water type record signature.
const WATR: Signature = Signature::new(*b"WATR");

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

/// The form-list record signature.
const FLST: Signature = Signature::new(*b"FLST");

/// The leveled-item record signature.
const LVLI: Signature = Signature::new(*b"LVLI");

/// The armor-addon record signature.
const ARMA: Signature = Signature::new(*b"ARMA");

/// The faction record signature.
const FACT: Signature = Signature::new(*b"FACT");

/// The race record signature.
const RACE: Signature = Signature::new(*b"RACE");

/// The hair-style record signature.
const HAIR: Signature = Signature::new(*b"HAIR");

/// The eye-colour record signature.
const EYES: Signature = Signature::new(*b"EYES");

/// The class record signature.
const CLAS: Signature = Signature::new(*b"CLAS");

/// The perk record signature.
const PERK: Signature = Signature::new(*b"PERK");

/// The voice-type record signature.
const VTYP: Signature = Signature::new(*b"VTYP");

/// The non-player-character base record signature.
pub(crate) const NPC_: Signature = Signature::new(*b"NPC_");

/// The creature base record signature.
pub(crate) const CREA: Signature = Signature::new(*b"CREA");

/// Armor item record signature.
pub(crate) const ARMO: Signature = Signature::new(*b"ARMO");

/// Book item record signature.
pub(crate) const BOOK: Signature = Signature::new(*b"BOOK");

/// Container item record signature.
pub(crate) const CONT: Signature = Signature::new(*b"CONT");

/// Ingredient item record signature.
pub(crate) const INGR: Signature = Signature::new(*b"INGR");

/// Miscellaneous item record signature.
pub(crate) const MISC: Signature = Signature::new(*b"MISC");

/// Weapon item record signature.
pub(crate) const WEAP: Signature = Signature::new(*b"WEAP");

/// Ammunition item record signature.
pub(crate) const AMMO: Signature = Signature::new(*b"AMMO");

/// Key item record signature.
pub(crate) const KEYM: Signature = Signature::new(*b"KEYM");

/// Ingestible item record signature.
pub(crate) const ALCH: Signature = Signature::new(*b"ALCH");

/// Note item record signature.
pub(crate) const NOTE: Signature = Signature::new(*b"NOTE");

/// Weapon mod item record signature.
pub(crate) const IMOD: Signature = Signature::new(*b"IMOD");

/// Caravan money item record signature.
pub(crate) const CMNY: Signature = Signature::new(*b"CMNY");

/// Caravan card item record signature.
pub(crate) const CCRD: Signature = Signature::new(*b"CCRD");

/// Light item record signature.
pub(crate) const LIGH: Signature = Signature::new(*b"LIGH");

/// Casino chip item record signature.
pub(crate) const CHIP: Signature = Signature::new(*b"CHIP");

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

/// Signature used to match placed-actor `ACHR` records.
const ACHR: Signature = Signature::new(*b"ACHR");

/// Signature used to match placed-creature `ACRE` records.
const ACRE: Signature = Signature::new(*b"ACRE");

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

/// Region imposter reference list.
pub(crate) const RDID: Signature = Signature::new(*b"RDID");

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

/// Reference special render flags.
pub(crate) const XSRF: Signature = Signature::new(*b"XSRF");

/// Base object local bounds subrecord.
pub(crate) const OBND: Signature = Signature::new(*b"OBND");

/// Placed reference collision primitive subrecord.
pub(crate) const XPRM: Signature = Signature::new(*b"XPRM");

/// A model-path subrecord, used by statics and the climate night-sky model.
pub(crate) const MODL: Signature = Signature::new(*b"MODL");

/// A collection part base form or a weather cloud-speed table.
pub(crate) const ONAM: Signature = Signature::new(*b"ONAM");

/// Linked reference subrecord.
pub(crate) const XLKR: Signature = Signature::new(*b"XLKR");

/// Reference or cell ownership form subrecord.
pub(crate) const XOWN: Signature = Signature::new(*b"XOWN");

/// Reference or cell ownership faction rank subrecord.
pub(crate) const XRNK: Signature = Signature::new(*b"XRNK");

/// Reference lock data subrecord.
pub(crate) const XLOC: Signature = Signature::new(*b"XLOC");

/// The weather colour group subrecord.
pub(crate) const NAM0: Signature = Signature::new(*b"NAM0");

/// The worldspace default land and water height pair.
pub(crate) const NAMD: Signature = Signature::new(*b"NAMD");

/// Sound or default voice form subrecord.
pub(crate) const SNAM: Signature = Signature::new(*b"SNAM");

/// The climate weather-list subrecord.
pub(crate) const WLST: Signature = Signature::new(*b"WLST");

/// A subrecord shared by worldspace climate and weather cloud-layer texture.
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

/// A form-list entry or weather cloud-layer count.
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

/// Race eye-color list subrecord.
pub(crate) const ENAM: Signature = Signature::new(*b"ENAM");

/// Model preview icon path subrecord.
pub(crate) const ICON: Signature = Signature::new(*b"ICON");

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

/// Armor and armor-addon biped flags subrecord.
pub(crate) const BMDT: Signature = Signature::new(*b"BMDT");

/// Equipment type subrecord.
pub(crate) const ETYP: Signature = Signature::new(*b"ETYP");

/// Consumable effect data subrecord.
pub(crate) const ENIT: Signature = Signature::new(*b"ENIT");

/// Ammunition secondary data subrecord.
pub(crate) const DAT2: Signature = Signature::new(*b"DAT2");

/// Container item stack subrecord.
pub(crate) const CNTO: Signature = Signature::new(*b"CNTO");

/// Container item extra data subrecord.
pub(crate) const COED: Signature = Signature::new(*b"COED");

/// Biped model form-list link subrecord.
pub(crate) const BIPL: Signature = Signature::new(*b"BIPL");

/// Leveled-list chance-none subrecord.
pub(crate) const LVLD: Signature = Signature::new(*b"LVLD");

/// Leveled-list flags subrecord.
pub(crate) const LVLF: Signature = Signature::new(*b"LVLF");

/// Leveled-list chance global form subrecord.
pub(crate) const LVLG: Signature = Signature::new(*b"LVLG");

/// Leveled-list entry subrecord.
pub(crate) const LVLO: Signature = Signature::new(*b"LVLO");

/// Actor base configuration subrecord.
pub(crate) const ACBS: Signature = Signature::new(*b"ACBS");

/// Faction or race relation subrecord.
pub(crate) const XNAM: Signature = Signature::new(*b"XNAM");

/// Class attribute block subrecord.
pub(crate) const ATTR: Signature = Signature::new(*b"ATTR");

/// Voice-type link subrecord on actor bases and races.
pub(crate) const VTCK: Signature = Signature::new(*b"VTCK");

/// Actor template form subrecord.
pub(crate) const TPLT: Signature = Signature::new(*b"TPLT");

/// Perk effect header subrecord.
pub(crate) const PRKE: Signature = Signature::new(*b"PRKE");

/// Race link subrecord on actor bases.
pub(crate) const RNAM: Signature = Signature::new(*b"RNAM");

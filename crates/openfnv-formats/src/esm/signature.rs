//! Four-character record and subrecord signatures, and record flags.

use std::fmt;

/// A four-byte record or subrecord signature such as `CELL` or `MODL`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Signature {
    bytes: [u8; 4],
}

impl Signature {
    /// The plugin header record.
    pub const TES4: Self = Self::new(*b"TES4");

    /// A group header.
    pub const GRUP: Self = Self::new(*b"GRUP");

    /// A worldspace record.
    pub const WRLD: Self = Self::new(*b"WRLD");

    /// A cell record.
    pub const CELL: Self = Self::new(*b"CELL");

    /// A landscape record.
    pub const LAND: Self = Self::new(*b"LAND");

    /// A placed reference record.
    pub const REFR: Self = Self::new(*b"REFR");

    /// A static model record.
    pub const STAT: Self = Self::new(*b"STAT");

    /// A movable static record.
    pub const MSTT: Self = Self::new(*b"MSTT");

    /// A static collection record.
    pub const SCOL: Self = Self::new(*b"SCOL");

    /// A landscape texture record.
    pub const LTEX: Self = Self::new(*b"LTEX");

    /// A texture set record.
    pub const TXST: Self = Self::new(*b"TXST");

    /// A water type record.
    pub const WATR: Self = Self::new(*b"WATR");

    /// A placeable-water record.
    pub const PWAT: Self = Self::new(*b"PWAT");

    /// A game-setting record.
    pub const GMST: Self = Self::new(*b"GMST");

    /// A weapon record.
    pub const WEAP: Self = Self::new(*b"WEAP");

    /// An armor record.
    pub const ARMO: Self = Self::new(*b"ARMO");

    /// An armor addon record.
    pub const ARMA: Self = Self::new(*b"ARMA");

    /// An ammunition record.
    pub const AMMO: Self = Self::new(*b"AMMO");

    /// A projectile record.
    pub const PROJ: Self = Self::new(*b"PROJ");

    /// An explosion record.
    pub const EXPL: Self = Self::new(*b"EXPL");

    /// A magic effect record.
    pub const MGEF: Self = Self::new(*b"MGEF");

    /// A spell record.
    pub const SPEL: Self = Self::new(*b"SPEL");

    /// A perk record.
    pub const PERK: Self = Self::new(*b"PERK");

    /// A combat style record.
    pub const CSTY: Self = Self::new(*b"CSTY");

    /// A door record.
    pub const DOOR: Self = Self::new(*b"DOOR");

    /// A furniture record.
    pub const FURN: Self = Self::new(*b"FURN");

    /// An activator record.
    pub const ACTI: Self = Self::new(*b"ACTI");

    /// A terminal record.
    pub const TERM: Self = Self::new(*b"TERM");

    /// A container record.
    pub const CONT: Self = Self::new(*b"CONT");

    /// A creature record.
    pub const CREA: Self = Self::new(*b"CREA");

    /// A non-player character record.
    pub const NPC_: Self = Self::new(*b"NPC_");

    /// A placed actor reference.
    pub const ACHR: Self = Self::new(*b"ACHR");

    /// A placed creature reference.
    pub const ACRE: Self = Self::new(*b"ACRE");

    /// An actor configuration subrecord.
    pub const ACBS: Self = Self::new(*b"ACBS");

    /// A creature attack-reach subrecord.
    pub const RNAM: Self = Self::new(*b"RNAM");

    /// A creature base-scale subrecord.
    pub const BNAM: Self = Self::new(*b"BNAM");

    /// A creature model-list subrecord.
    pub const NIFZ: Self = Self::new(*b"NIFZ");

    /// A leveled item list.
    pub const LVLI: Self = Self::new(*b"LVLI");

    /// A leveled-list chance-none value.
    pub const LVLD: Self = Self::new(*b"LVLD");

    /// Leveled-list flags.
    pub const LVLF: Self = Self::new(*b"LVLF");

    /// A leveled-list global.
    pub const LVLG: Self = Self::new(*b"LVLG");

    /// A leveled-list entry.
    pub const LVLO: Self = Self::new(*b"LVLO");

    /// A form-list entry.
    pub const LNAM: Self = Self::new(*b"LNAM");

    /// Secondary ammunition data.
    pub const DAT2: Self = Self::new(*b"DAT2");

    /// A leveled NPC list.
    pub const LVLN: Self = Self::new(*b"LVLN");

    /// A leveled creature list.
    pub const LVLC: Self = Self::new(*b"LVLC");

    /// A recipe record.
    pub const RCPE: Self = Self::new(*b"RCPE");

    /// A recipe category record.
    pub const RCCT: Self = Self::new(*b"RCCT");

    /// An item mod record.
    pub const IMOD: Self = Self::new(*b"IMOD");

    /// A form list.
    pub const FLST: Self = Self::new(*b"FLST");

    /// An ingredient record.
    pub const INGR: Self = Self::new(*b"INGR");

    /// An ingestible record.
    pub const ALCH: Self = Self::new(*b"ALCH");

    /// An ingestible effect-data subrecord.
    pub const ENIT: Self = Self::new(*b"ENIT");

    /// An effect base-effect reference.
    pub const EFID: Self = Self::new(*b"EFID");

    /// An effect magnitude, area, duration and actor value.
    pub const EFIT: Self = Self::new(*b"EFIT");

    /// An effect condition.
    pub const CTDA: Self = Self::new(*b"CTDA");

    /// A book record.
    pub const BOOK: Self = Self::new(*b"BOOK");

    /// A miscellaneous item record.
    pub const MISC: Self = Self::new(*b"MISC");

    /// A key record.
    pub const KEYM: Self = Self::new(*b"KEYM");

    /// A note record.
    pub const NOTE: Self = Self::new(*b"NOTE");

    /// A quest record.
    pub const QUST: Self = Self::new(*b"QUST");

    /// A dialogue topic record.
    pub const DIAL: Self = Self::new(*b"DIAL");

    /// A dialogue info record.
    pub const INFO: Self = Self::new(*b"INFO");

    /// A challenge record.
    pub const CHAL: Self = Self::new(*b"CHAL");

    /// A scene record.
    pub const SCEN: Self = Self::new(*b"SCEN");

    /// A script record.
    pub const SCPT: Self = Self::new(*b"SCPT");

    /// A sound record.
    pub const SOUN: Self = Self::new(*b"SOUN");

    /// A music track record.
    pub const MUSC: Self = Self::new(*b"MUSC");

    /// A media set record.
    pub const MSET: Self = Self::new(*b"MSET");

    /// An impact record.
    pub const IPCT: Self = Self::new(*b"IPCT");

    /// An impact data set record.
    pub const IPDS: Self = Self::new(*b"IPDS");

    /// An acoustic space record.
    pub const ASPC: Self = Self::new(*b"ASPC");

    /// A talking activator record.
    pub const TACT: Self = Self::new(*b"TACT");

    /// A voice type record.
    pub const VTYP: Self = Self::new(*b"VTYP");

    /// A region record.
    pub const REGN: Self = Self::new(*b"REGN");

    /// A weather record.
    pub const WTHR: Self = Self::new(*b"WTHR");

    /// A climate record.
    pub const CLMT: Self = Self::new(*b"CLMT");

    /// A game-setting record.
    pub const GLOB: Self = Self::new(*b"GLOB");

    /// The editor identifier subrecord.
    pub const EDID: Self = Self::new(*b"EDID");

    /// The model path subrecord.
    pub const MODL: Self = Self::new(*b"MODL");

    /// The object-bounds subrecord.
    pub const OBND: Self = Self::new(*b"OBND");

    /// A record icon or texture path.
    pub const ICON: Self = Self::new(*b"ICON");

    /// An encounter-zone record.
    pub const ECZN: Self = Self::new(*b"ECZN");

    /// A reference map-marker reveal radius.
    pub const XRDS: Self = Self::new(*b"XRDS");

    /// A reference map marker.
    pub const XMRK: Self = Self::new(*b"XMRK");

    /// A cell or reference encounter-zone link.
    pub const XEZN: Self = Self::new(*b"XEZN");

    /// A container item entry.
    pub const CNTO: Self = Self::new(*b"CNTO");

    /// A record full name.
    pub const FULL: Self = Self::new(*b"FULL");

    /// A region map colour.
    pub const RCLR: Self = Self::new(*b"RCLR");

    /// A region data type header.
    pub const RDAT: Self = Self::new(*b"RDAT");

    /// A region imposter list.
    pub const RDID: Self = Self::new(*b"RDID");

    /// A region map name.
    pub const RDMP: Self = Self::new(*b"RDMP");

    /// A region object list.
    pub const RDOT: Self = Self::new(*b"RDOT");

    /// A region sound definition.
    pub const RDSD: Self = Self::new(*b"RDSD");

    /// A region grass list.
    pub const RDSG: Self = Self::new(*b"RDSG");

    /// A region sound index.
    pub const RDSI: Self = Self::new(*b"RDSI");

    /// A region sound.
    pub const RDSB: Self = Self::new(*b"RDSB");

    /// A region weather list.
    pub const RDWT: Self = Self::new(*b"RDWT");

    /// A region sound media set.
    pub const RDMD: Self = Self::new(*b"RDMD");

    /// A region point-list edge fall-off.
    pub const RPLI: Self = Self::new(*b"RPLI");

    /// A region point-list polygon.
    pub const RPLD: Self = Self::new(*b"RPLD");

    /// The base object subrecord.
    pub const NAME: Self = Self::new(*b"NAME");

    /// The placement data subrecord.
    pub const DATA: Self = Self::new(*b"DATA");

    /// The scale subrecord.
    pub const XSCL: Self = Self::new(*b"XSCL");

    /// The enable-parent subrecord.
    pub const XESP: Self = Self::new(*b"XESP");

    /// The teleport-destination subrecord.
    pub const XTEL: Self = Self::new(*b"XTEL");

    /// The cell water-height subrecord.
    pub const XCLW: Self = Self::new(*b"XCLW");

    /// The cell water-type subrecord.
    pub const XCWT: Self = Self::new(*b"XCWT");

    /// The worldspace water-type subrecord.
    pub const NAM2: Self = Self::new(*b"NAM2");

    /// The worldspace LOD water-type subrecord.
    pub const NAM3: Self = Self::new(*b"NAM3");

    /// The worldspace LOD water-height subrecord.
    pub const NAM4: Self = Self::new(*b"NAM4");

    /// The worldspace parent subrecord.
    pub const WNAM: Self = Self::new(*b"WNAM");

    /// The worldspace parent flags subrecord.
    pub const PNAM: Self = Self::new(*b"PNAM");

    /// The water opacity subrecord.
    pub const ANAM: Self = Self::new(*b"ANAM");

    /// The water flags or weather fog-distance subrecord.
    pub const FNAM: Self = Self::new(*b"FNAM");

    /// The weather time-of-day colours subrecord, or a weapon's ammo field.
    pub const NAM0: Self = Self::new(*b"NAM0");

    /// An ammo record's short label.
    pub const QNAM: Self = Self::new(*b"QNAM");

    /// An ammo record's effect reference.
    pub const RCIL: Self = Self::new(*b"RCIL");

    /// An ammunition effect record.
    pub const AMEF: Self = Self::new(*b"AMEF");

    /// The climate weather-list subrecord.
    pub const WLST: Self = Self::new(*b"WLST");

    /// The game-setting float value subrecord.
    pub const FLTV: Self = Self::new(*b"FLTV");

    /// The water noise-map subrecord.
    pub const NNAM: Self = Self::new(*b"NNAM");

    /// The water material subrecord.
    pub const MNAM: Self = Self::new(*b"MNAM");

    /// The water related-types subrecord.
    pub const GNAM: Self = Self::new(*b"GNAM");

    /// The visual-data subrecord shared by water and worldspace defaults.
    pub const DNAM: Self = Self::new(*b"DNAM");

    /// The exterior cell grid subrecord.
    pub const XCLC: Self = Self::new(*b"XCLC");

    /// The height-map subrecord.
    pub const VHGT: Self = Self::new(*b"VHGT");

    /// The normal-map subrecord.
    pub const VNML: Self = Self::new(*b"VNML");

    /// The vertex-colour subrecord.
    pub const VCLR: Self = Self::new(*b"VCLR");

    /// The base landscape texture subrecord.
    pub const BTXT: Self = Self::new(*b"BTXT");

    /// The additional landscape texture subrecord.
    pub const ATXT: Self = Self::new(*b"ATXT");

    /// The per-vertex alpha-weight subrecord.
    pub const VTXT: Self = Self::new(*b"VTXT");

    /// The landscape texture set reference subrecord.
    pub const TNAM: Self = Self::new(*b"TNAM");

    /// The static collection part subrecord.
    pub const ONAM: Self = Self::new(*b"ONAM");

    /// The first texture-set image subrecord.
    pub const TX00: Self = Self::new(*b"TX00");

    /// The second texture-set image subrecord.
    pub const TX01: Self = Self::new(*b"TX01");

    /// The author subrecord.
    pub const CNAM: Self = Self::new(*b"CNAM");

    /// The description subrecord.
    pub const SNAM: Self = Self::new(*b"SNAM");

    /// The master filename subrecord.
    pub const MAST: Self = Self::new(*b"MAST");

    /// The plugin header data subrecord.
    pub const HEDR: Self = Self::new(*b"HEDR");

    /// The subrecord that carries an extended size.
    pub const XXXX: Self = Self::new(*b"XXXX");

    /// Builds a signature from four bytes.
    #[must_use]
    pub const fn new(bytes: [u8; 4]) -> Self {
        Self { bytes }
    }

    /// Builds a signature from a little-endian group label.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self {
            bytes: raw.to_le_bytes(),
        }
    }

    /// Returns the four bytes.
    #[must_use]
    pub const fn bytes(self) -> [u8; 4] {
        self.bytes
    }
}

impl fmt::Debug for Signature {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("Signature")
            .field(&self.to_string())
            .finish()
    }
}

impl fmt::Display for Signature {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = String::from_utf8_lossy(&self.bytes);
        formatter.write_str(&text)
    }
}

/// The raw flags on a record header.
///
/// The meaning is contextual by record type, so the reader keeps the raw bits
/// and only interprets the flags that affect the container itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct RecordFlags {
    raw: u32,
}

impl RecordFlags {
    /// The `TES4` record marks the file as a master.
    pub const MASTER: u32 = 0x0000_0001;

    /// The record is deleted.
    pub const DELETED: u32 = 0x0000_0020;

    /// The `TES4` record marks the file as localized.
    pub const LOCALIZED: u32 = 0x0000_0080;

    /// The reference is persistent.
    pub const PERSISTENT: u32 = 0x0000_0400;

    /// The reference starts disabled.
    pub const INITIALLY_DISABLED: u32 = 0x0000_0800;

    /// The record is ignored.
    pub const IGNORED: u32 = 0x0000_1000;

    /// The reference is visible when distant.
    pub const VISIBLE_WHEN_DISTANT: u32 = 0x0000_8000;

    /// The record data is zlib-compressed.
    pub const COMPRESSED: u32 = 0x0004_0000;

    /// Wraps a raw flag word.
    #[must_use]
    pub const fn from_raw(raw: u32) -> Self {
        Self { raw }
    }

    /// Returns the raw flag word.
    #[must_use]
    pub const fn raw(self) -> u32 {
        self.raw
    }

    /// Returns whether a named flag is set.
    #[must_use]
    pub const fn contains(self, flag: u32) -> bool {
        self.raw & flag == flag
    }

    /// Returns whether the record data is compressed.
    #[must_use]
    pub const fn is_compressed(self) -> bool {
        self.contains(Self::COMPRESSED)
    }

    /// Returns whether the record is deleted.
    #[must_use]
    pub const fn is_deleted(self) -> bool {
        self.contains(Self::DELETED)
    }

    /// Returns whether the record is a master file header.
    #[must_use]
    pub const fn is_master(self) -> bool {
        self.contains(Self::MASTER)
    }

    /// Returns whether the plugin uses external string tables.
    #[must_use]
    pub const fn is_localized(self) -> bool {
        self.contains(Self::LOCALIZED)
    }

    /// Returns whether the reference outlives its cell unloading.
    #[must_use]
    pub const fn is_persistent(self) -> bool {
        self.contains(Self::PERSISTENT)
    }
}

//! Item record families and their form-type mappings.

use openfnv_formats_esm::Signature;

use crate::signature::{
    ALCH, AMMO, ARMO, BOOK, CCRD, CHIP, CMNY, CONT, IMOD, INGR, KEYM, LIGH, MISC, NOTE, WEAP,
};

/// Record family of an inventory item or container.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum ItemKind {
    /// Armor or clothing (`ARMO`, form type 24).
    Armor,

    /// Skill book or magazine (`BOOK`, form type 25).
    Book,

    /// Container (`CONT`, form type 27).
    Container,

    /// Alchemy ingredient (`INGR`, form type 29).
    Ingredient,

    /// Miscellaneous item (`MISC`, form type 31).
    #[default]
    Miscellaneous,

    /// Weapon (`WEAP`, form type 40).
    Weapon,

    /// Ammunition (`AMMO`, form type 41).
    Ammo,

    /// Key (`KEYM`, form type 46).
    Key,

    /// Ingestible (`ALCH`, form type 47).
    Ingestible,

    /// Paper note or message (`NOTE`, form type 49).
    Note,

    /// Weapon mod (`IMOD`, form type 103).
    WeaponMod,

    /// Caravan card (`CCRD`, form type 115).
    CaravanCard,

    /// Caravan money (`CMNY`, form type 116).
    CaravanMoney,

    /// Light (`LIGH`, form type 30).
    Light,

    /// Casino chip (`CHIP`, form type 108).
    Chip,
}

impl ItemKind {
    /// Maps a record signature to its item family.
    #[must_use]
    pub const fn from_signature(signature: Signature) -> Option<Self> {
        match signature {
            ARMO => Some(Self::Armor),
            BOOK => Some(Self::Book),
            CONT => Some(Self::Container),
            INGR => Some(Self::Ingredient),
            MISC => Some(Self::Miscellaneous),
            WEAP => Some(Self::Weapon),
            AMMO => Some(Self::Ammo),
            KEYM => Some(Self::Key),
            ALCH => Some(Self::Ingestible),
            NOTE => Some(Self::Note),
            IMOD => Some(Self::WeaponMod),
            CMNY => Some(Self::CaravanMoney),
            CCRD => Some(Self::CaravanCard),
            LIGH => Some(Self::Light),
            CHIP => Some(Self::Chip),
            _ => None,
        }
    }

    /// Maps a raw engine form type to its item family.
    #[must_use]
    pub const fn from_form_type(form_type: u32) -> Option<Self> {
        match form_type {
            24 => Some(Self::Armor),
            25 => Some(Self::Book),
            27 => Some(Self::Container),
            29 => Some(Self::Ingredient),
            31 => Some(Self::Miscellaneous),
            40 => Some(Self::Weapon),
            41 => Some(Self::Ammo),
            46 => Some(Self::Key),
            47 => Some(Self::Ingestible),
            49 => Some(Self::Note),
            103 => Some(Self::WeaponMod),
            115 => Some(Self::CaravanCard),
            116 => Some(Self::CaravanMoney),
            30 => Some(Self::Light),
            108 => Some(Self::Chip),
            _ => None,
        }
    }

    /// Returns the raw engine form type for this item family.
    #[must_use]
    pub const fn form_type(self) -> u32 {
        match self {
            Self::Armor => 24,
            Self::Book => 25,
            Self::Container => 27,
            Self::Ingredient => 29,
            Self::Miscellaneous => 31,
            Self::Weapon => 40,
            Self::Ammo => 41,
            Self::Key => 46,
            Self::Ingestible => 47,
            Self::Note => 49,
            Self::WeaponMod => 103,
            Self::CaravanCard => 115,
            Self::CaravanMoney => 116,
            Self::Light => 30,
            Self::Chip => 108,
        }
    }

    /// Returns the record signature for this item family.
    #[must_use]
    pub const fn signature(self) -> Signature {
        match self {
            Self::Armor => ARMO,
            Self::Book => BOOK,
            Self::Container => CONT,
            Self::Ingredient => INGR,
            Self::Miscellaneous => MISC,
            Self::Weapon => WEAP,
            Self::Ammo => AMMO,
            Self::Key => KEYM,
            Self::Ingestible => ALCH,
            Self::Note => NOTE,
            Self::WeaponMod => IMOD,
            Self::CaravanCard => CCRD,
            Self::CaravanMoney => CMNY,
            Self::Light => LIGH,
            Self::Chip => CHIP,
        }
    }
}

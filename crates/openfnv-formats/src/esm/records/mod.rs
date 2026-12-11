//! Typed records exposed by the first slice.

mod ammo_effect;
mod combat;
mod container;
mod encounter_zone;
mod fields;
mod form_list;
mod ingestible;
mod leveled;
mod magic;
mod map_marker;
mod model_base;
mod npc;
mod parse;
mod region;
mod region_shape;
mod types;
mod water;
mod weather;

use crate::FormId;

use super::error::Result;
use super::signature::{RecordFlags, Signature};
pub(crate) use fields::FieldSet;
use parse::RecordData;

pub use ammo_effect::*;
pub use combat::*;
pub use container::*;
pub use encounter_zone::*;
pub use form_list::*;
pub use ingestible::*;
pub use leveled::*;
pub use magic::*;
pub use npc::*;
pub use region::*;
pub use region_shape::*;
pub use types::*;
pub use water::*;
pub use weather::*;

/// A parsed record from the slice.
#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    /// A `WRLD` worldspace.
    Worldspace {
        /// The parsed worldspace.
        worldspace: Worldspace,
    },

    /// A `CONT` container base.
    Container {
        /// The parsed container.
        container: Container,
    },

    /// An `AMEF` ammunition effect.
    AmmoEffect {
        /// The parsed effect.
        ammo_effect: AmmoEffect,
    },

    /// A `WEAP` weapon.
    Weapon {
        /// The parsed weapon.
        weapon: Weapon,
    },

    /// A `CREA` creature.
    Creature {
        /// The parsed creature.
        creature: Creature,
    },

    /// An `MGEF` magic effect.
    MagicEffect {
        /// The parsed effect.
        magic_effect: MagicEffect,
    },

    /// An `NPC_` non-player character.
    Npc {
        /// The parsed actor base.
        npc: Npc,
    },

    /// An `LVLI` leveled item list.
    LeveledItem {
        /// The parsed list.
        leveled_item: LeveledItem,
    },

    /// An `ECZN` encounter zone.
    EncounterZone {
        /// The parsed encounter zone.
        encounter_zone: EncounterZone,
    },

    /// A `REGN` region.
    Region {
        /// The parsed region.
        region: Region,
    },

    /// A `CELL` cell.
    Cell {
        /// The parsed cell.
        cell: Cell,
    },

    /// A `LAND` landscape.
    Landscape {
        /// The parsed landscape.
        landscape: Landscape,
    },

    /// A `REFR` placed reference.
    Reference {
        /// The parsed reference.
        reference: Reference,
    },

    /// A `STAT` static model.
    Static {
        /// The parsed static.
        static_record: Static,
    },

    /// A model-bearing base record rendered as a static model.
    Model {
        /// The parsed model record.
        model_record: ModelRecord,
    },

    /// An `FLST` form-ID list.
    FormList {
        /// The parsed list.
        form_list: FormList,
    },

    /// An `MSTT` movable static.
    MovableStatic {
        /// The parsed movable static.
        movable_static: MovableStatic,
    },

    /// An `SCOL` static collection.
    StaticCollection {
        /// The parsed collection.
        static_collection: StaticCollection,
    },

    /// An `LTEX` landscape texture.
    LandscapeTexture {
        /// The parsed landscape texture.
        landscape_texture: LandscapeTexture,
    },

    /// A `TXST` texture set.
    TextureSet {
        /// The parsed texture set.
        texture_set: TextureSet,
    },

    /// A `WATR` water type.
    WaterType {
        /// The parsed water type.
        water_type: WaterType,
    },

    /// A `PWAT` placeable-water record.
    PlaceableWater {
        /// The parsed placeable water.
        placeable_water: PlaceableWater,
    },

    /// A `WTHR` weather record.
    Weather {
        /// The parsed weather.
        weather: Weather,
    },

    /// A `CLMT` climate record.
    Climate {
        /// The parsed climate.
        climate: Climate,
    },

    /// A `GLOB` game-setting record.
    Global {
        /// The parsed global.
        global: Global,
    },
}

/// Returns whether a signature is a model-bearing base with no richer parser.
fn is_model_base(signature: Signature) -> bool {
    matches!(
        signature,
        Signature::DOOR
            | Signature::FURN
            | Signature::ACTI
            | Signature::TERM
            | Signature::MISC
            | Signature::ARMO
            | Signature::AMMO
            | Signature::ALCH
            | Signature::INGR
            | Signature::KEYM
            | Signature::BOOK
            | Signature::NOTE
    )
}

/// Parses a record from its signature and fields.
///
/// Unknown signatures return `None` so the container can skip them quietly.
pub(super) fn parse(
    signature: Signature,
    form_id: FormId,
    flags: RecordFlags,
    fields: FieldSet<'_>,
) -> Result<Option<Record>> {
    let data = RecordData::new(fields, form_id, flags);
    Ok(Some(match signature {
        Signature::WRLD => Record::Worldspace {
            worldspace: data.worldspace()?,
        },
        Signature::CELL => Record::Cell { cell: data.cell()? },
        Signature::CONT => Record::Container {
            container: data.container()?,
        },
        Signature::REGN => Record::Region {
            region: data.region()?,
        },
        Signature::LAND => Record::Landscape {
            landscape: data.landscape()?,
        },
        Signature::REFR | Signature::ACHR | Signature::ACRE => Record::Reference {
            reference: data.reference()?,
        },
        Signature::STAT => Record::Static {
            static_record: data.static_record()?,
        },
        Signature::AMEF => Record::AmmoEffect {
            ammo_effect: data.ammo_effect()?,
        },
        Signature::WEAP => Record::Weapon {
            weapon: data.weapon()?,
        },
        Signature::CREA => Record::Creature {
            creature: data.creature()?,
        },
        _ if is_model_base(signature) => Record::Model {
            model_record: data.model_record(signature)?,
        },
        Signature::WATR => Record::WaterType {
            water_type: data.water_type()?,
        },
        Signature::PWAT => Record::PlaceableWater {
            placeable_water: data.placeable_water()?,
        },
        _ => return parse_extra(signature, data),
    }))
}

/// Parses the weather and global records after the main record set.
fn parse_extra(signature: Signature, data: RecordData<'_>) -> Result<Option<Record>> {
    let record = match signature {
        Signature::NPC_ => Record::Npc { npc: data.npc()? },
        Signature::FLST => Record::FormList {
            form_list: data.form_list()?,
        },
        Signature::LVLI => Record::LeveledItem {
            leveled_item: data.leveled_item()?,
        },
        Signature::MGEF => Record::MagicEffect {
            magic_effect: data.magic_effect()?,
        },
        Signature::MSTT => Record::MovableStatic {
            movable_static: data.movable_static()?,
        },
        Signature::SCOL => Record::StaticCollection {
            static_collection: data.static_collection()?,
        },
        Signature::LTEX => Record::LandscapeTexture {
            landscape_texture: data.landscape_texture()?,
        },
        Signature::TXST => Record::TextureSet {
            texture_set: data.texture_set()?,
        },
        Signature::WTHR => Record::Weather {
            weather: data.weather()?,
        },
        Signature::CLMT => Record::Climate {
            climate: data.climate()?,
        },
        Signature::GLOB => Record::Global {
            global: data.global()?,
        },
        Signature::ECZN => Record::EncounterZone {
            encounter_zone: data.encounter_zone()?,
        },
        _ => return Ok(None),
    };

    Ok(Some(record))
}

#![deny(unsafe_code)]

//! Typed records decoded from ESM/ESP subrecords.
//!
//! The container layer exposes raw signatures and payloads. This crate turns
//! the subset needed by the world layer into concrete forms. It does not own
//! runtime state; arenas and references belong to `openfnv-world`.

mod bytes;
mod error;
mod records;
mod rotation;
mod signature;
mod transform;

#[cfg(test)]
mod tests;

pub use error::{DataError, Result};
pub use openfnv_core::{
    Acceleration, ByteRgba, Degrees, Direction, Extents, GameTime, GameUnits, GameUnitsPerSecond,
    Offset, PlanarDirection, Position, Radians, Seconds, TextureCoordinate, Velocity,
};
pub use records::actor_base::{ActorAttributes, ActorBase, ActorFaction, ActorItem, ActorSkill};
pub use records::actor_value::ActorValue;
pub use records::appearance::{Eyes, FaceGenValues, Hair};
pub use records::armor_addon::ArmorAddon;
pub use records::bounds::{ObjectBounds, PrimitiveKind, ReferencePrimitive};
pub use records::class::Class;
pub use records::climate::{Climate, ClimateTiming, ClimateWeather, SunTextures};
pub use records::dialogue::{
    DialogueCondition, DialogueInfo, DialogueInfoData, DialogueResponseLine, DialogueTopic,
};
pub use records::faction::{Faction, FactionRank, FactionReaction, FactionRelation};
pub use records::form_list::FormList;
pub use records::furniture::Furniture;
pub use records::idle::Idle;
pub use records::image_space::{
    ImageSpace, ImageSpaceColorKey, ImageSpaceColumn, ImageSpaceFloatKey, ImageSpaceModifier,
    ImageSpaceTrackRow,
};
pub use records::item::{ContainerEntry, Item, ItemKind};
pub use records::landscape::{
    AlphaLayer, BaseLayer, ColorGrid, HeightGrid, Landscape, LandscapeFlags, NormalGrid, Quadrant,
    VertexWeight,
};
pub use records::leveled_item::{LeveledItem, LeveledItemEntry};
pub use records::message::Message;
pub use records::package::{Package, PackageLocation};
pub use records::parameter_data::{
    ImageSpaceFirst, ImageSpaceGrade, ImageSpaceParameterData, ImageSpaceParameters,
    ImageSpaceQuad, ImageSpaceTriple,
};
pub use records::perk::Perk;
pub use records::quest::{Quest, QuestObjective, QuestStage};
pub use records::race::{Race, RacePart};
pub use records::reference::{EnableParent, LockData, Reference, Teleport};
pub use records::region::{Region, RegionPoint, RegionShape};
pub use records::script::{Script, ScriptHeader, ScriptReference, ScriptVariable};
pub use records::settings::{GameSetting, GameSettingKind, GameSettingValue, Global, GlobalKind};
pub use records::textures::{LandTexture, TextureSet};
pub use records::voice_type::VoiceType;
pub use records::weather::{Weather, WeatherSound};
pub use records::weather_types::{
    CloudLayerColors, CloudLayerSpeeds, CloudTextures, ImageSpaceModifiers,
    PrecipitationThresholds, WeatherColors, WeatherData, WeatherFog, WeatherSlot,
};
pub use records::{
    Cell, CellGrid, CellLighting, CollectionPlacement, Named, Static, StaticCollection,
    StaticCollectionPart, Worldspace,
};
pub use rotation::Rotation;
pub use signature::RecordKind;
pub use transform::Transform;

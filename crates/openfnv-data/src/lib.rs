#![deny(unsafe_code)]

//! Typed records decoded from ESM/ESP subrecords.
//!
//! The container layer exposes raw signatures and payloads. This crate turns
//! the subset needed by the world layer into concrete forms. It does not own
//! runtime state; arenas and references belong to `openfnv-world`.

mod bytes;
mod controls;
mod error;
mod field;
mod inventory_stack;
mod records;
mod rotation;
mod signature;
mod transform;

#[cfg(test)]
mod tests;

pub use controls::DisabledControls;
pub use error::{DataError, Result, SizeMismatch};
pub use field::RecordField;
pub use inventory_stack::{InventoryItemState, InventoryStackCore};
pub use openfnv_core::{
    Acceleration, ByteRgba, Degrees, Direction, Extents, GameTime, GameUnits, GameUnitsPerSecond,
    Offset, PlanarDirection, Position, Radians, Seconds, TextureCoordinate, Velocity,
};
pub use records::actor_base::{
    ActorAttachments, ActorAttributes, ActorBase, ActorConfiguration, ActorCreature, ActorFaction,
    ActorFactionRank, ActorIdentity, ActorRelations, ActorSkill, ActorSkillValues,
};
pub use records::actor_value::ActorValue;
pub use records::appearance::{Eyes, Hair};
pub use records::armor_addon::ArmorAddon;
pub use records::class::{Class, ClassData};
pub use records::climate::{Climate, ClimateChance, ClimateTiming, ClimateWeather, SunTextures};
pub use records::dialogue::{DialogueCondition, DialogueInfo, DialogueResponseLine, DialogueTopic};
pub use records::faction::{
    Faction, FactionRank, FactionReaction, FactionRelation, FactionRelationModifier,
};
pub use records::form_list::FormList;
pub use records::image_space::{
    ImageSpace, ImageSpaceColorKey, ImageSpaceColumn, ImageSpaceFloatKey, ImageSpaceKeyTime,
    ImageSpaceModifier, ImageSpaceTrackRow,
};
pub use records::item::{ContainerEntry, ContainerEntryValues, Item, ItemKind, ItemStats};
pub use records::landscape::{
    AlphaLayer, AlphaLayerCoverage, BaseLayer, ColorGrid, HeightGrid, Landscape, LandscapeFlags,
    NormalGrid, Quadrant, QuadrantStart, VertexWeight,
};
pub use records::leveled_item::{LeveledItem, LeveledItemEntry, LeveledItemEntryValues};
pub use records::message::Message;
pub use records::parameter_data::{
    ImageSpaceBlocks, ImageSpaceFirst, ImageSpaceGrade, ImageSpaceParameterData,
    ImageSpaceParameters, ImageSpaceQuad, ImageSpaceTriple,
};
pub use records::perk::Perk;
pub use records::quest::{Quest, QuestObjective, QuestStage};
pub use records::race::{Race, RacePart};
pub use records::reference::{
    EnableParent, EnableParentState, LockData, Reference, ReferenceMetadata, Teleport,
};
pub use records::region::{Region, RegionPoint, RegionShape};
pub use records::script::{Script, ScriptHeader, ScriptReference, ScriptVariable};
pub use records::settings::{
    GameSetting, GameSettingKind, GameSettingValue, Global, GlobalData, GlobalKind,
};
pub use records::textures::{LandTexture, TextureSet};
pub use records::voice_type::VoiceType;
pub use records::weather::{
    CloudLayerCount, Weather, WeatherIdentity, WeatherSkyColors, WeatherSound, WeatherSoundCategory,
};
pub use records::weather_types::{
    CloudLayerColors, CloudLayerSpeeds, CloudTextures, ImageSpaceModifiers,
    PrecipitationThresholds, WeatherColors, WeatherData, WeatherFog, WeatherSlot,
};
pub use records::{
    Cell, CellDirectionalLight, CellFogPlanes, CellGrid, CellLighting, CellOwnership,
    CollectionPlacement, Named, Static, StaticCollection, StaticCollectionPart, Worldspace,
    WorldspaceInheritance,
};
pub use rotation::Rotation;
pub use signature::RecordKind;
pub use transform::Transform;

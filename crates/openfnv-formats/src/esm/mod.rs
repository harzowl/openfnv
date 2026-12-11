//! ESM/ESP container and record model.
//!
//! [`Plugin`] owns the file bytes and builds an index of groups and record
//! headers in one pass. Callers look records up by file-local [`crate::FormId`]
//! and receive an owned [`Record`]. [`LoadOrder`] validates masters and
//! converts those IDs to load-order-local [`ResolvedFormId`] values.
//!
//! The reader covers the first slice: `WRLD`, `CELL`, `LAND`, `REFR`, `STAT`,
//! `MSTT`, `SCOL`, `LTEX`, and `TXST`. Other signatures are indexed but not
//! parsed, so they can be skipped without desynchronising the stream.

mod bytes;
mod compression;
mod error;
mod game_string;
mod group;
mod load_order;
mod plugin;
mod records;
mod signature;
mod subrecords;

pub use error::{FormatError, Result};
pub use game_string::GameString;
pub use group::{Group, GroupKind, GroupLabel};
pub use load_order::{FormIdPolicy, LoadOrder, ResolvedFormId, Winner, WinnerMap};
pub use plugin::{Plugin, PluginHeader, RecordInfo};
pub use records::{
    AmmoEffect, Cell, CellGrid, Climate, ClimateTiming, ClimateWeather, CollectionPartPlacement,
    Condition, ConditionComparison, ConditionValue, Container, ContainerItem, Creature,
    EnableParent, EncounterZone, Global, Ingestible, IngestibleEffect, Landscape,
    LandscapeAlphaLayer, LandscapeData, LandscapeLayer, LandscapeTexture, LeveledItem,
    LeveledItemEntry, MagicEffect, MapMarker, MovableStatic, Npc, ObjectBounds,
    PARENT_USE_WATER_DATA, Record, Reference, ReferencePlacement, ReferenceTeleport, Region,
    RegionData, RegionDataType, RegionGrass, RegionPayload, RegionPoint, RegionShape, Static,
    StaticCollection, StaticCollectionPart, TextureSet, Vector3, WRLD_NO_LOD_WATER, WaterColor,
    WaterType, Weapon, Weather, WeatherColor, WeatherColors, WeatherFog, WeatherTime, Worldspace,
};
pub use signature::{RecordFlags, Signature};

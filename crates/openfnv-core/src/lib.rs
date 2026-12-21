#![deny(unsafe_code)]

//! Identity and storage shared by the engine.
//!
//! The core owns runtime identity, generational handles and the ordered arenas
//! that back the game state. It has no Bevy, format or middleware dependency.

mod arena;
mod color;
mod form_id;
mod geometry;
mod jobs;
mod units;
mod vector;

pub use arena::{Arena, ArenaEntry, ArenaValue, Handle};
pub use color::{ByteRgba, Rgb, Rgba};
pub use form_id::{FormId, ObjectId, PluginId, ResolvedFormId};
pub use geometry::{
    AxisAngle, Quaternion, RotationComponents, RotationMatrix, RotationRow, TransformMatrix,
    TransformRow, Triangle,
};
pub use jobs::{
    CancelToken, JobCounters, JobOutcome, JobPhase, JobPolicy, JobResponse, JobService, JobStatus,
    KeyedService, WindowError, WindowKey, WindowResponse, WindowResult, WindowSpec,
};
pub use units::{Degrees, GameTime, GameUnits, GameUnitsPerSecond, Radians, Seconds};
pub use vector::{
    Acceleration, Basis, Direction, Extents, Offset, PlanarDirection, Position, TextureCoordinate,
    Velocity,
};

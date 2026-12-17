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

pub use arena::{Arena, Handle};
pub use color::{ByteRgba, Rgb, Rgba};
pub use form_id::{FormId, ObjectId, PluginId, ResolvedFormId};
pub use geometry::{
    Quaternion, RotationMatrix, RotationRow, TransformMatrix, TransformRow, Triangle,
};
pub use jobs::{
    CancelToken, DEFAULT_MAX_RETRIES, DEFAULT_RESPONSE_QUEUE, JobOutcome, JobPhase, JobResponse,
    JobService, JobStatus, KeyedService, WindowError, WindowKey, WindowResponse,
};
pub use units::{Degrees, GameTime, GameUnits, GameUnitsPerSecond, Radians, Seconds};
pub use vector::{
    Acceleration, Direction, Extents, Offset, PlanarDirection, Position, TextureCoordinate,
    Velocity,
};

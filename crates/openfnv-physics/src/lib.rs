#![deny(unsafe_code)]

//! Fixed-step physics, the packed collision filter and the Rapier world.
//!
//! Rapier is behind project types; the world, game and host crates never see
//! Rapier handles.

mod character;
mod clock;
mod filter;
mod query;
mod terrain;
mod world;

#[cfg(test)]
mod tests;

pub use character::{
    Character, CharacterConfig, CharacterState, DEFAULT_HALF_EXTENTS, EYE_LEVEL, GRAVITY,
    HAVOK_UNIT, MAX_SLOPE_COSINE, STEP_HEIGHT,
};
pub use clock::{PhysicsClock, StepPlan};
pub use filter::{CollisionFilter, GroupFilter};
pub use query::{RayHit, SweepHit};
pub use world::{BodyHandle, PhysicsWorld};

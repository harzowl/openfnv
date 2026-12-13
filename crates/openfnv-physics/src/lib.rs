#![deny(unsafe_code)]

//! Fixed-step physics, the packed collision filter and the Rapier world.
//!
//! Rapier is behind project types; the world, game and host crates never see
//! Rapier handles.

mod character;
mod clock;
mod filter;
mod terrain;
mod world;

#[cfg(test)]
mod tests;

pub use character::{Character, CharacterConfig, CharacterState};
pub use clock::{PhysicsClock, StepPlan};
pub use filter::{CollisionFilter, GroupFilter};
pub use terrain::terrain_collider;
pub use world::{BodyHandle, PhysicsWorld};

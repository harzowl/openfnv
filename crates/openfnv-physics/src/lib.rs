#![deny(unsafe_code)]

//! Fixed-step physics, the packed collision filter and the Rapier world.
//!
//! Rapier is behind project types; the world, game and host crates never see
//! Rapier handles.

mod character;
mod character_contact;
mod character_move;
mod clock;
mod filter;
mod query;
mod terrain;
mod triangle_contact;
mod world;

#[cfg(test)]
mod tests;

pub use character::{Character, CharacterConfig, CharacterState};
pub use clock::{PhysicsClock, StepPlan};
pub use filter::{CollisionFilter, GroupFilter};
pub use query::{RayHit, SweepHit};
pub use world::{BodyHandle, PhysicsWorld};

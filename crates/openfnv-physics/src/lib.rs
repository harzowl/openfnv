#![deny(unsafe_code)]

//! Fixed-step physics, the packed collision filter and the Rapier world.
//!
//! Rapier is behind project types; the world, game and host crates never see
//! Rapier handles.

mod clock;
mod filter;
mod world;

#[cfg(test)]
mod tests;

pub use clock::{PhysicsClock, StepPlan};
pub use filter::{CollisionFilter, GroupFilter};
pub use world::{BodyHandle, PhysicsWorld};

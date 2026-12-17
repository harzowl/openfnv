#![deny(unsafe_code)]

//! Shared bounded model cache, transform placement and static collision extraction.
//!
//! Rendering and physics both consume NIF models through this crate so each
//! model is parsed once per shared cache and collision geometry does not depend
//! on the Bevy renderer.

mod cache;
pub mod collision;
pub mod transform;

pub use cache::{Model, ModelCache};
pub use collision::shapes::{LocalColliders, LocalShape};
pub use collision::{
    ColliderShape, CollisionCache, StaticCollider, colliders_for_reference, static_colliders,
    static_colliders_around, static_colliders_around_cached, static_colliders_around_cancellable,
};
pub use transform::{
    multiply, place_mesh, place_scene, place_scene_with_transform, placement_transform,
    pose_rotation, reference_transform,
};

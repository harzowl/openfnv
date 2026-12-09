#![deny(unsafe_code)]

//! Engine plugins: windowing, rendering, physics, and shared platform setup.

use std::path::PathBuf;

use bevy::prelude::*;

pub mod convert;
mod physics;
mod render;

pub use convert::{
    AssetConversion, AssetSourceResource, ConversionPlugin, ConvertedEntity, ConvertedMaterial,
    ConvertedMesh, ConvertedNif, ConvertedQuadrant, ConvertedTerrain, LandscapeTextures,
    SurfaceState, TextureUse, image_from_dds, spawn_converted_nif, to_bevy, to_bevy_euler_rotation,
    to_bevy_rotation, to_bevy_transform,
};
pub use physics::{
    CharacterBody, CharacterCollider, CharacterControllerSettings, CharacterHandles,
    CharacterMovement, ColliderHandle, CollisionLayer, DEFAULT_HZ, GamePhysics, PhysicsConfig,
    PhysicsPlugin, PhysicsSet, move_character, terrain_collider,
};
pub use render::{
    CellOverlay, DebugToggles, FirstPersonCamera, RenderPlaceholder, RenderShellPlugin,
};

/// The game-data directory resolved at startup.
#[derive(Debug, Clone, Resource)]
pub struct DataDirectory {
    /// The directory path.
    pub path: PathBuf,
}

/// Registers engine-level systems.
pub struct EnginePlugin;

impl Plugin for EnginePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, log_ready);
    }
}

fn log_ready(data_dir: Res<DataDirectory>) {
    info!(path = %data_dir.path.display(), "engine ready");
}

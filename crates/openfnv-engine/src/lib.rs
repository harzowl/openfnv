#![deny(unsafe_code)]

//! Engine plugins: windowing, rendering, physics, and shared platform setup.

use std::path::PathBuf;

use bevy::prelude::*;

pub mod convert;
mod physics;
mod render;
mod world;

pub use convert::{
    AssetConversion, AssetSourceResource, ConversionPlugin, ConvertedEntity, ConvertedMaterial,
    ConvertedMesh, ConvertedNif, ConvertedQuadrant, ConvertedTerrain, DEFAULT_LAND_TEXTURE,
    LandscapeTextures, PreparedNif, PreparedTextures, SurfaceState, TerrainAssets,
    TerrainExtension, TerrainMaterial, TerrainParams, TextureUse, image_from_dds,
    mesh_from_indices, mesh_from_indices_with_skirts, mesh_from_indices_with_skirts_and_uv1,
    open_nif, prepare_nif, spawn_converted_nif, terrain_indices, to_bevy, to_bevy_euler_rotation,
    to_bevy_rotation, to_bevy_transform,
};
pub use physics::{
    CharacterBody, CharacterCollider, CharacterControllerSettings, CharacterHandles,
    CharacterMovement, ColliderHandle, CollisionLayer, DEFAULT_HZ, GamePhysics, PhysicsConfig,
    PhysicsPlugin, PhysicsSet, move_character, terrain_collider,
};
pub use render::{
    ActorHud, CellOverlay, ContainerOverlay, CrosshairState, DamageNumbers, DamagePopup,
    DebugToggles, FirstPersonCamera, HudOverlay, InventoryOverlay, ItemHoverOverlay,
    RenderPlaceholder, RenderShellPlugin, SkyPalette, SkyValues, SkyWeather, WeatherSnapshot,
};
pub use world::{CellRingSettings, DEFAULT_RING_RADIUS, MAX_RING_RADIUS, MIN_RING_RADIUS};

/// The Fallout: New Vegas game-data directory resolved at startup.
#[derive(Debug, Clone, Resource)]
pub struct GameDataDirectory {
    /// The directory path.
    pub path: PathBuf,
}

/// The OpenFNV-owned data directory for logs, profiles, and screenshots.
#[derive(Debug, Clone, Resource)]
pub struct OpenFnvDataDirectory {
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

fn log_ready(game_data: Res<GameDataDirectory>, data: Res<OpenFnvDataDirectory>) {
    info!(
        game_data = %game_data.path.display(),
        data = %data.path.display(),
        "engine ready"
    );
}

//! Door activation and the cell transition it performs.

use std::collections::BTreeMap;
use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{AssetSourceResource, SkyWeather, to_bevy, to_bevy_euler_rotation};
use openfnv_formats::nif::Vector3 as NifVector3;
use tracing::{info, warn};

use super::super::PluginLoadOrder;
use super::super::query;
use super::super::target::{CellCoord, CellTarget};
use super::stream::CellRingState;
use super::{AssetWorld, CellOutput, CellRingSettings, LoadSources, lod, region, stream, weather};
use crate::doors::DoorActivation;
use crate::player::Player;

/// Read-only resources that survive a transition.
#[derive(SystemParam)]
pub(super) struct TransitionWorld<'w> {
    /// Full-detail ring settings.
    ring: Res<'w, CellRingSettings>,

    /// The synchronous asset source.
    source: Option<Res<'w, AssetSourceResource>>,

    /// The validated load order.
    order: Option<Res<'w, PluginLoadOrder>>,
}

impl TransitionWorld<'_> {
    /// Builds the loader sources for the base plugin.
    fn sources(&self) -> Option<LoadSources<'_>> {
        let order = self.order.as_deref()?;
        let source = self.source.as_deref()?;
        let plugin = order.order.plugins().first()?;

        Some(LoadSources::new(
            plugin,
            &order.order,
            source.source.as_ref(),
        ))
    }
}

/// Mutable state replaced by a transition.
#[derive(SystemParam)]
pub(super) struct TransitionState<'w> {
    /// The cell target used by later streams.
    target: ResMut<'w, CellTarget>,

    /// The loaded ring or interior.
    state: ResMut<'w, CellRingState>,

    /// Render sky.
    sky: ResMut<'w, SkyWeather>,

    /// Queued LOD chunks.
    lod_pending: ResMut<'w, lod::LodPending>,

    /// LOD crossfade state.
    lod_transition: ResMut<'w, lod::LodTransition>,
}

/// Asset and spawn resources the destination load writes.
#[derive(SystemParam)]
pub(super) struct TransitionScene<'w> {
    /// Conversion caches and spawn resources.
    output: CellOutput<'w>,

    /// Bevy asset collections.
    assets: AssetWorld<'w>,
}

/// Loads a door's destination cell and places the player at the `XTEL` pose.
pub(super) fn activate_doors(
    mut commands: Commands,
    mut activations: MessageReader<DoorActivation>,
    world: TransitionWorld,
    mut state: TransitionState,
    mut scene: TransitionScene,
    chunks: Query<Entity, With<lod::LodChunk>>,
    mut players: Query<(&mut Player, &mut Transform)>,
) {
    for activation in activations.read() {
        let Some(sources) = world.sources() else {
            return;
        };
        let Some(destination) =
            query::teleport_destination(sources.order, sources.plugin, &activation.teleport)
        else {
            warn!(door = %activation.label, "door destination could not be resolved");

            continue;
        };

        switch_cell(
            &mut commands,
            &world,
            &destination,
            &mut scene,
            &mut state,
            &chunks,
        );
        place_player(&mut scene.output, &mut players, activation);

        info!(
            reference = ?activation.reference,
            door = %activation.label,
            cell = destination.cell.editor_id.as_deref().unwrap_or("<unnamed>"),
            "door transition"
        );
    }
}

/// Replaces the loaded cells with the destination and updates world state.
fn switch_cell(
    commands: &mut Commands,
    world: &TransitionWorld<'_>,
    destination: &query::TeleportDestination,
    scene: &mut TransitionScene<'_>,
    state: &mut TransitionState<'_>,
    chunks: &Query<Entity, With<lod::LodChunk>>,
) {
    let Some(sources) = world.sources() else {
        return;
    };

    detach_current(
        commands,
        &mut scene.output,
        &mut state.state,
        &mut state.lod_pending,
        &mut state.lod_transition,
        chunks,
    );

    let worldspace = destination.worldspace.as_ref();
    state.state.space = Some(destination.cell.space);
    state.state.center = destination.cell.space.coord();
    state.state.radius = world
        .ring
        .radius
        .clamp(super::ring::MIN_RADIUS, super::ring::MAX_RADIUS);

    load_destination(commands, &sources, destination, scene, &mut state.state);
    state.state.lod_center = None;
    weather::apply_for_cell(&sources, &destination.cell, worldspace, &mut state.sky);
    commands.insert_resource(region::RegionCatalog::build(
        sources.order,
        sources.plugin,
        worldspace,
    ));
    super::describe_cell(commands, &destination.cell);
    update_target(&mut state.target, destination);
}

/// Loads the destination as an interior or as a new exterior ring.
fn load_destination(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    destination: &query::TeleportDestination,
    scene: &mut TransitionScene<'_>,
    state: &mut CellRingState,
) {
    let worldspace = destination.worldspace.as_ref();

    if destination.cell.space.is_interior() {
        super::load_interior(
            commands,
            sources,
            &destination.cell,
            &mut scene.output,
            &mut scene.assets,
            state,
        );

        return;
    }

    prepare_worldspace(sources, state, worldspace);
    super::load_ring(
        commands,
        sources,
        &destination.cell,
        worldspace,
        &mut scene.output,
        &mut scene.assets,
        state,
    );
    state.drawn = state.loaded.keys().copied().collect();
}

/// Rebuilds the cell index when the target worldspace changes.
fn prepare_worldspace(
    sources: &LoadSources<'_>,
    state: &mut CellRingState,
    worldspace: Option<&openfnv_formats::esm::Worldspace>,
) {
    let worldspace_id = worldspace.map(|worldspace| worldspace.form_id);

    if state.cells.is_some() && state.worldspace == worldspace_id {
        return;
    }

    state.cells = worldspace
        .and_then(|worldspace| query::CellIndex::build(sources.plugin, Some(worldspace)).ok())
        .map(Arc::new);
    state.worldspace = worldspace_id;
}

/// Despawns the loaded and queued cells before the destination loads.
fn detach_current(
    commands: &mut Commands,
    output: &mut CellOutput,
    state: &mut CellRingState,
    lod_pending: &mut lod::LodPending,
    lod_transition: &mut lod::LodTransition,
    chunks: &Query<Entity, With<lod::LodChunk>>,
) {
    if let Some(interior) = state.interior.take() {
        stream::unload_cell(commands, output, &BTreeMap::new(), interior, None);
    }

    let coords: Vec<CellCoord> = state.loaded.keys().copied().collect();

    for coord in coords {
        let Some(cell) = state.loaded.remove(&coord) else {
            continue;
        };
        stream::unload_cell(commands, output, &state.loaded, cell, Some(coord));
    }

    for (coord, cell) in std::mem::take(&mut state.pending) {
        stream::unload_pending(commands, output, &state.loaded, cell, Some(coord));
    }

    for entity in chunks {
        commands.entity(entity).despawn();
    }

    lod_pending.clear();
    *lod_transition = lod::LodTransition::default();
    state.drawn.clear();
    state.drawn_revision += 1;
    state.center = None;
    state.lod_center = None;
}

/// Places the capsule and view at the door's `XTEL` position and rotation.
fn place_player(
    output: &mut CellOutput,
    players: &mut Query<(&mut Player, &mut Transform)>,
    activation: &DoorActivation,
) {
    let movement = *output.movement;
    let arrival = to_bevy(NifVector3::new(
        activation.teleport.position.x,
        activation.teleport.position.y,
        activation.teleport.position.z,
    ));
    let rotation = to_bevy_euler_rotation(NifVector3::new(
        activation.teleport.rotation.x,
        activation.teleport.rotation.y,
        activation.teleport.rotation.z,
    ));
    let (yaw, _, _) = rotation.to_euler(EulerRot::YXZ);
    let position = arrival + Vec3::Y * (movement.capsule_radius + movement.capsule_half_height);

    let Ok((mut player, mut transform)) = players.single_mut() else {
        return;
    };

    player.position = position;
    player.yaw = yaw;
    player.pitch = 0.0;
    player.vertical_velocity = 0.0;
    player.grounded = false;

    if !output
        .physics
        .teleport_character(player.body, player.collider, position)
    {
        warn!("player body was missing during a door transition");
    }

    transform.translation = position + Vec3::Y * movement.eye_offset();
    transform.rotation = Quat::from_rotation_y(yaw);
    output.spawn.position = position;
}

/// Makes the destination cell the current target for later streams.
fn update_target(target: &mut CellTarget, destination: &query::TeleportDestination) {
    if let Some(worldspace) = &destination.worldspace
        && let Some(editor_id) = &worldspace.editor_id
    {
        target.worldspace = editor_id.as_str().to_string();
    }

    if let Some(editor_id) = &destination.cell.editor_id {
        target.cell.clone_from(editor_id);
    }
}

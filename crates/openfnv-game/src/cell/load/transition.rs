//! Door activation and the cell transition it performs.

mod target;

use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_engine::{AssetSourceResource, SkyWeather, to_bevy, to_bevy_euler_rotation};
use openfnv_formats::nif::Vector3 as NifVector3;
use tracing::{info, warn};

use target::load_transition_ring;

use super::super::CellReloadRequest;
use super::super::PluginLoadOrder;
use super::super::query;
use super::super::target::{CellCoord, CellTarget};
use super::stream::CellRingState;
use super::{AssetWorld, CellOutput, CellRingSettings, LoadSources, lod, region, stream, weather};
use crate::doors::DoorActivation;
use crate::leveled::LeveledSeed;
use crate::pickup::PickedUpItems;
use crate::player::Player;
use crate::player::PlayerLevel;

/// Read-only resources that survive a transition.
#[derive(SystemParam)]
pub(super) struct TransitionWorld<'w> {
    /// Full-detail ring settings.
    ring: Res<'w, CellRingSettings>,

    /// The synchronous asset source.
    source: Option<Res<'w, AssetSourceResource>>,

    /// The validated load order.
    order: Option<Res<'w, PluginLoadOrder>>,

    /// Current player level for leveled lists.
    level: Res<'w, PlayerLevel>,

    /// Session seed for leveled-list rolls.
    leveled_seed: Res<'w, LeveledSeed>,

    /// References the player has already taken.
    picked_up: Res<'w, PickedUpItems>,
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
            &self.picked_up,
            self.level.level,
            self.leveled_seed.value,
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

    /// Cells waiting for budgeted release.
    retiring: ResMut<'w, stream::RetiringCells>,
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
            &destination.cell,
            destination.worldspace.as_ref(),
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

/// Reloads the saved target cell and places the player before play resumes.
pub(super) fn reload_cells(
    mut requests: MessageReader<CellReloadRequest>,
    mut commands: Commands,
    mut scene: TransitionScene,
    world: TransitionWorld,
    mut state: TransitionState,
    mut players: Query<(&mut Player, &mut Transform)>,
    chunks: Query<Entity, With<lod::LodChunk>>,
) {
    for request in requests.read() {
        let Some(sources) = world.sources() else {
            return;
        };
        let worldspace = super::startup::target_worldspace(sources.plugin, &request.target);
        let cell = if request.interior {
            super::startup::locate_cell(sources.plugin, &request.target)
        } else {
            worldspace.as_ref().and_then(|worldspace| {
                query::find_cell_at(
                    sources.plugin,
                    Some(worldspace),
                    CellCoord::from_world(request.position),
                )
                .ok()
                .flatten()
            })
        };
        let Some(cell) = cell else {
            warn!(cell = %request.target.cell, "saved cell could not be located");

            continue;
        };

        switch_cell(
            &mut commands,
            &world,
            &cell,
            worldspace.as_ref(),
            &mut scene,
            &mut state,
            &chunks,
        );
        *state.target = request.target.clone();
        place_at(
            &mut scene.output,
            &mut players,
            request.position,
            request.yaw,
            request.pitch,
        );
        info!(
            cell = cell.editor_id.as_deref().unwrap_or("<unnamed>"),
            "save cell loaded"
        );
    }
}

/// Replaces the loaded cells with the destination and updates world state.
fn switch_cell(
    commands: &mut Commands,
    world: &TransitionWorld<'_>,
    cell: &query::LocatedCell,
    worldspace: Option<&openfnv_formats::esm::Worldspace>,
    scene: &mut TransitionScene<'_>,
    state: &mut TransitionState<'_>,
    chunks: &Query<Entity, With<lod::LodChunk>>,
) {
    let Some(sources) = world.sources() else {
        return;
    };

    detach_current(
        commands,
        &mut state.retiring,
        &mut state.state,
        &mut state.lod_pending,
        &mut state.lod_transition,
        chunks,
    );

    state.state.space = Some(cell.space);
    state.state.center = cell.space.coord();
    state.state.radius = world
        .ring
        .radius
        .clamp(super::ring::MIN_RADIUS, super::ring::MAX_RADIUS);

    load_destination(
        commands,
        &sources,
        worldspace,
        cell,
        scene,
        &mut state.state,
    );
    state.state.lod_center = None;
    weather::apply_for_cell(&sources, cell, worldspace, &mut state.sky);
    commands.insert_resource(region::RegionCatalog::build(
        sources.order,
        sources.plugin,
        worldspace,
    ));
    super::overlay::describe_cell(commands, cell);
    update_target(&mut state.target, cell, worldspace);
}

/// Loads the destination as an interior or as a new exterior ring.
fn load_destination(
    commands: &mut Commands,
    sources: &LoadSources<'_>,
    worldspace: Option<&openfnv_formats::esm::Worldspace>,
    cell: &query::LocatedCell,
    scene: &mut TransitionScene<'_>,
    state: &mut CellRingState,
) {
    if cell.space.is_interior() {
        super::load_interior(
            commands,
            sources,
            cell,
            &mut scene.output,
            &mut scene.assets,
            state,
        );

        return;
    }

    prepare_worldspace(sources, state, worldspace);
    load_transition_ring(
        cell,
        worldspace,
        commands,
        sources,
        &mut scene.output,
        &mut scene.assets,
        state,
    );
    state.mark_loaded();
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
    retiring: &mut stream::RetiringCells,
    state: &mut CellRingState,
    lod_pending: &mut lod::LodPending,
    lod_transition: &mut lod::LodTransition,
    chunks: &Query<Entity, With<lod::LodChunk>>,
) {
    if let Some(interior) = state.interior.take() {
        retiring.push(commands, interior);
    }

    let coords: Vec<CellCoord> = state.loaded.keys().copied().collect();

    for coord in coords {
        let Some(cell) = state.loaded.remove(&coord) else {
            continue;
        };
        retiring.push(commands, cell);
    }

    for (_, cell) in std::mem::take(&mut state.pending) {
        if let Some(cell) = cell.into_loaded() {
            retiring.push(commands, cell);
        }
    }

    for entity in chunks {
        commands.entity(entity).despawn();
    }

    lod_pending.clear();
    *lod_transition = lod::LodTransition::default();
    state.terrain_drawn.clear();
    state.object_drawn.clear();
    state.fade_done.clear();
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

    place_at(output, players, position, yaw, 0.0);
}

/// Places the capsule and view at an explicit pose.
fn place_at(
    output: &mut CellOutput,
    players: &mut Query<(&mut Player, &mut Transform)>,
    position: Vec3,
    yaw: f32,
    pitch: f32,
) {
    let movement = *output.movement;
    let Ok((mut player, mut transform)) = players.single_mut() else {
        return;
    };

    player.position = position;
    player.yaw = yaw;
    player.pitch = pitch;
    player.vertical_velocity = 0.0;
    player.grounded = false;

    if !output
        .physics
        .teleport_character(player.body, player.collider, position)
    {
        warn!("player body was missing during a cell transition");
    }

    transform.translation = position + Vec3::Y * movement.eye_offset();
    transform.rotation = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
    output.spawn.position = position;
}

/// Makes the destination cell the current target for later streams.
fn update_target(
    target: &mut CellTarget,
    cell: &query::LocatedCell,
    worldspace: Option<&openfnv_formats::esm::Worldspace>,
) {
    if let Some(worldspace) = worldspace
        && let Some(editor_id) = &worldspace.editor_id
    {
        target.worldspace = editor_id.as_str().to_string();
    }

    if let Some(editor_id) = &cell.editor_id {
        target.cell.clone_from(editor_id);
    }
}

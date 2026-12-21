//! Runtime placed-actor assembly, skeletal posing and CPU skinning.

use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_core::{FormId, TransformMatrix};
use openfnv_formats_nif::SceneNode;
use openfnv_models::{ActorPartKind, Model};

use crate::material::world::WorldMaterial;
use crate::{GameAssets, SessionHost};

mod build;
mod pose;

/// Published lip-speaking state consumed by runtime actor faces.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq)]
pub struct SpeechFace {
    /// Reference form currently speaking, when any.
    pub speaker: Option<FormId>,

    /// Mouth-open amount in `0..=1`, sampled from the active lip clip.
    pub mouth_open: f32,
}

/// Deferred-cell revision and world allocation captured for actor invalidation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ActorSceneRevision {
    /// Deferred-cell payload revision of the session.
    revision: u64,

    /// Identity of the session world allocation.
    world: usize,
}

impl ActorSceneRevision {
    /// Captures the session revision and world allocation identity.
    const fn new(revision: u64, world: usize) -> Self {
        Self { revision, world }
    }
}

/// Identifies the loaded cell and world revision used to build actors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ActorSceneKey {
    /// Active cell FormID.
    cell: FormId,

    /// Deferred-cell revision and world allocation identity.
    revision: ActorSceneRevision,
}

/// Spawned mesh entity handle for one actor part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ActorPartEntity {
    /// Spawned mesh entity handle.
    entity: Entity,
}

impl ActorPartEntity {
    /// Wraps a spawned part entity handle.
    const fn new(entity: Entity) -> Self {
        Self { entity }
    }

    /// Returns the spawned part entity handle.
    pub(super) const fn entity(self) -> Entity {
        self.entity
    }
}

/// Source model and mesh reference for one actor part.
pub(super) struct ActorPartSource {
    /// Parsed model containing the source mesh and bind nodes.
    pub(super) model: Arc<Model>,

    /// Index of the source mesh in the model scene.
    pub(super) mesh_index: usize,

    /// Whether this face part follows the lower-jaw mouth opening.
    pub(super) lower_jaw: bool,
}

impl ActorPartSource {
    /// Builds the source mesh reference for one actor part.
    fn new(model: Arc<Model>, mesh_index: usize, lower_jaw: bool) -> Self {
        Self {
            model,
            mesh_index,
            lower_jaw,
        }
    }
}

/// One actor part mesh and the assets it owns.
pub(super) struct ActorPart {
    /// Actor assembly role of this part.
    pub(super) kind: ActorPartKind,

    /// Mesh entity spawned for this part.
    pub(super) entity: ActorPartEntity,

    /// Bevy mesh asset handle.
    pub(super) mesh_handle: Handle<Mesh>,

    /// Material asset handle.
    pub(super) material_handle: Handle<WorldMaterial>,

    /// Texture asset handle when the part resolved one.
    pub(super) image_handle: Option<Handle<Image>>,

    /// Source model, mesh index and jaw-following flag.
    pub(super) source: ActorPartSource,
}

/// Idle pose phase offset derived from one placed reference.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ActorIdlePhase {
    /// Phase offset in radians.
    phase: f32,
}

impl ActorIdlePhase {
    /// Builds an idle phase offset.
    fn new(phase: f32) -> Self {
        Self { phase }
    }

    /// Returns the idle phase offset in radians.
    pub(super) const fn value(self) -> f32 {
        self.phase
    }
}

/// One spawned placed actor and its presentation state.
pub(super) struct ActorInstance {
    /// Placed reference FormID.
    pub(super) reference: FormId,

    /// Reference model-to-world transform.
    pub(super) transform: TransformMatrix,

    /// Idle phase offset derived from the reference FormID.
    pub(super) phase: ActorIdlePhase,

    /// Canonical skeleton hierarchy used for descendant propagation.
    pub(super) hierarchy: Vec<SceneNode>,

    /// Mesh parts in actor assembly order.
    pub(super) parts: Vec<ActorPart>,
}

/// Runtime actor entity and asset state for the active cell.
#[derive(Resource, Default)]
struct ActorSceneState {
    /// Loaded cell/world identity of `actors`.
    key: Option<ActorSceneKey>,

    /// Spawned actors in reference order.
    actors: Vec<ActorInstance>,
}

/// Asset stores used while syncing runtime actors.
#[derive(SystemParam)]
pub(super) struct ActorAssetStores<'w> {
    /// Mesh assets owned by actor parts.
    pub(super) meshes: ResMut<'w, Assets<Mesh>>,

    /// World-material assets owned by actor parts.
    pub(super) materials: ResMut<'w, Assets<WorldMaterial>>,

    /// Texture assets owned by actor parts.
    pub(super) images: ResMut<'w, Assets<Image>>,
}

/// Installs runtime actor synchronization and pose updates.
pub(crate) struct ActorsPlugin;

impl Plugin for ActorsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpeechFace>()
            .init_resource::<ActorSceneState>()
            .add_systems(Update, (sync_actors, update_actors).chain());
    }
}

/// Rebuilds runtime actor entities when the active cell or world changes.
fn sync_actors(
    mut commands: Commands,
    host: Option<Res<SessionHost>>,
    assets: Option<Res<GameAssets>>,
    mut state: ResMut<ActorSceneState>,
    mut stores: ActorAssetStores<'_>,
) {
    let key = host.as_deref().and_then(actor_scene_key);

    if state.key == key {
        return;
    }

    clear_actors(&mut commands, &mut state, &mut stores);
    state.key = key;

    let (Some(host), Some(assets), Some(key)) = (host.as_deref(), assets.as_deref(), key) else {
        return;
    };
    let Some(session) = host.session.as_ref() else {
        return;
    };

    state.load_cell_actors(&mut commands, assets, session, key.cell, &mut stores);
}

/// Returns the current cell/world identity used to invalidate actors.
fn actor_scene_key(host: &SessionHost) -> Option<ActorSceneKey> {
    let session = host.session.as_ref()?;
    let cell = session.pose()?.cell;
    let world = Arc::as_ptr(&session.world_handle()) as usize;

    Some(ActorSceneKey {
        cell,
        revision: ActorSceneRevision::new(session.cell_payload_revision(), world),
    })
}

/// Despawns actor entities owned by the previous cell.
fn clear_actors(
    commands: &mut Commands,
    state: &mut ActorSceneState,
    stores: &mut ActorAssetStores<'_>,
) {
    for actor in state.actors.drain(..) {
        for part in actor.parts {
            commands.entity(part.entity.entity()).despawn();
            stores.meshes.remove(part.mesh_handle.id());
            stores.materials.remove(part.material_handle.id());

            if let Some(image) = part.image_handle {
                stores.images.remove(image.id());
            }
        }
    }
}

/// Updates every spawned actor to its current idle or dialogue pose.
fn update_actors(
    host: Option<Res<SessionHost>>,
    speech: Option<Res<SpeechFace>>,
    time: Option<Res<Time>>,
    state: Res<ActorSceneState>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    if host
        .as_ref()
        .and_then(|host| host.session.as_ref())
        .is_none()
    {
        return;
    }

    let default_speech = SpeechFace::default();
    let speech = speech.as_deref().unwrap_or(&default_speech);
    let elapsed = time.as_deref().map_or(0.0, |time| time.elapsed_secs());

    for actor in &state.actors {
        actor.update_pose(speech, elapsed, &mut meshes);
    }
}

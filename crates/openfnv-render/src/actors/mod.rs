//! Runtime placed-actor assembly, skeletal posing and CPU skinning.

use std::collections::HashMap;
use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use openfnv_core::{FormId, TransformMatrix};
use openfnv_formats_kf::KfSequence;
use openfnv_formats_nif::SceneNode;
use openfnv_game::{LipWeights, Session};
use openfnv_models::{ActorPartKind, Model, pose_transform};

use crate::material::world::WorldMaterial;
use crate::{GameAssets, SessionHost};

mod build;
mod facegen;
mod morphs;
mod part;
mod pose;
pub(crate) mod rig;

/// Published lip-speaking state consumed by runtime actor faces.
#[derive(Resource, Default, Clone, Copy, Debug, PartialEq)]
pub struct SpeechFace {
    /// Reference form currently speaking, when any.
    pub speaker: Option<FormId>,

    /// Mouth-open amount in `0..=1`, sampled from the active lip clip.
    pub mouth_open: f32,

    /// Per-phoneme and modifier weights sampled from the active lip clip.
    pub weights: LipWeights,
}

/// Identifies the loaded cell and world revision used to build actors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ActorSceneKey {
    /// Active cell FormID.
    cell: FormId,

    /// Deferred-cell payload revision of the session.
    revision: u64,

    /// Identity of the session world allocation.
    world: usize,
}

/// One actor part mesh and the assets it owns.
pub(super) struct ActorPart {
    /// Actor assembly role of this part.
    pub(super) kind: ActorPartKind,

    /// Mesh entity spawned for this part.
    pub(super) entity: Entity,

    /// Bevy mesh asset handle.
    pub(super) mesh_handle: Handle<Mesh>,

    /// Material asset handle.
    pub(super) material_handle: Handle<WorldMaterial>,

    /// Texture asset handle when the part resolved one.
    pub(super) image_handle: Option<Handle<Image>>,

    /// Parsed model containing the source mesh and bind nodes.
    pub(super) model: Arc<Model>,

    /// Index of the source mesh in the model scene.
    pub(super) mesh_index: usize,

    /// Shape-morphed bind-pose positions when a FaceGen `.egm` sidecar applied.
    pub(super) shape_positions: Option<Vec<openfnv_core::Position>>,

    /// Normals recomputed from the shape-morphed positions.
    pub(super) shape_normals: Option<Vec<openfnv_core::Direction>>,

    /// Whether this face part follows the lower-jaw mouth opening.
    pub(super) lower_jaw: bool,

    /// Companion FaceGen speech morphs when the mesh supplies a `.tri` file.
    pub(super) morphs: Option<Arc<morphs::FaceMorphs>>,

    /// Skeleton bone this part attaches to, when it follows one.
    pub(super) bone: Option<String>,
}

/// One spawned placed actor and its presentation state.
pub(super) struct ActorInstance {
    /// Placed reference FormID.
    pub(super) reference: FormId,

    /// Reference model-to-world transform.
    pub(super) transform: TransformMatrix,

    /// Idle phase offset derived from the reference FormID.
    pub(super) phase: f32,

    /// Canonical skeleton hierarchy used for descendant propagation.
    pub(super) hierarchy: Vec<SceneNode>,

    /// Inverse-bind matrix of the head skin bone for attached face parts.
    pub(super) head_inverse_bind: Option<TransformMatrix>,

    /// Mesh parts in actor assembly order.
    pub(super) parts: Vec<ActorPart>,

    /// Fallback idle animation path when no package idle is active.
    pub(super) default_idle: Option<String>,

    /// Walking locomotion clip path used while moving to a package target.
    pub(super) walk_idle: Option<String>,

    /// Animation path currently loaded for this actor.
    pub(super) animation_source: Option<String>,

    /// Parsed animation sequence currently driving this actor.
    pub(super) animation_sequence: Option<Arc<KfSequence>>,

    /// Application time when the current animation started.
    pub(super) animation_start: f32,

    /// Playback speed multiplier for the current animation.
    pub(super) animation_speed: f32,

    /// Whether the current animation loops instead of clamping at its end.
    pub(super) animation_looping: bool,
}

/// Runtime actor entity and asset state for the active cell.
#[derive(Resource, Default)]
struct ActorSceneState {
    /// Loaded cell/world identity of `actors`.
    key: Option<ActorSceneKey>,

    /// Spawned actors in reference order.
    actors: Vec<ActorInstance>,

    /// Parsed KF animation files keyed by archive model path.
    animations: HashMap<String, Option<Arc<KfSequence>>>,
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

    state.actors = build::spawn_cell_actors(&mut commands, assets, session, key.cell, &mut stores);
}

/// Returns the current cell/world identity used to invalidate actors.
fn actor_scene_key(host: &SessionHost) -> Option<ActorSceneKey> {
    let session = host.session.as_ref()?;
    let cell = session.pose()?.cell;
    let world = Arc::as_ptr(&session.world_handle()) as usize;

    Some(ActorSceneKey {
        cell,
        revision: session.cell_payload_revision(),
        world,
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
            commands.entity(part.entity).despawn();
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
    assets: Option<Res<GameAssets>>,
    speech: Option<Res<SpeechFace>>,
    time: Option<Res<Time>>,
    mut state: ResMut<ActorSceneState>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(session) = host.as_ref().and_then(|host| host.session.as_ref()) else {
        return;
    };

    let default_speech = SpeechFace::default();
    let speech = speech.as_deref().unwrap_or(&default_speech);
    let elapsed = time.as_deref().map_or(0.0, |time| time.elapsed_secs());
    let ActorSceneState {
        actors, animations, ..
    } = &mut *state;

    for actor in actors {
        if let Some(transform) = session.actor_world_transform(actor.reference) {
            actor.transform = pose_transform(transform, 1.0);
        }

        update_actor_animation(session, actor, assets.as_deref(), animations, elapsed);
        pose::update_actor(actor, speech, elapsed, &mut meshes);
    }
}

/// Selects and loads the animation clip for one actor this frame.
fn update_actor_animation(
    session: &Session,
    actor: &mut ActorInstance,
    assets: Option<&GameAssets>,
    animations: &mut HashMap<String, Option<Arc<KfSequence>>>,
    elapsed: f32,
) {
    let moving = session.actor_is_moving(actor.reference);
    let desired = if moving {
        actor
            .walk_idle
            .clone()
            .or_else(|| actor.default_idle.clone())
    } else {
        session
            .active_actor_idle_model(actor.reference)
            .or_else(|| actor.default_idle.clone())
    };
    let looping = if moving {
        true
    } else {
        session.active_actor_idle_looping(actor.reference)
    };

    if desired == actor.animation_source && looping == actor.animation_looping {
        return;
    }

    let sequence = desired.as_deref().and_then(|path| {
        animations
            .entry(path.to_string())
            .or_insert_with(|| load_animation(assets, path))
            .clone()
    });
    let speed = if moving {
        actor_animation_speed(session, actor.reference, sequence.as_deref())
    } else {
        1.0
    };

    actor.animation_source = desired;
    actor.animation_sequence = sequence;
    actor.animation_start = elapsed;
    actor.animation_speed = speed;
    actor.animation_looping = looping;
}

/// Computes playback speed that matches a walking clip's authored root speed.
fn actor_animation_speed(
    session: &Session,
    reference: FormId,
    sequence: Option<&KfSequence>,
) -> f32 {
    let walk_speed = session.actor_move_speed(reference);
    let clip_speed = sequence
        .and_then(KfSequence::root_speed)
        .filter(|speed| *speed > f32::EPSILON)
        .unwrap_or(walk_speed);

    if clip_speed > f32::EPSILON {
        walk_speed / clip_speed
    } else {
        1.0
    }
}

/// Loads and parses one KF animation from the shared archives.
fn load_animation(assets: Option<&GameAssets>, path: &str) -> Option<Arc<KfSequence>> {
    let assets = assets?;
    let Some(bytes) = assets.source.read_model(path) else {
        tracing::warn!(animation = path, "actor animation missing");

        return None;
    };

    match openfnv_formats_kf::parse(bytes) {
        Ok(sequence) => Some(Arc::new(sequence)),
        Err(error) => {
            tracing::warn!(animation = path, %error, "actor animation failed to parse");

            None
        }
    }
}

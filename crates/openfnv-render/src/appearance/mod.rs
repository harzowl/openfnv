//! Live 3D character appearance preview rendered to an offscreen target.

use bevy::camera::visibility::RenderLayers;
use bevy::camera::{Exposure, RenderTarget};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use openfnv_core::FormId;
use openfnv_game::{Appearance, OpeningModal};
use openfnv_models::{RaceActorPart, RaceActorPartsExt};

use crate::material::world::WorldMaterial;
use crate::render::sun_light;
use crate::{GameAssets, SessionHost};

mod spawn;

use spawn::spawn_actor;

/// Offscreen preview image width in pixels.
const PREVIEW_WIDTH: u32 = 256;

/// Offscreen preview image height in pixels.
const PREVIEW_HEIGHT: u32 = 320;

/// Render layer used only by the character preview camera and actor meshes.
const PREVIEW_LAYER: usize = 1;

/// Vertical field of view for the preview camera in radians.
const PREVIEW_FOV: f32 = 0.62;

/// Camera distance from the preview actor along the game forward axis.
const PREVIEW_DISTANCE: f32 = 240.0;

/// Camera eye height above the actor's feet in game units.
const PREVIEW_EYE_HEIGHT: f32 = 78.0;

/// Camera look target height in game units.
const PREVIEW_TARGET_HEIGHT: f32 = 64.0;

/// Near plane for the preview camera in game units.
const PREVIEW_NEAR: f32 = 1.0;

/// Far plane for the preview camera in game units.
const PREVIEW_FAR: f32 = 1_000.0;

/// Handle to the offscreen image displayed by the appearance UI.
#[derive(Resource, Clone)]
pub struct AppearancePreviewTarget {
    /// Bevy render-target image filled by the preview camera.
    image: Handle<Image>,
}

impl AppearancePreviewTarget {
    /// Returns the texture handle the UI image node should display.
    #[must_use]
    pub fn image(&self) -> Handle<Image> {
        self.image.clone()
    }
}

/// Preview camera marker.
#[derive(Component)]
pub(crate) struct AppearancePreviewCamera;

/// Draft preview actor sex selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PreviewSex {
    /// Whether the draft race is female.
    female: bool,
}

impl PreviewSex {
    /// Builds the sex selection from the draft race flag.
    const fn new(female: bool) -> Self {
        Self { female }
    }

    /// Returns whether the draft race is female.
    const fn is_female(self) -> bool {
        self.female
    }
}

/// Cached preview actor identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PreviewIdentity {
    /// Draft race form.
    race: FormId,

    /// Draft facial, hair and eye preset selections.
    appearance: Appearance,

    /// Draft race sex selection.
    sex: PreviewSex,
}

/// Race parts, selected hair and eye texture used to build one preview actor.
struct PreviewActor {
    /// Render parts in assembly order.
    parts: Vec<RaceActorPart>,

    /// Eye texture path selected from the race eye-colour list.
    eye_texture: Option<String>,
}

/// Spawned preview actor assets and entities.
#[derive(Resource, Default)]
pub(crate) struct AppearancePreviewState {
    /// Identity currently built for the preview camera.
    built: Option<PreviewIdentity>,

    /// Spawned preview mesh entities.
    entities: Vec<Entity>,

    /// Mesh assets owned by the preview actor.
    meshes: Vec<Handle<Mesh>>,

    /// Material assets owned by the preview actor.
    materials: Vec<Handle<WorldMaterial>>,

    /// Texture assets owned by the preview actor.
    images: Vec<Handle<Image>>,
}

/// Creates the offscreen target, preview camera and layer-scoped light.
pub(crate) fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut state: ResMut<AppearancePreviewState>,
) {
    let image = images.add(Image::new_target_texture(
        PREVIEW_WIDTH,
        PREVIEW_HEIGHT,
        TextureFormat::Rgba8Unorm,
        Some(TextureFormat::Rgba8UnormSrgb),
    ));
    commands.spawn((
        Camera3d::default(),
        Exposure::default(),
        Tonemapping::None,
        DebandDither::Disabled,
        Camera {
            is_active: false,
            order: 1,
            clear_color: Color::srgb(0.035, 0.04, 0.045).into(),
            ..Camera::default()
        },
        RenderTarget::Image(image.clone().into()),
        Projection::Perspective(PerspectiveProjection {
            fov: PREVIEW_FOV,
            near: PREVIEW_NEAR,
            far: PREVIEW_FAR,
            ..PerspectiveProjection::default()
        }),
        preview_camera_transform(),
        RenderLayers::layer(PREVIEW_LAYER),
        AppearancePreviewCamera,
    ));
    commands.spawn((
        sun_light(),
        Transform::from_xyz(90.0, 180.0, -180.0)
            .looking_at(Vec3::new(0.0, PREVIEW_TARGET_HEIGHT, 0.0), Vec3::Y),
        RenderLayers::layer(PREVIEW_LAYER),
    ));

    *state = AppearancePreviewState::default();
    commands.insert_resource(AppearancePreviewTarget { image });
}

/// Returns the fixed camera transform looking at the actor origin.
fn preview_camera_transform() -> Transform {
    Transform::from_xyz(0.0, PREVIEW_EYE_HEIGHT, -PREVIEW_DISTANCE)
        .looking_at(Vec3::new(0.0, PREVIEW_TARGET_HEIGHT, 0.0), Vec3::Y)
}

/// Asset stores touched while rebuilding the preview actor.
#[derive(SystemParam)]
pub(crate) struct PreviewStores<'w> {
    /// Preview mesh assets.
    meshes: ResMut<'w, Assets<Mesh>>,

    /// Preview world-material assets.
    materials: ResMut<'w, Assets<WorldMaterial>>,

    /// Preview texture assets.
    images: ResMut<'w, Assets<Image>>,
}

/// Updates preview visibility and rebuilds the actor when race or sex changes.
pub(crate) fn update(
    mut commands: Commands,
    host: Option<Res<SessionHost>>,
    assets: Option<Res<GameAssets>>,
    mut state: ResMut<AppearancePreviewState>,
    mut cameras: Query<&mut Camera, With<AppearancePreviewCamera>>,
    mut stores: PreviewStores<'_>,
) {
    let host = host.as_deref();
    let identity = host.and_then(active_identity);

    let Ok(mut camera) = cameras.single_mut() else {
        return;
    };

    camera.is_active = identity.is_some();

    let (Some(host), Some(identity)) = (host, identity) else {
        return;
    };
    let Some(assets) = assets else {
        return;
    };

    if state.built == Some(identity) {
        return;
    }

    clear_actor(
        &mut commands,
        &mut state,
        &mut stores.meshes,
        &mut stores.materials,
        &mut stores.images,
    );

    let actor = preview_actor(host, identity);

    spawn_actor(
        &mut commands,
        &assets,
        &actor,
        identity.appearance,
        &mut state,
        &mut stores,
    );
    state.built = Some(identity);
}

/// Reads the draft race and sex when the appearance modal is open.
fn active_identity(host: &SessionHost) -> Option<PreviewIdentity> {
    let modal = host.session.as_ref()?.opening_modal()?;

    match modal {
        OpeningModal::Appearance { modal } => Some(PreviewIdentity {
            race: modal.race,
            appearance: modal.draft,
            sex: PreviewSex::new(modal.sex.is_female()),
        }),
        _ => None,
    }
}

/// Resolves the draft actor's race parts, hair model and eye texture.
fn preview_actor(host: &SessionHost, identity: PreviewIdentity) -> PreviewActor {
    let Some(session) = host.session.as_ref() else {
        return PreviewActor {
            parts: Vec::new(),
            eye_texture: None,
        };
    };
    let world = session.world_handle();
    let world = world
        .read()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut parts = RaceActorPart::for_race(&world, identity.race, identity.sex.is_female());
    let head = parts.head_model().map(str::to_string);

    if let (Some(head), Some(hair_style)) = (head, identity.appearance.hair_style)
        && let Some(part) = RaceActorPart::builder()
            .world(&world)
            .hair_style(hair_style)
            .head_model(&head)
            .build()
    {
        parts.push(part);
    }

    let eye_texture = identity
        .appearance
        .eye_color
        .and_then(|form| world.eyes_by_form(form))
        .and_then(|eyes| eyes.texture.clone());

    PreviewActor { parts, eye_texture }
}

/// Despawns the previous preview actor and releases its owned assets.
fn clear_actor(
    commands: &mut Commands,
    state: &mut AppearancePreviewState,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<WorldMaterial>,
    images: &mut Assets<Image>,
) {
    for entity in state.entities.drain(..) {
        commands.entity(entity).despawn();
    }

    for handle in state.meshes.drain(..) {
        meshes.remove(handle.id());
    }

    for handle in state.materials.drain(..) {
        materials.remove(handle.id());
    }

    for handle in state.images.drain(..) {
        images.remove(handle.id());
    }

    state.built = None;
}

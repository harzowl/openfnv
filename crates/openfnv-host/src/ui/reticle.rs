//! Retail HUD reticle drawn from the shipped crosshair DDS textures.
//!
//! The `template_reticle_center` image is a 64 by 64 texture at x = 2, y = 9
//! inside the 63 by 75 `ReticleCenter` tile, which is centred on the screen
//! with the HUD's three-unit centre offset. The filled texture replaces the
//! default one while an activatable reference is under the reticle.

use crate::ui::{NodeVisibilityQuery, PixelRect, absolute_position};

use bevy::ecs::query::QueryData;
use bevy::ecs::system::SystemParam;
use bevy::prelude::Node as UiNode;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};

use crate::GameAssets;
use crate::console::ConsoleState;
use crate::menu::StartMenu;

/// Default reticle texture path in the game archives.
pub(crate) const DEFAULT_TEXTURE: &str = r"Interface\HUD\glow_crosshair.dds";

/// Filled reticle texture path shown over an activatable target.
pub(crate) const FILLED_TEXTURE: &str = r"Interface\HUD\glow_crosshair_filled.dds";

/// Retail HUD tile canvas height in menu units.
const HUD_UNITS_HEIGHT: f32 = 960.0;

/// Width of the `ReticleCenter` rect in HUD units.
const CENTER_WIDTH: f32 = 63.0;

/// Height of the `ReticleCenter` rect in HUD units.
const CENTER_HEIGHT: f32 = 75.0;

/// Horizontal offset of the reticle image inside `ReticleCenter`.
const IMAGE_X: f32 = 2.0;

/// Vertical offset of the reticle image inside `ReticleCenter`.
const IMAGE_Y: f32 = 9.0;

/// Image width in HUD units.
const IMAGE_WIDTH: f32 = 64.0;

/// Image height in HUD units.
const IMAGE_HEIGHT: f32 = 64.0;

/// The HUD's centre offset applied to `ReticleCenter`.
const CENTER_OFFSET: f32 = -3.0;

/// Loaded reticle texture handles.
#[derive(Resource, Debug, Clone, Default)]
pub(crate) struct ReticleTextures {
    /// Default crosshair handle.
    default: Handle<Image>,

    /// Filled crosshair handle.
    filled: Handle<Image>,
}

/// Root viewport node holding the centred reticle.
#[derive(Component)]
pub(crate) struct ReticleRoot;

/// The reticle image node and its active texture choice.
#[derive(Component)]
pub(crate) struct ReticleImage {
    /// Whether the filled texture is currently selected.
    pub(crate) filled: bool,
}

impl ReticleTextures {
    /// Returns the handle for the default or filled reticle state.
    fn handle(&self, filled: bool) -> Handle<Image> {
        if filled {
            self.filled.clone()
        } else {
            self.default.clone()
        }
    }
}

/// Logical-pixel placement of the reticle image.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ReticleLayout {
    /// Position and size of the reticle image.
    pub(crate) rectangle: PixelRect,
}

impl std::ops::Deref for ReticleLayout {
    type Target = PixelRect;

    fn deref(&self) -> &Self::Target {
        &self.rectangle
    }
}

impl std::ops::DerefMut for ReticleLayout {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.rectangle
    }
}

impl ReticleLayout {
    /// Computes the reticle image placement from the logical viewport size.
    #[must_use]
    pub(crate) fn layout(screen_width: f32, screen_height: f32) -> Self {
        let scale = screen_height / HUD_UNITS_HEIGHT;
        let left = screen_width * 0.5 + (IMAGE_X - CENTER_WIDTH * 0.5 + CENTER_OFFSET) * scale;
        let top = screen_height * 0.5 + (IMAGE_Y - CENTER_HEIGHT * 0.5 + CENTER_OFFSET) * scale;

        Self {
            rectangle: PixelRect {
                left,
                top,
                width: IMAGE_WIDTH * scale,
                height: IMAGE_HEIGHT * scale,
            },
        }
    }
}

/// Returns the texture path for the requested target state.
#[must_use]
pub(crate) fn texture_path(filled: bool) -> &'static str {
    if filled {
        FILLED_TEXTURE
    } else {
        DEFAULT_TEXTURE
    }
}

/// Loads both retail reticle textures and spawns the reticle node.
pub(crate) fn setup(
    mut commands: Commands,
    assets: Option<Res<GameAssets>>,
    mut images: Option<ResMut<Assets<Image>>>,
) {
    let textures = load_textures(assets.as_deref(), images.as_deref_mut());
    let default_handle = textures.default.clone();
    commands.insert_resource(textures);
    commands
        .spawn((crate::ui::fullscreen_overlay(), ReticleRoot))
        .with_children(|root| {
            root.spawn((
                ImageNode::new(default_handle),
                Node {
                    position_type: absolute_position(),
                    ..Node::default()
                },
                ReticleImage { filled: false },
            ));
        });
}

/// Loads one texture handle if the archive source and image assets exist.
fn load_textures(
    assets: Option<&GameAssets>,
    images: Option<&mut Assets<Image>>,
) -> ReticleTextures {
    let (Some(assets), Some(images)) = (assets, images) else {
        return ReticleTextures::default();
    };
    let load = |images: &mut Assets<Image>, path: &str| {
        let bytes = assets.source.read_texture(path)?;
        let image = openfnv_render::image_from_shared_bytes(bytes)?;
        let handle = images.add(image);

        Some(handle)
    };
    let default = load(images, texture_path(false));
    let filled = load(images, texture_path(true));

    if default.is_none() {
        tracing::warn!(texture = DEFAULT_TEXTURE, "missing reticle texture");
    }

    if filled.is_none() {
        tracing::warn!(texture = FILLED_TEXTURE, "missing reticle texture");
    }

    ReticleTextures {
        default: default.unwrap_or_default(),
        filled: filled.unwrap_or_default(),
    }
}

/// Mutable reticle image and layout node queried together.
#[derive(QueryData)]
#[query_data(mutable)]
struct ReticleImageVisual {
    /// Image component whose texture follows the active target state.
    image_node: &'static mut ImageNode,

    /// Layout node positioned and sized for the viewport.
    node: &'static mut UiNode,
}

/// Reticle image entity paired with its layout node and fill marker.
#[derive(QueryData)]
#[query_data(mutable)]
struct ReticleImageQuery {
    /// Image component and layout node of the reticle.
    visual: ReticleImageVisual,

    /// Marker recording whether the filled reticle is displayed.
    marker: &'static mut ReticleImage,
}

/// Queries updated by the reticle layout and texture system.
#[derive(SystemParam)]
pub(crate) struct ReticleViews<'w, 's> {
    /// Root visibility and layout node.
    roots: Query<'w, 's, NodeVisibilityQuery, With<ReticleRoot>>,

    /// The reticle image node.
    images: Query<'w, 's, ReticleImageQuery, Without<ReticleRoot>>,
}

/// Updates layout, visibility and filled state each frame.
pub(crate) fn update(
    host: Option<Res<crate::SessionHost>>,
    menu: Option<Res<StartMenu>>,
    console: Option<Res<ConsoleState>>,
    textures: Option<Res<ReticleTextures>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut views: ReticleViews<'_, '_>,
) {
    let modal = crate::menu::is_modal_open(menu.as_deref(), console.as_deref());

    for mut root in &mut views.roots {
        crate::ui::set_visibility(!modal, &mut root.node, &mut root.visibility);
    }

    let size = windows
        .single()
        .map_or(Vec2::new(1_706.666_7, HUD_UNITS_HEIGHT), Window::size);
    let width = size.x;
    let height = size.y;
    let shape = ReticleLayout::layout(width, height);
    let filled = !modal
        && host
            .as_deref()
            .and_then(|host| host.session.as_ref())
            .is_some_and(|session| session.activation_target().is_some());

    for mut image in &mut views.images {
        let next_handle = textures.as_deref().map(|textures| textures.handle(filled));

        image.visual.node.left = Val::Px(shape.left);
        image.visual.node.top = Val::Px(shape.top);
        image.visual.node.width = Val::Px(shape.width);
        image.visual.node.height = Val::Px(shape.height);

        if image.marker.filled != filled {
            image.marker.filled = filled;
        }

        if let Some(handle) = next_handle
            && image.visual.image_node.image != handle
        {
            image.visual.image_node.image = handle;
        }
    }
}

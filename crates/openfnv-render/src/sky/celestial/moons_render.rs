//! Climate moon sky quads, phase textures and shadow layer.

use std::collections::HashMap;

use crate::color::retail_color_alpha;
use crate::render::SkyLookFrame;
use crate::sky::celestial::moons::MoonLook;
use crate::sky::celestial::stars::StarsRenderAssets;
use crate::sky::dome::billboard::{SkyBillboardMaterial, SkyBlendMode};
use crate::sky::dome::{SKY_RADIUS, SkyDome, sky_texture};
use bevy::ecs::query::{QueryData, QueryFilter};
use bevy::ecs::system::SystemParam;
use bevy::mesh::{Indices, Mesh};
use bevy::pbr;
use bevy::prelude::*;
use openfnv_assets::AssetSource;

/// Moon quad radius in the retail sky coordinate system.
const MOON_RADIUS: f32 = 512.0;

/// Retail atmosphere radius in the same sky coordinate system.
const RETAIL_SKY_RADIUS: f32 = 502.98;

/// Depth bias placing the moon shadow after the sun disc.
const MOON_SHADOW_DEPTH_BIAS: f32 = -1_400_000.0;

/// Depth bias placing moon quads after their shadows and before clouds.
const MOON_DEPTH_BIAS: f32 = -1_300_000.0;

/// Spawned entities and materials for one moon.
struct MoonVisual {
    /// Root entity carrying the orbital transform.
    root: Entity,

    /// Moon phase quad entity.
    moon: Entity,

    /// Shadow quad entity.
    shadow: Entity,

    /// Moon phase material.
    moon_material: Handle<SkyBillboardMaterial>,

    /// Material applied to the moon's shadow quad.
    ///
    /// Uses the shared shadow texture and is kept separate from the phase
    /// material because its opacity follows a different curve.
    shadow_material: Handle<SkyBillboardMaterial>,

    /// Phase texture path currently bound.
    phase_texture: Option<&'static str>,

    /// Whether the shared shadow texture decoded.
    shadow_ready: bool,
}

/// Resource tracking spawned moon visuals and decoded moon textures.
#[derive(Resource, Default)]
pub(crate) struct MoonsState {
    /// Masser entity set.
    masser: Option<MoonVisual>,

    /// Secunda entity set.
    secunda: Option<MoonVisual>,

    /// Decoded moon textures keyed by archive path.
    textures: HashMap<String, Handle<Image>>,
}

/// Marker for a moon root entity.
#[derive(Component)]
pub(crate) struct MoonRoot;

/// Marker for a moon or shadow quad child.
#[derive(Component)]
pub(crate) struct MoonChild;

/// Transform and visibility components of one moon root.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct MoonRootComponents {
    /// Orbital rotation applied to the moon root.
    transform: &'static mut Transform,

    /// Visibility shared with the moon siblings.
    visibility: &'static mut Visibility,
}

/// Selects moon roots while excluding their moon and shadow children.
#[derive(QueryFilter)]
pub(crate) struct MoonRootFilter {
    /// Requires the entity to carry [`MoonRoot`].
    with_moon_root: With<MoonRoot>,

    /// Excludes entities carrying [`MoonChild`].
    without_moon_child: Without<MoonChild>,
}

/// Selects moon and shadow children while excluding moon roots.
#[derive(QueryFilter)]
pub(crate) struct MoonChildFilter {
    /// Requires the entity to carry [`MoonChild`].
    with_moon_child: With<MoonChild>,

    /// Excludes entities carrying [`MoonRoot`].
    without_moon_root: Without<MoonRoot>,
}

/// Query over moon root transforms and visibility.
type MoonRootQuery<'w, 's> = Query<'w, 's, MoonRootComponents, MoonRootFilter>;

/// Query over moon and shadow quad visibility.
type MoonChildQuery<'w, 's> = Query<'w, 's, &'static mut Visibility, MoonChildFilter>;

/// Transform and visibility queries for moon roots and their child quads.
#[derive(SystemParam)]
pub(crate) struct MoonViews<'w, 's> {
    /// Moon root transforms and visibility.
    pub roots: MoonRootQuery<'w, 's>,

    /// Moon and shadow quad visibility.
    pub children: MoonChildQuery<'w, 's>,
}

/// Updates moon meshes, phase textures, positions, colours and visibility.
pub(crate) fn update_moons(
    sky_frame: Res<SkyLookFrame>,
    mut render: StarsRenderAssets,
    mut state: ResMut<MoonsState>,
    sky: Query<Entity, With<SkyDome>>,
    mut views: MoonViews,
) {
    let look = sky_frame.look_or_neutral();
    let sky_root = sky.single().ok();

    for secunda in [false, true] {
        let moon_look = if secunda {
            &look.moons_look.secunda
        } else {
            &look.moons_look.masser
        };
        update_one_moon(
            &mut render,
            &mut state,
            sky_root,
            moon_look,
            secunda,
            look,
            &mut views,
        );
    }
}

/// Updates one moon visual set from its resolved look.
fn update_one_moon(
    render: &mut StarsRenderAssets,
    state: &mut MoonsState,
    sky_root: Option<Entity>,
    moon_look: &Option<MoonLook>,
    secunda: bool,
    sky: &crate::sky::SkyLook,
    views: &mut MoonViews,
) {
    let Some(moon_look) = moon_look else {
        despawn_visual(&mut render.commands, state, secunda);

        return;
    };
    let Some(source) = render.assets.as_deref().map(|assets| assets.source.clone()) else {
        return;
    };
    let Some(sky_root) = sky_root else {
        return;
    };

    if moon_visual(state, secunda).is_none() {
        let visual = spawn_visual(render, state, &source, sky_root, moon_look);
        set_moon_visual(state, secunda, visual);
    }

    apply_moon_look(render, state, &source, secunda, moon_look, sky, views);
}

/// Applies texture, transform, colour and visibility state to one moon.
fn apply_moon_look(
    render: &mut StarsRenderAssets,
    state: &mut MoonsState,
    source: &AssetSource,
    secunda: bool,
    look: &MoonLook,
    sky: &crate::sky::SkyLook,
    views: &mut MoonViews,
) {
    let MoonsState {
        masser,
        secunda: second,
        textures,
    } = state;
    let slot = if secunda { second } else { masser };
    let Some(visual) = slot.as_mut() else {
        return;
    };

    apply_textures(render, visual, textures, source, look);
    color_materials(render, visual, sky, look);
    set_visibility(visual, look, views);
}

/// Loads the phase and shadow textures when they change.
fn apply_textures(
    render: &mut StarsRenderAssets,
    visual: &mut MoonVisual,
    textures: &mut HashMap<String, Handle<Image>>,
    source: &AssetSource,
    look: &MoonLook,
) {
    if visual.phase_texture != look.texture {
        let texture = look
            .texture
            .and_then(|path| sky_texture(source, &mut render.images, textures, path));
        visual.phase_texture = look.texture;

        if let Some(mut material) = render.sky_billboards.get_mut(&visual.moon_material) {
            material.base_color_texture = texture;
        }
    }

    if !visual.shadow_ready {
        let texture = sky_texture(source, &mut render.images, textures, look.shadow_texture);
        visual.shadow_ready = texture.is_some();

        if let Some(mut material) = render.sky_billboards.get_mut(&visual.shadow_material) {
            material.base_color_texture = texture;
        }
    }
}

/// Updates moon and shadow material colours and alpha.
fn color_materials(
    render: &mut StarsRenderAssets,
    visual: &MoonVisual,
    sky: &crate::sky::SkyLook,
    look: &MoonLook,
) {
    let brightness = sky.image_space.sky_brightness;

    if let Some(mut material) = render.sky_billboards.get_mut(&visual.moon_material) {
        material.set_base_color(Color::linear_rgba(1.0, 1.0, 1.0, look.alpha));
        material.set_sky_brightness(brightness);
    }

    if let Some(mut material) = render.sky_billboards.get_mut(&visual.shadow_material) {
        material.set_base_color(retail_color_alpha(sky.sky.upper, look.shadow_alpha));
        material.set_sky_brightness(brightness);
    }
}

/// Updates root orbital rotation and moon/shadow culling.
fn set_visibility(visual: &MoonVisual, look: &MoonLook, views: &mut MoonViews) {
    let moon_visible = look.alpha > 0.0 && visual.phase_texture.is_some();
    let shadow_visible = look.shadow_alpha > 0.0 && visual.shadow_ready;

    if let Ok(mut root) = views.roots.get_mut(visual.root) {
        root.transform.rotation = look.rotation;
        *root.visibility = if moon_visible || shadow_visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    set_child_visibility(&mut views.children, visual.moon, moon_visible);
    set_child_visibility(&mut views.children, visual.shadow, shadow_visible);
}

/// Sets one moon child visibility.
fn set_child_visibility(children: &mut MoonChildQuery<'_, '_>, entity: Entity, visible: bool) {
    if let Ok(mut visibility) = children.get_mut(entity) {
        *visibility = if visible {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

/// Returns one moon visual slot immutably.
fn moon_visual(state: &MoonsState, secunda: bool) -> Option<&MoonVisual> {
    if secunda {
        state.secunda.as_ref()
    } else {
        state.masser.as_ref()
    }
}

/// Stores one moon visual slot.
fn set_moon_visual(state: &mut MoonsState, secunda: bool, visual: Option<MoonVisual>) {
    if secunda {
        state.secunda = visual;
    } else {
        state.masser = visual;
    }
}

/// Despawns one moon visual set.
fn despawn_visual(commands: &mut Commands, state: &mut MoonsState, secunda: bool) {
    let visual = if secunda {
        state.secunda.take()
    } else {
        state.masser.take()
    };
    let Some(visual) = visual else {
        return;
    };

    commands.entity(visual.root).despawn_children();
    commands.entity(visual.root).despawn();
}

/// Builds a moon quad mesh in sky coordinates.
fn moon_mesh(size: f32, radius: f32) -> Mesh {
    let z = -radius;
    let mut mesh = crate::scene::assets::triangle_mesh_shell();
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_POSITION,
        vec![
            [-size, size, z],
            [-size, -size, z],
            [size, size, z],
            [size, -size, z],
        ],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0; 3]; 4]);
    mesh.insert_attribute(
        Mesh::ATTRIBUTE_UV_0,
        vec![[0.0, 0.0], [0.0, 1.0], [1.0, 0.0], [1.0, 1.0]],
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0; 4]; 4]);
    mesh.insert_indices(Indices::U32(vec![0, 1, 2, 2, 1, 3]));

    mesh
}

/// Spawns the root, moon quad and shadow quad for one moon.
fn spawn_visual(
    render: &mut StarsRenderAssets,
    state: &mut MoonsState,
    source: &AssetSource,
    sky_root: Entity,
    look: &MoonLook,
) -> Option<MoonVisual> {
    let materials = spawn_materials(render, state, source, look);
    let moon_material = materials.moon_material;
    let shadow_material = materials.shadow_material;
    let shadow_ready = materials.shadow_ready;
    let scale = SKY_RADIUS / RETAIL_SKY_RADIUS;
    let mesh = render
        .meshes
        .add(moon_mesh(look.size * scale, MOON_RADIUS * scale));
    let root = render
        .commands
        .spawn((
            Transform::IDENTITY,
            Visibility::Hidden,
            ChildOf(sky_root),
            MoonRoot,
        ))
        .id();
    let shadow = spawn_quad(render, mesh.clone(), shadow_material.clone(), root);
    let moon = spawn_quad(render, mesh, moon_material.clone(), root);

    Some(MoonVisual {
        root,
        moon,
        shadow,
        moon_material,
        shadow_material,
        phase_texture: None,
        shadow_ready,
    })
}

/// Spawned moon phase and shadow materials with shadow texture readiness.
struct MoonMaterials {
    /// Additive material for the moon phase quad.
    moon_material: Handle<SkyBillboardMaterial>,

    /// Alpha material for the moon shadow quad.
    shadow_material: Handle<SkyBillboardMaterial>,

    /// Whether the shared shadow texture decoded and bound successfully.
    shadow_ready: bool,
}

/// Creates the additive moon and shadow materials and binds the shadow map.
fn spawn_materials(
    render: &mut StarsRenderAssets,
    state: &mut MoonsState,
    source: &AssetSource,
    look: &MoonLook,
) -> MoonMaterials {
    let moon_material = render
        .sky_billboards
        .add(SkyBillboardMaterial::without_texture(
            Color::linear_rgba(1.0, 1.0, 1.0, 0.0),
            SkyBlendMode::HdrAdditive,
            MOON_DEPTH_BIAS,
        ));
    let shadow_material = render
        .sky_billboards
        .add(SkyBillboardMaterial::without_texture(
            Color::linear_rgba(1.0, 1.0, 1.0, 0.0),
            SkyBlendMode::Alpha,
            MOON_SHADOW_DEPTH_BIAS,
        ));
    let shadow_texture = sky_texture(
        source,
        &mut render.images,
        &mut state.textures,
        look.shadow_texture,
    );

    if let Some(texture) = &shadow_texture
        && let Some(mut material) = render.sky_billboards.get_mut(&shadow_material)
    {
        material.base_color_texture = Some(texture.clone());
    }

    MoonMaterials {
        moon_material,
        shadow_material,
        shadow_ready: shadow_texture.is_some(),
    }
}

/// Spawns one quad child under a moon root.
fn spawn_quad(
    render: &mut StarsRenderAssets,
    mesh: Handle<Mesh>,
    material: Handle<SkyBillboardMaterial>,
    root: Entity,
) -> Entity {
    render
        .commands
        .spawn((
            Mesh3d(mesh),
            pbr::MeshMaterial3d(material),
            Transform::IDENTITY,
            Visibility::Hidden,
            ChildOf(root),
            MoonChild,
        ))
        .id()
}

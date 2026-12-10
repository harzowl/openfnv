//! Water height and type resolution, and the first-slice surface plane.

use bevy::prelude::*;
use openfnv_engine::{to_bevy, to_bevy_euler_rotation};
use openfnv_formats::FormId;
use openfnv_formats::esm::{
    LoadOrder, PARENT_USE_WATER_DATA, Plugin, Record, RecordInfo, WaterColor, WaterType, Worldspace,
};
use openfnv_formats::nif::Vector3 as NifVector3;
use openfnv_formats::terrain::{CELL_SIZE, Terrain};
use tracing::{info, warn};

use super::super::query::{self, LocatedCell};
use super::{AssetWorld, LoadSources};

/// A resolved water surface for one cell.
pub(super) struct WaterSurface {
    /// Water height in game units.
    pub(super) height: f32,

    /// Resolved water type.
    pub(super) water_type: WaterType,
}

/// Marker for a spawned water plane.
#[derive(Component)]
pub(super) struct WaterPlane;

/// Depth bias that lets opaque geometry win where a quad is coplanar with a floor.
const WATER_DEPTH_BIAS: f32 = -16.0;

/// Resolves the water height and type for a cell.
pub(super) fn resolve(
    order: &LoadOrder,
    plugin: &Plugin,
    cell: &LocatedCell,
    worldspace: Option<&Worldspace>,
) -> Option<WaterSurface> {
    let height = water_height(cell, worldspace)?;
    let water_type = water_type(order, plugin, cell, worldspace);

    Some(WaterSurface { height, water_type })
}

/// Returns the water height, or `None` when the cell has no usable water.
fn water_height(cell: &LocatedCell, worldspace: Option<&Worldspace>) -> Option<f32> {
    let valid = |height: f32| height.is_finite() && height.abs() < 1.0e8;

    if !cell.has_water {
        return None;
    }

    if let Some(height) = cell.water_height.filter(|height| valid(*height)) {
        return Some(height);
    }

    if cell.space.is_interior() {
        return None;
    }

    worldspace?
        .default_water_height
        .filter(|height| valid(*height))
}

/// Resolves the water type through the cell, worldspace and parent chain.
fn water_type(
    order: &LoadOrder,
    plugin: &Plugin,
    cell: &LocatedCell,
    worldspace: Option<&Worldspace>,
) -> WaterType {
    if let Some(form_id) = cell.water_type
        && let Some(water) = resolve_type(order, plugin, form_id)
    {
        return water;
    }

    if let Some(worldspace) = worldspace
        && let Some(water) = worldspace_type(order, plugin, worldspace)
    {
        return water;
    }

    WaterType::fallback()
}

/// Resolves a worldspace's water type, following the parent-use flag.
fn worldspace_type(
    order: &LoadOrder,
    plugin: &Plugin,
    worldspace: &Worldspace,
) -> Option<WaterType> {
    if let Some(form_id) = worldspace.water_type
        && let Some(water) = resolve_type(order, plugin, form_id)
    {
        return Some(water);
    }

    let parent = worldspace.parent?;

    if worldspace.parent_flags? & PARENT_USE_WATER_DATA == 0 {
        return None;
    }

    let (parent_plugin, parent_id) = query::resolve_record(order, plugin, parent)?;
    let Record::Worldspace { worldspace } = parent_plugin.record(parent_id).ok().flatten()? else {
        return None;
    };

    worldspace_type(order, parent_plugin, &worldspace)
}

/// Resolves one `WATR` FormID.
fn resolve_type(order: &LoadOrder, plugin: &Plugin, form_id: FormId) -> Option<WaterType> {
    let (plugin, id) = query::resolve_record(order, plugin, form_id)?;
    let Record::WaterType { water_type } = plugin.record(id).ok().flatten()? else {
        return None;
    };

    Some(water_type)
}

/// A placed water quad resolved from one `PWAT` reference.
#[derive(Debug, Clone)]
struct PlacedSurface {
    /// World translation in Bevy space.
    translation: Vec3,

    /// World rotation in Bevy space.
    rotation: Quat,

    /// Quad size on the horizontal axes, in game units.
    size: Vec2,

    /// Water type used by the quad.
    water_type: WaterType,
}

/// The terrain and worldspace context for one cell's water.
#[derive(Debug, Clone, Copy)]
pub(super) struct WaterContext<'a> {
    /// The cell terrain, for exterior automatic water.
    pub(super) terrain: Option<&'a Terrain>,

    /// The target worldspace, for the fallback water type.
    pub(super) worldspace: Option<&'a Worldspace>,
}

/// Spawns the water surfaces for a cell.
///
/// Placed `PWAT` references are the visible surfaces in interiors and in
/// exterior pools. An exterior cell can additionally generate automatic water
/// from its terrain, which stays a plain grid-square quad in this slice.
pub(super) fn spawn(
    commands: &mut Commands,
    assets: &mut AssetWorld,
    sources: &LoadSources<'_>,
    cell: &LocatedCell,
    records: &[RecordInfo],
    context: WaterContext<'_>,
    parent: Entity,
) {
    let surfaces = placed_surfaces(
        sources.order,
        sources.plugin,
        cell,
        records,
        context.worldspace,
    );

    for surface in surfaces {
        spawn_quad(commands, assets, &surface, parent);
        info!(
            cell = ?cell.editor_id,
            height = surface.translation.y,
            water = ?surface.water_type.editor_id,
            "placeable water spawned"
        );
    }

    spawn_automatic_water(
        commands,
        assets,
        sources,
        cell,
        context.terrain,
        context.worldspace,
        parent,
    );
}

/// Resolves every placed `PWAT` reference in a cell.
fn placed_surfaces(
    order: &LoadOrder,
    plugin: &Plugin,
    cell: &LocatedCell,
    records: &[RecordInfo],
    worldspace: Option<&Worldspace>,
) -> Vec<PlacedSurface> {
    if cell.space.is_interior() && !cell.has_water {
        return Vec::new();
    }

    query::placed_references(plugin, records)
        .filter_map(|reference| placed_surface(order, plugin, cell, worldspace, &reference))
        .collect()
}

/// Resolves one placed `PWAT` reference into a water quad.
fn placed_surface(
    order: &LoadOrder,
    plugin: &Plugin,
    cell: &LocatedCell,
    worldspace: Option<&Worldspace>,
    reference: &openfnv_formats::esm::Reference,
) -> Option<PlacedSurface> {
    let base = reference.base?;
    let (base_plugin, base_id) = query::resolve_record(order, plugin, base)?;
    let placeable = match base_plugin.record(base_id) {
        Ok(Some(Record::PlaceableWater { placeable_water })) => placeable_water,
        Ok(_) => return None,
        Err(error) => {
            warn!(form_id = ?base, %error, "placeable water could not be parsed");

            return None;
        }
    };
    let placement = reference.placement?;
    let bounds = placeable.bounds?;
    let scale = reference.scale.unwrap_or(1.0);
    let extent = bounds.size();
    let size = Vec2::new(extent.x, extent.y) * scale;

    if !size.is_finite() || size.x <= 0.0 || size.y <= 0.0 {
        warn!(form_id = ?reference.form_id, "placeable water has invalid bounds");

        return None;
    }

    let water_type = placeable
        .water_type
        .and_then(|form_id| resolve_type(order, base_plugin, form_id))
        .unwrap_or_else(|| water_type(order, plugin, cell, worldspace));
    let rotation = to_bevy_euler_rotation(NifVector3::new(
        placement.rotation.x,
        placement.rotation.y,
        placement.rotation.z,
    ));
    // `OBND` is relative to the model origin, so an off-centre box moves the quad.
    let offset = to_bevy(NifVector3::new(
        (bounds.min.x + bounds.max.x) * 0.5 * scale,
        (bounds.min.y + bounds.max.y) * 0.5 * scale,
        (bounds.min.z + bounds.max.z) * 0.5 * scale,
    ));

    Some(PlacedSurface {
        translation: to_bevy(NifVector3::new(
            placement.position.x,
            placement.position.y,
            placement.position.z,
        )) + rotation * offset,
        rotation,
        size,
        water_type,
    })
}

/// Spawns automatic water for an exterior cell.
fn spawn_automatic_water(
    commands: &mut Commands,
    assets: &mut AssetWorld,
    sources: &LoadSources<'_>,
    cell: &LocatedCell,
    terrain: Option<&Terrain>,
    worldspace: Option<&Worldspace>,
    parent: Entity,
) {
    if cell.space.is_interior() {
        return;
    }

    let Some(surface) = resolve(sources.order, sources.plugin, cell, worldspace) else {
        return;
    };
    let Some(coord) = cell.space.coord() else {
        return;
    };

    if let Some(terrain) = terrain
        && let Some(heights) = &terrain.heights
    {
        let minimum = heights
            .samples()
            .iter()
            .copied()
            .fold(f32::INFINITY, f32::min);

        if minimum >= surface.height {
            return;
        }
    }

    let centre = coord.centre();
    let quad = PlacedSurface {
        translation: to_bevy(NifVector3::new(centre.x, centre.y, surface.height)),
        rotation: Quat::IDENTITY,
        size: Vec2::splat(CELL_SIZE),
        water_type: surface.water_type,
    };

    spawn_quad(commands, assets, &quad, parent);
    info!(
        cell = ?cell.editor_id,
        height = surface.height,
        water = ?quad.water_type.editor_id,
        "automatic water spawned"
    );
}

/// Spawns one horizontal water quad.
fn spawn_quad(
    commands: &mut Commands,
    assets: &mut AssetWorld,
    surface: &PlacedSurface,
    parent: Entity,
) {
    let mesh = assets.meshes.add(
        Plane3d::default()
            .mesh()
            .size(surface.size.x, surface.size.y),
    );
    let material = assets.materials.add(material(&surface.water_type));

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform {
            translation: surface.translation,
            rotation: surface.rotation,
            ..default()
        },
        ChildOf(parent),
        WaterPlane,
    ));
}

/// Builds the simple blended water material for this slice.
fn material(water: &WaterType) -> StandardMaterial {
    let alpha = if water.opacity == 0 {
        128
    } else {
        water.opacity
    };

    StandardMaterial {
        base_color: color(water.shallow, alpha),
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        depth_bias: WATER_DEPTH_BIAS,
        perceptual_roughness: 0.15,
        metallic: 0.0,
        reflectance: 0.5,
        ..default()
    }
}

/// Converts a water colour and opacity byte into a Bevy colour.
fn color(color: WaterColor, alpha: u8) -> Color {
    Color::srgba_u8(color.red, color.green, color.blue, alpha)
}

#[cfg(test)]
mod tests;

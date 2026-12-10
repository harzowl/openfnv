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
    terrain: Option<&Terrain>,
    worldspace: Option<&Worldspace>,
    parent: Entity,
) {
    for surface in placed_surfaces(sources.order, sources.plugin, cell, records, worldspace) {
        spawn_quad(commands, assets, &surface, parent);
        info!(
            cell = ?cell.editor_id,
            height = surface.translation.y,
            water = ?surface.water_type.editor_id,
            "placeable water spawned"
        );
    }

    spawn_automatic_water(commands, assets, sources, cell, terrain, worldspace, parent);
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
mod tests {
    use std::path::PathBuf;

    use openfnv_formats::esm::{LoadOrder, Plugin, Record, Signature};

    use super::super::super::query;
    use super::super::super::target::CellSpace;
    use super::super::super::target::CellTarget;
    use super::*;

    /// Opens the retail base master when the data directory is configured.
    fn retail_order() -> Option<LoadOrder> {
        let directory = std::env::var("OPENFNV_GAME_DATA_DIR").ok()?;
        let bytes = std::fs::read(PathBuf::from(directory).join("FalloutNV.esm")).ok()?;
        let plugin = Plugin::open("FalloutNV.esm", bytes).ok()?;

        LoadOrder::new(vec![plugin]).ok()
    }

    /// Opens the retail master and finds a `WastelandNV` cell by editor ID.
    fn retail_cell(name: &str) -> Option<(LoadOrder, Worldspace, LocatedCell)> {
        let order = retail_order()?;
        let plugin = &order.plugins()[0];
        let target = CellTarget::new("WastelandNV", name);
        let worldspace = query::find_worldspace(plugin, &target).ok().flatten()?;
        let cell = query::find_cell(plugin, &target, Some(&worldspace))
            .ok()
            .flatten()?;

        Some((order, worldspace, cell))
    }

    #[test]
    fn retail_lake_mead_cell_resolves_water() {
        let Some((order, worldspace, cell)) = retail_cell("HooverDamExtMid") else {
            return;
        };
        let plugin = &order.plugins()[0];
        let surface = resolve(&order, plugin, &cell, Some(&worldspace)).expect("water resolves");

        assert_eq!(surface.height, 2600.0);
        assert_eq!(
            surface.water_type.editor_id.as_deref(),
            Some("NVCleanWater")
        );

        let records = query::cell_records(plugin, cell.form_id);
        let landscape = records
            .iter()
            .filter(|info| info.signature == Signature::LAND)
            .find_map(|info| match plugin.record(info.form_id).ok().flatten()? {
                Record::Landscape { landscape } => Some(landscape),
                _ => None,
            })
            .expect("cell has a landscape");
        let terrain = super::super::terrain::parse_terrain(&landscape).expect("landscape parses");
        let minimum = terrain
            .heights
            .as_ref()
            .expect("landscape has heights")
            .samples()
            .iter()
            .copied()
            .fold(f32::INFINITY, f32::min);
        assert!(minimum < surface.height);
    }

    #[test]
    fn retail_vault_11_cell_has_placed_water_quads() {
        let Some((order, _, cell)) = retail_cell("Vault11c") else {
            return;
        };
        let plugin = &order.plugins()[0];

        assert!(cell.space.is_interior());

        let records = query::cell_records(plugin, cell.form_id);
        let surfaces = placed_surfaces(&order, plugin, &cell, &records, None);

        assert_eq!(surfaces.len(), 2);

        let mut heights: Vec<_> = surfaces.iter().map(|s| s.translation.y).collect();
        heights.sort_by(f32::total_cmp);
        assert_eq!(heights, vec![5414.0, 5534.0]);

        let mut types: Vec<_> = surfaces
            .iter()
            .filter_map(|s| s.water_type.editor_id.as_deref())
            .collect();
        types.sort_unstable();
        assert_eq!(types, vec!["TGWater03", "WaterTypeIrradiated"]);

        let reactor = surfaces
            .iter()
            .find(|surface| surface.translation.y == 5414.0)
            .expect("reactor quad exists");
        assert!((reactor.size.x - 512.0 * 7.1).abs() < 0.01);
        assert!((reactor.size.y - 512.0 * 7.1).abs() < 0.01);
    }

    #[test]
    fn interior_water_needs_the_has_water_flag() {
        let cell = LocatedCell {
            form_id: FormId::from_raw(1),
            editor_id: None,
            space: CellSpace::Interior,
            has_water: false,
            water_height: Some(100.0),
            water_type: None,
        };

        assert!(water_height(&cell, None).is_none());
    }

    #[test]
    fn water_material_sits_behind_coplanar_geometry() {
        let material = material(&WaterType::fallback());

        assert!(material.depth_bias < 0.0);
    }
}

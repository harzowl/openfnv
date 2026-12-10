//! Water height and type resolution, and the first-slice surface plane.

use bevy::prelude::*;
use openfnv_engine::to_bevy;
use openfnv_formats::FormId;
use openfnv_formats::esm::{
    LoadOrder, PARENT_USE_WATER_DATA, Plugin, Record, WaterColor, WaterType, Worldspace,
};
use openfnv_formats::nif::Vector3 as NifVector3;
use openfnv_formats::terrain::{CELL_SIZE, Terrain};
use tracing::info;

use super::super::query::{self, LocatedCell};
use super::super::target::CellSpace;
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

    if let Some(height) = cell.water_height.filter(|height| valid(*height)) {
        return Some(height);
    }

    if cell.space.is_interior() || !cell.has_water {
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

/// Spawns the water plane for an exterior cell.
pub(super) fn spawn(
    commands: &mut Commands,
    assets: &mut AssetWorld,
    sources: &LoadSources<'_>,
    cell: &LocatedCell,
    terrain: Option<&Terrain>,
    worldspace: Option<&Worldspace>,
    parent: Entity,
) {
    let CellSpace::Exterior { coord } = cell.space else {
        return;
    };
    let Some(surface) = resolve(sources.order, sources.plugin, cell, worldspace) else {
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
    let translation = to_bevy(NifVector3::new(centre.x, centre.y, surface.height));
    let mesh = assets
        .meshes
        .add(Plane3d::default().mesh().size(CELL_SIZE, CELL_SIZE));
    let material = assets.materials.add(material(&surface.water_type));

    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(translation),
        ChildOf(parent),
        WaterPlane,
    ));
    info!(
        cell = ?cell.editor_id,
        height = surface.height,
        water = ?surface.water_type.editor_id,
        "water surface spawned"
    );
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
    use super::super::super::target::CellTarget;
    use super::*;

    /// Opens the retail base master when the data directory is configured.
    fn retail_order() -> Option<LoadOrder> {
        let directory = std::env::var("OPENFNV_GAME_DATA_DIR").ok()?;
        let bytes = std::fs::read(PathBuf::from(directory).join("FalloutNV.esm")).ok()?;
        let plugin = Plugin::open("FalloutNV.esm", bytes).ok()?;

        LoadOrder::new(vec![plugin]).ok()
    }

    #[test]
    fn retail_lake_mead_cell_resolves_water() {
        let Some(order) = retail_order() else {
            return;
        };
        let plugin = &order.plugins()[0];
        let target = CellTarget::new("WastelandNV", "HooverDamExtMid");
        let worldspace = query::find_worldspace(plugin, &target)
            .expect("worldspace lookup succeeds")
            .expect("worldspace exists");
        let cell = query::find_cell(plugin, &target, Some(&worldspace))
            .expect("cell lookup succeeds")
            .expect("cell exists");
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
}

//! Water resolution and placement tests.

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

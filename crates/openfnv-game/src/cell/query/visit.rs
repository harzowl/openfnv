//! Cell-record visiting and persistent-cell lookup.

use openfnv_formats::FormId;
use openfnv_formats::esm::{
    Cell, FormatError, Group, GroupKind, Plugin, RecordInfo, Signature, Worldspace,
};

use super::{LocatedCell, cell, in_world, is_exterior, located, world_child_groups};

/// Finds a worldspace's persistent cell, which has no grid coordinate.
///
/// Persistent references such as load doors live in this cell and load with
/// the worldspace rather than with one grid cell.
pub(crate) fn find_persistent_cell(
    plugin: &Plugin,
    worldspace: Option<&Worldspace>,
) -> Result<Option<FormId>, FormatError> {
    let mut found = None;

    visit_cell_records(plugin, worldspace, |info, cell| {
        if cell.flags.is_deleted()
            || cell.is_interior() == Some(true)
            || cell.editor_id.is_some()
            || in_exterior_block(plugin.groups(), info.group)
        {
            return Ok(false);
        }

        found = Some(cell.form_id);

        Ok(true)
    })?;

    Ok(found)
}

/// Visits every cell record under a worldspace, stopping on `true`.
fn visit_cell_records(
    plugin: &Plugin,
    worldspace: Option<&Worldspace>,
    mut visit: impl FnMut(&RecordInfo, Cell) -> Result<bool, FormatError>,
) -> Result<(), FormatError> {
    let anchors = worldspace.and_then(|worldspace| world_child_groups(plugin, worldspace.form_id));

    for info in plugin
        .records()
        .iter()
        .filter(|info| info.signature == Signature::CELL)
    {
        if !in_world(plugin, info.group, anchors.as_deref()) {
            continue;
        }

        let Some(cell) = cell(plugin, info.form_id)? else {
            continue;
        };

        if visit(info, cell)? {
            return Ok(());
        }
    }

    Ok(())
}

/// Visits cells, optionally including interiors and with an optional world filter.
pub(super) fn visit_cells_where(
    plugin: &Plugin,
    worldspace: Option<&Worldspace>,
    include_interior: bool,
    mut visit: impl FnMut(LocatedCell) -> bool,
) -> Result<(), FormatError> {
    visit_cell_records(plugin, worldspace, |_, cell| {
        if !include_interior && !is_exterior(&cell) {
            return Ok(false);
        }

        let Some(located) = located(cell) else {
            return Ok(false);
        };

        Ok(visit(located))
    })
}

/// Returns whether a group sits under an exterior block group.
fn in_exterior_block(groups: &[Group], mut index: Option<usize>) -> bool {
    while let Some(current) = index {
        let group = &groups[current];

        if matches!(
            group.kind,
            GroupKind::ExteriorCellBlock | GroupKind::ExteriorSubBlock
        ) {
            return true;
        }

        index = group.parent;
    }

    false
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use openfnv_formats::esm::{LoadOrder, Record};

    use super::*;
    use crate::CellTarget;

    #[test]
    fn retail_persistent_cell_holds_the_saloon_door() {
        let Ok(root) = std::env::var("OPENFNV_GAME_DATA_DIR") else {
            return;
        };
        let bytes = std::fs::read(PathBuf::from(root).join("FalloutNV.esm")).expect("master reads");
        let plugin = Plugin::open("FalloutNV.esm", bytes).expect("master parses");
        let order = LoadOrder::new(vec![plugin]).expect("load order is valid");
        let plugin = &order.plugins()[0];
        let target = CellTarget::new("WastelandNV", "Goodsprings");
        let worldspace = super::super::find_worldspace(plugin, &target)
            .expect("worldspace lookup succeeds")
            .expect("WastelandNV exists");
        let persistent = find_persistent_cell(plugin, Some(&worldspace))
            .expect("persistent lookup succeeds")
            .expect("persistent cell exists");
        let records = super::super::cell_records(plugin, persistent);
        let door = FormId::from_raw(0x0010_901D);
        let door_info = records
            .iter()
            .find(|info| info.form_id == door)
            .expect("saloon door is in the persistent cell");
        let Ok(Some(Record::Reference { reference })) = plugin.record(door_info.form_id) else {
            panic!("expected a REFR record");
        };

        assert!(reference.flags.is_persistent());
        assert!(reference.teleport.is_some());
    }
}

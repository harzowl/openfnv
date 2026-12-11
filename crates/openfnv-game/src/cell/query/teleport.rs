//! Resolution of a load door's destination cell.

use openfnv_formats::FormId;
use openfnv_formats::esm::{
    Group, GroupKind, GroupLabel, LoadOrder, Plugin, Record, RecordInfo, ReferencePlacement,
    ReferenceTeleport, ResolvedFormId, Worldspace,
};
use openfnv_formats::terrain::CELL_SIZE;

use super::{CellCoord, LocatedCell, find_cell_at, located};

/// A load door's destination cell and arrival pose.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TeleportDestination {
    /// The destination cell.
    pub(crate) cell: LocatedCell,

    /// Load-order index of the plugin that defines the destination cell.
    pub(crate) plugin_index: usize,

    /// The destination door's placement in that cell.
    pub(crate) door: ReferencePlacement,

    /// The destination worldspace, when the cell is exterior.
    pub(crate) worldspace: Option<Worldspace>,
}

/// Resolves the cell and door a teleport lands in.
pub(crate) fn teleport_destination(
    order: &LoadOrder,
    plugin: &Plugin,
    teleport: &ReferenceTeleport,
) -> Option<TeleportDestination> {
    let resolved_door = order.resolve(plugin, teleport.door).ok()?;
    let door_plugin = order
        .plugins()
        .get(usize::from(resolved_door.plugin_index()))?;
    let local_door = local_form_id(door_plugin, resolved_door)?;
    let door_info = door_plugin.record_info(local_door)?;
    let Some(Record::Reference { reference }) = door_plugin.record(local_door).ok().flatten()
    else {
        return None;
    };
    let door = reference.placement?;
    let lineage = enclosing_cell(door_plugin, door_info)?;
    let cell_form_id = lineage.cell?;
    let resolved_cell = order.resolve(door_plugin, cell_form_id).ok()?;
    let cell_plugin_index = usize::from(resolved_cell.plugin_index());
    let cell_plugin = order.plugins().get(cell_plugin_index)?;
    let local_cell = local_form_id(cell_plugin, resolved_cell)?;
    let Some(Record::Cell { cell }) = cell_plugin.record(local_cell).ok().flatten() else {
        return None;
    };
    let worldspace = lineage
        .worldspace
        .and_then(|worldspace_id| worldspace_record(order, door_plugin, worldspace_id));
    let (cell, plugin_index) = if cell.editor_id.is_none()
        && !lineage.exterior_block
        && let Some(worldspace_id) = lineage.worldspace
    {
        persistent_cell(order, door_plugin, worldspace_id, door.position)?
    } else {
        (located(cell)?, cell_plugin_index)
    };

    Some(TeleportDestination {
        cell,
        plugin_index,
        door,
        worldspace,
    })
}

/// Resolves a worldspace record through the load order.
fn worldspace_record(order: &LoadOrder, plugin: &Plugin, form_id: FormId) -> Option<Worldspace> {
    let resolved = order.resolve(plugin, form_id).ok()?;
    let owner = order.plugins().get(usize::from(resolved.plugin_index()))?;
    let local = local_form_id(owner, resolved)?;

    match owner.record(local).ok().flatten()? {
        Record::Worldspace { worldspace } => Some(worldspace),
        _ => None,
    }
}

/// Resolves a worldspace persistent cell to the grid cell that holds the door.
fn persistent_cell(
    order: &LoadOrder,
    door_plugin: &Plugin,
    worldspace_id: FormId,
    position: openfnv_formats::esm::Vector3,
) -> Option<(LocatedCell, usize)> {
    let resolved = order.resolve(door_plugin, worldspace_id).ok()?;
    let plugin_index = usize::from(resolved.plugin_index());
    let plugin = order.plugins().get(plugin_index)?;
    let local = local_form_id(plugin, resolved)?;
    let Some(Record::Worldspace { worldspace }) = plugin.record(local).ok().flatten() else {
        return None;
    };
    let coord = exterior_coord(position);
    let cell = find_cell_at(plugin, Some(&worldspace), coord)
        .ok()
        .flatten()?;

    Some((cell, plugin_index))
}

/// Returns the exterior grid cell containing a game-space position.
fn exterior_coord(position: openfnv_formats::esm::Vector3) -> CellCoord {
    let x = (position.x / CELL_SIZE).floor() as i32;
    let y = (position.y / CELL_SIZE).floor() as i32;

    CellCoord::new(x, y)
}

/// Converts a resolved load-order FormID into one plugin's local FormID.
fn local_form_id(plugin: &Plugin, resolved: ResolvedFormId) -> Option<FormId> {
    let owner = u8::try_from(plugin.header().masters.len()).ok()?;

    Some(FormId::from_parts(owner, resolved.object_id()))
}

/// The cell and worldspace group ancestry of a reference record.
struct CellLineage {
    /// The nearest enclosing cell FormID.
    cell: Option<FormId>,

    /// The enclosing worldspace FormID, when the cell is exterior.
    worldspace: Option<FormId>,

    /// Whether an exterior cell block group is in the ancestry.
    exterior_block: bool,
}

/// Finds the cell ancestry that owns a reference record.
fn enclosing_cell(plugin: &Plugin, info: RecordInfo) -> Option<CellLineage> {
    let mut lineage = CellLineage {
        cell: None,
        worldspace: None,
        exterior_block: false,
    };
    let mut parent = info.group;

    while let Some(index) = parent {
        let group = plugin.groups().get(index)?;

        match group.kind {
            GroupKind::CellChildren if lineage.cell.is_none() => {
                lineage.cell = group_form_id(group);
            }
            GroupKind::WorldChildren => {
                lineage.worldspace = group_form_id(group);
            }
            GroupKind::ExteriorCellBlock | GroupKind::ExteriorSubBlock => {
                lineage.exterior_block = true;
            }
            _ => {}
        }

        parent = group.parent;
    }

    Some(lineage)
}

/// Returns a group's FormID label.
fn group_form_id(group: &Group) -> Option<FormId> {
    if let GroupLabel::FormId { form_id } = group.label {
        Some(form_id)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use openfnv_formats::esm::{LoadOrder, Plugin, Record};

    use super::*;
    use crate::cell::target::CellSpace;

    /// Opens the retail base master when the data directory is configured.
    fn retail_plugin() -> Option<Plugin> {
        let root = std::env::var("OPENFNV_GAME_DATA_DIR").ok()?;
        let path = PathBuf::from(root).join("FalloutNV.esm");
        let bytes = std::fs::read(path).ok()?;

        Some(Plugin::open("FalloutNV.esm", bytes).expect("retail plugin parses"))
    }

    #[test]
    fn retail_saloon_door_resolves_to_its_linked_cell() {
        let Some(plugin) = retail_plugin() else {
            return;
        };
        let order = LoadOrder::new(vec![plugin]).expect("load order is valid");
        let plugin = &order.plugins()[0];
        let record = plugin
            .record(FormId::from_raw(0x0010_8BD6))
            .expect("record lookup succeeds")
            .expect("saloon door exists");
        let Record::Reference { reference } = record else {
            panic!("expected a REFR record");
        };
        let teleport = reference.teleport.expect("door has XTEL");
        let destination =
            teleport_destination(&order, plugin, &teleport).expect("destination resolves");

        assert_eq!(
            destination.cell.space,
            CellSpace::Exterior {
                coord: CellCoord::new(-17, 1)
            }
        );
        assert_eq!(destination.plugin_index, 0);
        assert_eq!(
            destination
                .worldspace
                .as_ref()
                .and_then(|worldspace| worldspace.editor_id.as_ref())
                .map(|editor_id| editor_id.as_str()),
            Some("WastelandNV")
        );
    }
}

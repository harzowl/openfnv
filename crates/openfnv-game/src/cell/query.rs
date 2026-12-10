//! Plugin-tree traversal for one exterior cell.

mod teleport;

use std::collections::{BTreeMap, HashMap};

use openfnv_formats::FormId;
use openfnv_formats::esm::{
    Cell, FormatError, Group, GroupKind, GroupLabel, LoadOrder, Plugin, Record, RecordInfo,
    Reference, Signature, Worldspace,
};
use tracing::warn;

use super::target::{CellCoord, CellSpace, CellTarget, FALLBACK_CELL, FALLBACK_WORLDSPACE};

/// A cell selected from the plugin tree.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct LocatedCell {
    /// The cell's file-local FormID.
    pub(crate) form_id: FormId,

    /// The cell editor ID, when present.
    pub(crate) editor_id: Option<String>,

    /// The cell's exterior grid coordinate or interior space.
    pub(crate) space: CellSpace,

    /// Whether the cell's `DATA` flags mark it as having water.
    pub(crate) has_water: bool,

    /// The cell's `XCLW` water height.
    pub(crate) water_height: Option<f32>,

    /// The cell's `XCWT` water type.
    pub(crate) water_type: Option<FormId>,
}

/// Finds the target worldspace by editor ID, then by the documented FormID.
pub(crate) fn find_worldspace(
    plugin: &Plugin,
    target: &CellTarget,
) -> Result<Option<Worldspace>, FormatError> {
    for info in plugin
        .records()
        .iter()
        .filter(|info| info.signature == Signature::WRLD)
    {
        let Some(worldspace) = worldspace(plugin, info.form_id)? else {
            continue;
        };

        if worldspace.editor_id.as_deref() == Some(target.worldspace.as_str()) {
            return Ok(Some(worldspace));
        }
    }

    if !target.is_default() {
        return Ok(None);
    }

    let Some(form_id) = own_record_id(plugin, FALLBACK_WORLDSPACE) else {
        return Ok(None);
    };

    worldspace(plugin, form_id)
}

/// Finds the target exterior cell by editor ID, grid, or documented FormID.
///
/// The grid and FormID fallbacks describe the default Goodsprings cell, so a
/// custom target only accepts an editor-ID match. Cells are matched through
/// the worldspace's child groups when that group is present.
pub(crate) fn find_cell(
    plugin: &Plugin,
    target: &CellTarget,
    worldspace: Option<&Worldspace>,
) -> Result<Option<LocatedCell>, FormatError> {
    let mut selected = None;
    let mut grid_match = None;

    visit_cells(plugin, worldspace, |located| {
        if located.editor_id.as_deref() == Some(target.cell.as_str()) {
            selected = Some(located);

            return true;
        }

        if target.is_default()
            && located.space
                == (CellSpace::Exterior {
                    coord: CellCoord::TARGET,
                })
        {
            grid_match = Some(located);
        }

        false
    })?;

    if selected.is_some() {
        return Ok(selected);
    }

    if grid_match.is_some() {
        return Ok(grid_match);
    }

    if let Some(interior) = find_interior_cell(plugin, target)? {
        return Ok(Some(interior));
    }

    if !target.is_default() {
        return Ok(None);
    }

    fallback_cell(plugin)
}

/// Finds an interior cell by its editor ID in any part of the plugin.
fn find_interior_cell(
    plugin: &Plugin,
    target: &CellTarget,
) -> Result<Option<LocatedCell>, FormatError> {
    let mut selected = None;

    visit_all_cells(plugin, |located| {
        if located.space.is_interior() && located.editor_id.as_deref() == Some(target.cell.as_str())
        {
            selected = Some(located);

            return true;
        }

        false
    })?;

    Ok(selected)
}

/// Finds an exterior cell at one grid coordinate in a worldspace.
///
/// Cells outside the worldspace's child groups, interior cells, and cells with
/// no grid are skipped. A missing coordinate is not an error.
pub(crate) fn find_cell_at(
    plugin: &Plugin,
    worldspace: Option<&Worldspace>,
    coord: CellCoord,
) -> Result<Option<LocatedCell>, FormatError> {
    let mut selected = None;

    visit_cells(plugin, worldspace, |located| {
        if located.space == (CellSpace::Exterior { coord }) {
            selected = Some(located);

            return true;
        }

        false
    })?;

    Ok(selected)
}

/// An exterior-cell lookup built once per worldspace.
pub(crate) struct CellIndex {
    cells: BTreeMap<CellCoord, LocatedCell>,
}

impl CellIndex {
    /// Builds the grid index from the plugin's exterior cells.
    pub(crate) fn build(
        plugin: &Plugin,
        worldspace: Option<&Worldspace>,
    ) -> Result<Self, FormatError> {
        let mut cells = BTreeMap::new();
        visit_cells(plugin, worldspace, |located| {
            if let CellSpace::Exterior { coord } = located.space {
                cells.entry(coord).or_insert(located);
            }

            false
        })?;

        Ok(Self { cells })
    }

    /// Returns the cell at one grid coordinate.
    pub(crate) fn find(&self, coord: CellCoord) -> Option<LocatedCell> {
        self.cells.get(&coord).cloned()
    }
}

/// Visits exterior cells under a worldspace, stopping when `visit` returns true.
fn visit_cells(
    plugin: &Plugin,
    worldspace: Option<&Worldspace>,
    visit: impl FnMut(LocatedCell) -> bool,
) -> Result<(), FormatError> {
    visit_cells_where(plugin, worldspace, false, visit)
}

/// Visits every cell in the plugin, stopping when `visit` returns true.
fn visit_all_cells(
    plugin: &Plugin,
    visit: impl FnMut(LocatedCell) -> bool,
) -> Result<(), FormatError> {
    visit_cells_where(plugin, None, true, visit)
}

/// Visits cells, optionally including interiors and with an optional world filter.
fn visit_cells_where(
    plugin: &Plugin,
    worldspace: Option<&Worldspace>,
    include_interior: bool,
    mut visit: impl FnMut(LocatedCell) -> bool,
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

        if !include_interior && !is_exterior(&cell) {
            continue;
        }

        let Some(located) = located(cell) else {
            continue;
        };

        if visit(located) {
            return Ok(());
        }
    }

    Ok(())
}

/// Returns the records under a cell's persistent, temporary, and child groups.
///
/// `LAND` and `REFR` are not always direct children of the cell-children
/// group, so the three cell-child group kinds all anchor the same record set.
pub(crate) fn cell_records(plugin: &Plugin, cell: FormId) -> Vec<RecordInfo> {
    let anchors: Vec<usize> = plugin
        .groups()
        .iter()
        .enumerate()
        .filter(|(_, group)| is_cell_child_group(group, cell))
        .map(|(index, _)| index)
        .collect();

    if anchors.is_empty() {
        return Vec::new();
    }

    plugin
        .records()
        .iter()
        .copied()
        .filter(|info| {
            anchors
                .iter()
                .any(|anchor| is_under(plugin.groups(), info.group, *anchor))
        })
        .collect()
}

/// Builds every cell's record list in one pass over the plugin records.
pub(crate) fn build_cell_records(plugin: &Plugin) -> HashMap<FormId, Vec<RecordInfo>> {
    let mut by_cell: HashMap<FormId, Vec<RecordInfo>> = HashMap::new();

    for info in plugin.records() {
        if let Some(cell) = cell_ancestor(plugin.groups(), info.group) {
            by_cell.entry(cell).or_default().push(*info);
        }
    }

    by_cell
}

/// Returns the nearest containing cell FormID for a group.
fn cell_ancestor(groups: &[Group], mut index: Option<usize>) -> Option<FormId> {
    while let Some(current) = index {
        let group = &groups[current];

        if is_cell_child_kind(group.kind)
            && let GroupLabel::FormId { form_id } = group.label
        {
            return Some(form_id);
        }

        index = group.parent;
    }

    None
}

/// Returns whether a cell child group belongs to one of the cell record sets.
fn is_cell_child_kind(kind: GroupKind) -> bool {
    matches!(
        kind,
        GroupKind::CellChildren
            | GroupKind::CellPersistentChildren
            | GroupKind::CellTemporaryChildren
    )
}

/// Returns the first landscape record FormID among cell children.
pub(crate) fn find_landscape_form(records: &[RecordInfo]) -> Option<FormId> {
    records
        .iter()
        .find(|info| info.signature == Signature::LAND && !info.flags.is_deleted())
        .map(|info| info.form_id)
}

/// Parses one cell reference, logging and skipping a malformed record.
pub(crate) fn parse_reference(plugin: &Plugin, info: &RecordInfo) -> Option<Reference> {
    match plugin.record(info.form_id) {
        Ok(Some(Record::Reference { reference })) => Some(reference),
        Ok(_) => None,
        Err(error) => {
            warn!(form_id = ?info.form_id, %error, "cell reference could not be parsed");

            None
        }
    }
}

/// Iterates over the placed references in a cell's record list.
pub(crate) fn placed_references<'a>(
    plugin: &'a Plugin,
    records: &'a [RecordInfo],
) -> impl Iterator<Item = Reference> + 'a {
    records
        .iter()
        .filter(|info| info.signature == Signature::REFR)
        .filter_map(move |info| parse_reference(plugin, info))
}

/// Resolves one plugin-local FormID through the load order.
pub(crate) fn resolve_record<'a>(
    order: &'a LoadOrder,
    source: &Plugin,
    form_id: FormId,
) -> Option<(&'a Plugin, FormId)> {
    let resolved = order.resolve(source, form_id).ok()?;
    let plugin = order.plugins().get(usize::from(resolved.plugin_index()))?;
    let own_index = u8::try_from(plugin.header().masters.len()).ok()?;

    Some((plugin, FormId::from_parts(own_index, resolved.object_id())))
}

/// Builds the file-local FormID a plugin uses for one of its own records.
fn own_record_id(plugin: &Plugin, fallback: FormId) -> Option<FormId> {
    let own_index = u8::try_from(plugin.header().masters.len()).ok()?;

    Some(FormId::from_parts(own_index, fallback.object_id()))
}

/// Looks up a cell record, returning `None` for another signature.
fn cell(plugin: &Plugin, form_id: FormId) -> Result<Option<Cell>, FormatError> {
    match plugin.record(form_id)? {
        Some(Record::Cell { cell }) => Ok(Some(cell)),
        _ => Ok(None),
    }
}

/// Looks up a worldspace record, returning `None` for another signature.
fn worldspace(plugin: &Plugin, form_id: FormId) -> Result<Option<Worldspace>, FormatError> {
    match plugin.record(form_id)? {
        Some(Record::Worldspace { worldspace }) => Ok(Some(worldspace)),
        _ => Ok(None),
    }
}

/// Searches the documented fallback cell FormID.
fn fallback_cell(plugin: &Plugin) -> Result<Option<LocatedCell>, FormatError> {
    let Some(form_id) = own_record_id(plugin, FALLBACK_CELL) else {
        return Ok(None);
    };
    let Some(cell) = cell(plugin, form_id)? else {
        return Ok(None);
    };

    if !is_exterior(&cell) {
        return Ok(None);
    }

    Ok(located(cell))
}

pub(crate) use teleport::teleport_destination;

/// Wraps a selected cell with its exterior coordinate or interior space.
pub(super) fn located(cell: Cell) -> Option<LocatedCell> {
    let space = match cell.is_interior() {
        Some(true) => CellSpace::Interior,
        _ => {
            let grid = cell.grid?;
            CellSpace::Exterior {
                coord: CellCoord::new(grid.x, grid.y),
            }
        }
    };

    Some(LocatedCell {
        form_id: cell.form_id,
        editor_id: cell
            .editor_id
            .as_ref()
            .map(|editor_id| editor_id.as_str().to_string()),
        space,
        has_water: cell.has_water(),
        water_height: cell.water_height,
        water_type: cell.water_type,
    })
}

/// Returns whether a cell record is a live exterior.
fn is_exterior(cell: &Cell) -> bool {
    !cell.flags.is_deleted() && cell.is_interior() != Some(true)
}

/// Returns the world-children group indices for a worldspace.
fn world_child_groups(plugin: &Plugin, worldspace: FormId) -> Option<Vec<usize>> {
    let groups: Vec<usize> = plugin
        .groups()
        .iter()
        .enumerate()
        .filter(|(_, group)| {
            group.kind == GroupKind::WorldChildren
                && matches!(
                    group.label,
                    GroupLabel::FormId { form_id } if form_id == worldspace
                )
        })
        .map(|(index, _)| index)
        .collect();

    if groups.is_empty() {
        None
    } else {
        Some(groups)
    }
}

/// Returns whether a record's group is under one of the worldspace anchors.
fn in_world(plugin: &Plugin, group: Option<usize>, anchors: Option<&[usize]>) -> bool {
    let Some(anchors) = anchors else {
        return true;
    };

    anchors
        .iter()
        .any(|anchor| is_under(plugin.groups(), group, *anchor))
}

/// Returns whether a group or record group is at or below an anchor.
fn is_under(groups: &[Group], mut index: Option<usize>, ancestor: usize) -> bool {
    while let Some(current) = index {
        if current == ancestor {
            return true;
        }

        index = groups.get(current).and_then(|group| group.parent);
    }

    false
}

/// Returns whether a group is one of a cell's child-group kinds.
fn is_cell_child_group(group: &Group, cell: FormId) -> bool {
    is_cell_child_kind(group.kind)
        && matches!(group.label, GroupLabel::FormId { form_id } if form_id == cell)
}

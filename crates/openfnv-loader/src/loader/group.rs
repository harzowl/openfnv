//! Group ancestry lookups for cells and worldspaces.

use openfnv_core::FormId;
use openfnv_formats_esm::{Group, GroupKind, GroupLabel};

/// Returns the nearest enclosing cell-children label.
pub(crate) fn cell(groups: &[Group], group: Option<usize>) -> Option<FormId> {
    find(
        groups,
        group,
        &[
            GroupKind::CellChildren,
            GroupKind::CellPersistentChildren,
            GroupKind::CellTemporaryChildren,
            GroupKind::CellVisibleDistantChildren,
        ],
    )
}

/// Returns the nearest enclosing world-children label.
pub(crate) fn worldspace(groups: &[Group], group: Option<usize>) -> Option<FormId> {
    find(groups, group, &[GroupKind::WorldChildren])
}

/// Walks parents and returns the first matching group label.
fn find(groups: &[Group], mut group: Option<usize>, kinds: &[GroupKind]) -> Option<FormId> {
    while let Some(index) = group {
        let value = groups.get(index)?;

        if kinds.contains(&value.kind)
            && let GroupLabel::FormId { form_id } = value.label
        {
            return Some(form_id);
        }

        group = value.parent;
    }

    None
}

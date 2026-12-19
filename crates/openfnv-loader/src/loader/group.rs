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

/// Returns the nearest enclosing dialogue topic label.
pub(crate) fn topic(groups: &[Group], group: Option<usize>) -> Option<FormId> {
    find(groups, group, &[GroupKind::TopicChildren])
}

/// Returns the nearest enclosing world-children label.
pub(crate) fn worldspace(groups: &[Group], group: Option<usize>) -> Option<FormId> {
    find(groups, group, &[GroupKind::WorldChildren])
}

/// Returns whether a record sits in a cell's persistent-children group.
pub(crate) fn persistent(groups: &[Group], mut group: Option<usize>) -> bool {
    while let Some(index) = group {
        let Some(value) = groups.get(index) else {
            return false;
        };

        if value.kind == GroupKind::CellPersistentChildren {
            return true;
        }

        group = value.parent;
    }

    false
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

//! Display data and weight for inventory item bases.

use openfnv_formats::FormId;
use openfnv_formats::esm::{GameString, LoadOrder, Plugin, Record, Signature};

use super::super::query;
use crate::containers::InventoryKind;

/// Display data and weight for one item base.
pub(crate) struct ItemInfo {
    /// The display label.
    pub(crate) label: String,

    /// How the item is used.
    pub(crate) kind: InventoryKind,

    /// Unit weight from the base record.
    pub(crate) weight: f32,
}

/// Returns display data for one item base.
pub(crate) fn item_info(order: &LoadOrder, plugin: &Plugin, form_id: FormId) -> ItemInfo {
    let Some((item_plugin, item_id)) = query::resolve_record(order, plugin, form_id) else {
        return fallback(form_id);
    };

    match item_plugin.record(item_id).ok().flatten() {
        Some(Record::Weapon { weapon }) => ItemInfo {
            label: display_label(
                weapon.full_name.as_ref(),
                weapon.editor_id.as_ref(),
                form_id,
            ),
            kind: InventoryKind::Weapon,
            weight: weapon.weight.unwrap_or(0.0),
        },
        Some(Record::Model { model_record }) => ItemInfo {
            label: display_label(
                model_record.full_name.as_ref(),
                model_record.editor_id.as_ref(),
                form_id,
            ),
            kind: match model_record.signature {
                Signature::ARMO => InventoryKind::Apparel,
                Signature::ALCH => InventoryKind::Aid,
                _ => InventoryKind::Other,
            },
            weight: model_record.weight.unwrap_or(0.0),
        },
        Some(Record::Static { static_record }) => ItemInfo {
            label: display_label(None, static_record.editor_id.as_ref(), form_id),
            kind: InventoryKind::Other,
            weight: 0.0,
        },
        Some(Record::MovableStatic { movable_static }) => ItemInfo {
            label: display_label(None, movable_static.editor_id.as_ref(), form_id),
            kind: InventoryKind::Other,
            weight: 0.0,
        },
        _ => fallback(form_id),
    }
}

/// Returns a readable fallback for an unresolved item.
fn fallback(form_id: FormId) -> ItemInfo {
    ItemInfo {
        label: format!("item {:08x}", form_id.raw()),
        kind: InventoryKind::Other,
        weight: 0.0,
    }
}

/// Returns the `FULL` name, then the editor ID, then a FormID fallback.
fn display_label(
    full_name: Option<&GameString>,
    editor_id: Option<&GameString>,
    form_id: FormId,
) -> String {
    full_name.or(editor_id).map_or_else(
        || format!("item {:08x}", form_id.raw()),
        |name| name.as_str().to_string(),
    )
}

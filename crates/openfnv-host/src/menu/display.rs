//! Formatting helpers shared by menu labels and disabled colours.

use bevy::prelude::*;
use openfnv_save::SaveEntry;

/// Returns whether a save entry is a quicksave or autosave by its path.
pub(crate) fn is_quick_or_auto(entry: &SaveEntry) -> bool {
    let Some(name) = entry.path.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();

    lower.starts_with("quicksave") || lower.starts_with("autosave")
}

/// Returns a save entry's list prefix: `#0001`, `QUICK` or `AUTO`.
pub(crate) fn entry_prefix(entry: &SaveEntry) -> String {
    if let Some(header) = &entry.header {
        return format!("#{:04}", header.save_number);
    }

    if is_quick_or_auto(entry) {
        return "QUICK".to_string();
    }

    "---".to_string()
}

/// Returns a save entry's location or `Corrupt` for an unreadable header.
pub(crate) fn entry_place(entry: &SaveEntry) -> String {
    entry
        .header
        .as_ref()
        .map_or_else(|| "Corrupt".to_string(), |header| header.location.clone())
}

/// Dims a colour when its menu control is disabled.
pub(crate) fn control_color(color: Color, disabled: bool) -> Color {
    if disabled {
        color.with_alpha(color.alpha() * 0.4)
    } else {
        color
    }
}

//! Pure text and colour formatting for opening modal rows and options.

use openfnv_game::{
    AppearanceModal, MessageModal, Skill, SpecialModal, TagsModal, TraitsModal, eye_color_label,
    face_preset_label, hair_style_label, race_label, sex_label, skin_tone_label, special_attribute,
    special_label,
};

/// Formats message buttons with the selected index marked.
pub(super) fn message_options(message: &MessageModal, selected: usize) -> String {
    let mut out = String::new();

    for (index, label) in message.buttons.iter().enumerate() {
        let active = index == selected.min(message.buttons.len().saturating_sub(1));

        out.push_str(if active { "> " } else { "  " });
        out.push_str(label);
        out.push('\n');
    }

    out.trim_end().to_string()
}

/// Formats the appearance editor rows with the selected field marked.
pub(super) fn appearance_rows(modal: &AppearanceModal) -> String {
    let fields = [
        format!("Gender: {}", sex_label(modal.sex)),
        format!("Race: {}", race_label(&modal.races, modal.race)),
        face_preset_label(modal.draft.face_preset),
        format!(
            "Hair Style: {}",
            hair_style_label(&modal.hair_styles, modal.draft.hair_style)
        ),
        format!("Hair Red: {}", modal.draft.hair_color.red),
        format!("Hair Green: {}", modal.draft.hair_color.green),
        format!("Hair Blue: {}", modal.draft.hair_color.blue),
        format!(
            "Eye Color: {}",
            eye_color_label(&modal.eye_colors, modal.draft.eye_color)
        ),
        format!("Skin Tone: {}", skin_tone_label(modal.draft.skin_tone)),
    ];

    format_rows(
        &fields,
        modal.selected.min(AppearanceModal::field_count() - 1),
    )
}

/// Joins rows with a selected marker on one row.
pub(super) fn format_rows(rows: &[String], selected: usize) -> String {
    let mut out = String::new();

    for (index, row) in rows.iter().enumerate() {
        out.push_str(if index == selected { "> " } else { "  " });
        out.push_str(row);
        out.push('\n');
    }

    out.trim_end().to_string()
}

/// Formats the SPECIAL allocator rows.
pub(super) fn special_rows(modal: &SpecialModal) -> String {
    let mut rows = Vec::new();

    for row in 0..7 {
        let Some(attribute) = special_attribute(row) else {
            continue;
        };
        let value = modal.draft.get(attribute).unwrap_or(0);

        rows.push(format!("{:<12} {value:>2}", special_label(attribute)));
    }

    format_rows(&rows, modal.selected)
}

/// Formats the tag-skill rows.
pub(super) fn tags_rows(modal: &TagsModal) -> String {
    let rows: Vec<String> = Skill::ALL
        .iter()
        .map(|skill| {
            let mark = if modal.selected.contains(skill) {
                "[x]"
            } else {
                "[ ]"
            };

            format!("{mark} {}", skill.label())
        })
        .collect();

    format_rows(&rows, modal.row)
}

/// Formats the trait selection rows.
pub(super) fn traits_rows(modal: &TraitsModal) -> String {
    let rows: Vec<String> = modal
        .eligible
        .iter()
        .map(|option| {
            let mark = if modal.selected.contains(&option.form) {
                "[x]"
            } else {
                "[ ]"
            };

            format!("{mark} {}", option.label)
        })
        .collect();

    format_rows(&rows, modal.row)
}

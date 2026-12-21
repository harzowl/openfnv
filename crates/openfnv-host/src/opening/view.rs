//! Text formatting, visibility and preview updates for the opening UI.

use bevy::ecs::query::QueryData;
use bevy::prelude::Node as UiNode;
use bevy::prelude::*;

use openfnv_game::{
    AppearanceModal, DialogueLineView, MessageModal, OpeningModal, Session, SpecialModal,
    TagsModal, TraitsModal,
};

use super::format::{appearance_rows, message_options, special_rows, tags_rows, traits_rows};
use super::{OpeningFocus, PanelKind, PreviewImage, TextKind};
use crate::SessionHost;
use crate::ui::set_visibility;

/// Mutable text payload queried for one opening text node.
#[derive(QueryData)]
#[query_data(mutable)]
struct OpeningTextPayload {
    /// Text payload displayed by this opening text role.
    text: &'static mut Text,
}

/// Opening text node paired with the role that selects its content.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct OpeningTextQuery {
    /// Opening role matched against each content update.
    kind: &'static TextKind,

    /// Mutable text component receiving the selected content.
    payload: OpeningTextPayload,
}

/// Mutable layout and visibility pair queried for one opening panel.
#[derive(QueryData)]
#[query_data(mutable)]
struct OpeningPanelLayout {
    /// Layout node whose display property follows panel visibility.
    node: &'static mut UiNode,

    /// Bevy visibility paired with the panel layout node.
    visibility: &'static mut Visibility,
}

/// Opening panel paired with its layout node and visibility state.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct OpeningPanelQuery {
    /// Panel role determining which visibility flag applies.
    kind: &'static PanelKind,

    /// Layout node and visibility updated for the panel.
    layout: OpeningPanelLayout,
}

/// Signature string used to reset focus when the active modal changes.
fn modal_signature(modal: Option<&OpeningModal>) -> String {
    match modal {
        Some(OpeningModal::Message { modal: message }) => {
            format!("msg:{}:{}", message.title, message.body)
        }
        Some(OpeningModal::Name { .. }) => "name".to_string(),
        Some(OpeningModal::Appearance { modal }) => format!("app:{}", modal.selected),
        Some(OpeningModal::Special { modal }) => format!("sp:{}", modal.selected),
        Some(OpeningModal::Tags { modal }) => format!("tag:{}:{}", modal.row, modal.selected.len()),
        Some(OpeningModal::Traits { modal }) => {
            format!("tr:{}:{}", modal.row, modal.selected.len())
        }
        None => String::new(),
    }
}

/// Resets the selected opening option when the active modal changes.
fn sync_opening_focus(
    modal: Option<&OpeningModal>,
    signature: &mut String,
    focus: Option<&mut OpeningFocus>,
) {
    let next_signature = modal_signature(modal);

    if *signature == next_signature {
        return;
    }

    *signature = next_signature;

    if let Some(focus) = focus {
        focus.selected = 0;
    }
}

/// Updates the appearance preview image handle on every preview image node.
fn sync_preview_image(
    target: Option<&openfnv_render::AppearancePreviewTarget>,
    preview_images: &mut Query<&mut ImageNode, With<PreviewImage>>,
) {
    let Some(target) = target else {
        return;
    };
    let handle = target.image();

    for mut image in preview_images {
        if image.image != handle {
            image.image = handle.clone();
        }
    }
}

/// Updates all opening UI text, visibility and preview image state.
pub(crate) fn update(
    host: Option<Res<SessionHost>>,
    preview_target: Option<Res<openfnv_render::AppearancePreviewTarget>>,
    mut focus: Option<ResMut<OpeningFocus>>,
    mut signature: Local<String>,
    mut texts: Query<OpeningTextQuery>,
    mut panels: Query<OpeningPanelQuery>,
    mut preview_images: Query<&mut ImageNode, With<PreviewImage>>,
) {
    let Some(host) = host else {
        return;
    };
    let Some(session) = host.session.as_ref() else {
        clear_overlay(&mut texts, &mut panels);

        return;
    };

    let modal = session.opening_modal();
    sync_opening_focus(modal, &mut signature, focus.as_deref_mut());

    let line = session.active_dialogue_line();
    let topics = session.dialogue_topics();
    let menu_open = line.is_none() && !topics.is_empty();
    let selected = focus.as_deref().map_or(0, |focus| focus.selected);
    let preview = matches!(modal, Some(OpeningModal::Appearance { .. }));
    let modal_open = modal.is_some();
    sync_preview_image(preview_target.as_deref(), &mut preview_images);

    set_panels(
        &mut panels,
        modal_open,
        line.is_some() && !modal_open,
        menu_open && !modal_open,
        preview,
    );
    update_modal_text(modal, selected, &mut texts);
    update_dialogue_text(session, line, topics, selected, &mut texts);
    update_hud(session, !modal_open, &mut texts);
}

/// Clears all opening text and panels when no session exists.
fn clear_overlay(texts: &mut Query<OpeningTextQuery>, panels: &mut Query<OpeningPanelQuery>) {
    set_panels(panels, false, false, false, false);

    for kind in [
        TextKind::Hud,
        TextKind::ModalTitle,
        TextKind::ModalBody,
        TextKind::ModalOptions,
        TextKind::ModalHint,
        TextKind::DialogueSpeaker,
        TextKind::DialogueText,
        TextKind::MenuText,
    ] {
        set_text(texts, kind, "");
    }
}

/// Updates the objective HUD text when no modal is covering the scene.
fn update_hud(session: &Session, visible: bool, texts: &mut Query<OpeningTextQuery>) {
    let objectives = session.displayed_objectives();
    let show = visible && session.auto_display_objectives();
    let text = if !show || objectives.is_empty() {
        String::new()
    } else {
        format!("Objectives:\n{}", objectives.join("\n"))
    };

    set_text(texts, TextKind::Hud, &text);
}

/// Updates modal text and options for the active modal.
fn update_modal_text(
    modal: Option<&OpeningModal>,
    selected_button: usize,
    texts: &mut Query<OpeningTextQuery>,
) {
    match modal {
        Some(OpeningModal::Message { modal: message }) => {
            message_text(message, selected_button, texts)
        }
        Some(OpeningModal::Name { modal: name }) => name_text(name, texts),
        Some(OpeningModal::Appearance { modal: appearance }) => appearance_text(appearance, texts),
        Some(OpeningModal::Special { modal: special }) => special_text(special, texts),
        Some(OpeningModal::Tags { modal: tags }) => tags_text(tags, texts),
        Some(OpeningModal::Traits { modal: traits }) => traits_text(traits, texts),
        None => clear_modal_text(texts),
    }
}

/// Formats the message box modal.
fn message_text(message: &MessageModal, selected: usize, texts: &mut Query<OpeningTextQuery>) {
    let title = message.title.as_str();
    let options = message_options(message, selected);
    let hint = if message.buttons.len() > 1 {
        "Left/Right choose - Enter confirm"
    } else {
        "Enter confirm"
    };

    set_text(texts, TextKind::ModalTitle, title);
    set_text(texts, TextKind::ModalBody, &message.body);
    set_text(texts, TextKind::ModalOptions, &options);
    set_text(texts, TextKind::ModalHint, hint);
}

/// Formats the name-entry modal.
fn name_text(name: &openfnv_game::NameModal, texts: &mut Query<OpeningTextQuery>) {
    let body = format!("{}_", name.buffer);

    set_text(texts, TextKind::ModalTitle, "Enter Your Name");
    set_text(texts, TextKind::ModalBody, &body);
    set_text(
        texts,
        TextKind::ModalOptions,
        name.error.as_deref().unwrap_or(""),
    );
    set_text(
        texts,
        TextKind::ModalHint,
        "Type name - Backspace delete - Enter confirm",
    );
}

/// Formats the appearance editor modal.
fn appearance_text(appearance: &AppearanceModal, texts: &mut Query<OpeningTextQuery>) {
    let body = appearance_rows(appearance);

    set_text(texts, TextKind::ModalTitle, "Reflectron Appearance");
    set_text(texts, TextKind::ModalBody, &body);
    set_text(texts, TextKind::ModalOptions, "");
    set_text(
        texts,
        TextKind::ModalHint,
        "Up/Down field - Left/Right change - R reset - Enter done",
    );
}

/// Formats the SPECIAL allocator modal.
fn special_text(special: &SpecialModal, texts: &mut Query<OpeningTextQuery>) {
    let body = special_rows(special);
    let remaining = special.budget as i32 - special.draft.total() as i32;

    set_text(texts, TextKind::ModalTitle, "Vit-o-matic SPECIAL");
    set_text(texts, TextKind::ModalBody, &body);
    set_text(
        texts,
        TextKind::ModalOptions,
        &format!("Points remaining: {remaining}"),
    );
    set_text(
        texts,
        TextKind::ModalHint,
        "Up/Down row - Left/Right adjust - R reset - Enter accept",
    );
}

/// Formats the tag-skill modal.
fn tags_text(tags: &TagsModal, texts: &mut Query<OpeningTextQuery>) {
    let body = tags_rows(tags);

    set_text(texts, TextKind::ModalTitle, "Tag Skills");
    set_text(texts, TextKind::ModalBody, &body);
    set_text(
        texts,
        TextKind::ModalOptions,
        &format!("Selected {} / {}", tags.selected.len(), tags.count),
    );
    set_text(
        texts,
        TextKind::ModalHint,
        "Up/Down row - Space toggle - R reset - Enter done",
    );
}

/// Formats the trait selection modal.
fn traits_text(traits: &TraitsModal, texts: &mut Query<OpeningTextQuery>) {
    let body = traits_rows(traits);

    set_text(texts, TextKind::ModalTitle, "Medical History - Traits");
    set_text(texts, TextKind::ModalBody, &body);
    set_text(
        texts,
        TextKind::ModalOptions,
        &format!("Selected {} / 2", traits.selected.len()),
    );
    set_text(
        texts,
        TextKind::ModalHint,
        "Up/Down row - Space toggle - R reset - Enter continue",
    );
}

/// Clears modal text when no modal is open.
fn clear_modal_text(texts: &mut Query<OpeningTextQuery>) {
    set_text(texts, TextKind::ModalTitle, "");
    set_text(texts, TextKind::ModalBody, "");
    set_text(texts, TextKind::ModalOptions, "");
    set_text(texts, TextKind::ModalHint, "");
}

/// Updates subtitle and topic-menu text.
fn update_dialogue_text(
    session: &Session,
    line: Option<&DialogueLineView>,
    topics: &[openfnv_game::DialogueTopicChoice],
    selected: usize,
    texts: &mut Query<OpeningTextQuery>,
) {
    // TODO(#529): replace the provisional jaw-open movement with `.tri`
    // phoneme morph channels from #29.
    if let Some(line) = line {
        let speaker = session.dialogue_speaker_name(line);

        set_text(texts, TextKind::DialogueSpeaker, &speaker);
        set_text(texts, TextKind::DialogueText, &line.text);
        set_text(texts, TextKind::MenuText, "");

        return;
    }

    if topics.is_empty() {
        set_text(texts, TextKind::DialogueSpeaker, "");
        set_text(texts, TextKind::DialogueText, "");
        set_text(texts, TextKind::MenuText, "");

        return;
    }

    let mut out = String::new();

    let selected = selected.min(topics.len() - 1);

    for (index, choice) in topics.iter().enumerate() {
        out.push_str(if index == selected { "> " } else { "  " });
        out.push_str(&choice.text);
        out.push('\n');
    }

    set_text(texts, TextKind::MenuText, out.trim_end());
    set_text(texts, TextKind::DialogueSpeaker, "");
    set_text(texts, TextKind::DialogueText, "");
}

/// Sets one marked text node when its content changed.
fn set_text(texts: &mut Query<OpeningTextQuery>, kind: TextKind, value: &str) {
    for mut item in texts.iter_mut() {
        if *item.kind == kind && item.payload.text.0 != value {
            item.payload.text.0 = value.to_string();
        }
    }
}

/// Visibility state applied to every opening panel.
#[derive(Clone, Copy)]
struct PanelLayout {
    /// Whether the centered modal panel is shown.
    modal: bool,

    /// Whether the subtitle panel is shown.
    dialogue: bool,

    /// Whether the topic menu panel is shown.
    menu: bool,

    /// Whether the live appearance preview panel is shown.
    preview: bool,
}

/// Shows and hides the opening panels.
fn set_panels(
    panels: &mut Query<OpeningPanelQuery>,
    modal: bool,
    dialogue: bool,
    menu: bool,
    preview: bool,
) {
    let layout = PanelLayout {
        modal,
        dialogue,
        menu,
        preview,
    };

    for mut item in panels.iter_mut() {
        apply_panel(
            item.kind,
            layout,
            &mut item.layout.node,
            &mut item.layout.visibility,
        );
    }
}

/// Applies visibility to one panel entity.
fn apply_panel(
    kind: &PanelKind,
    layout: PanelLayout,
    node: &mut Node,
    visibility: &mut Visibility,
) {
    let visible = match kind {
        PanelKind::Modal => layout.modal,
        PanelKind::Dialogue => layout.dialogue,
        PanelKind::Menu => layout.menu,
        PanelKind::PreviewRoot => layout.preview,
    };

    set_visibility(visible, node, visibility);
}

//! Static Bevy layout for the opening modal, subtitle and topic overlays.

use crate::ui::{absolute_position, column_flex, hidden_display};

use bevy::prelude::Node as UiNode;
use bevy::prelude::*;

use super::{ACCENT, DIALOGUE_WIDTH, HINT, MENU_WIDTH, MODAL_WIDTH, PANEL, PanelKind, TextKind};

/// Spawns the hidden opening overlay.
pub(crate) fn setup(mut commands: Commands) {
    commands
        .spawn((crate::ui::fullscreen_overlay(), OpeningRoot))
        .with_children(|root| {
            spawn_hud(root);
            spawn_modal(root);
            spawn_preview(root);
            spawn_dialogue(root);
            spawn_menu(root);
        });
}

/// Root marker for the opening overlay.
#[derive(Component)]
struct OpeningRoot;

/// Spawns the objective HUD line.
fn spawn_hud(root: &mut ChildSpawnerCommands<'_>) {
    root.spawn((
        Node {
            position_type: absolute_position(),
            left: Val::Px(28.0),
            top: Val::Px(24.0),
            max_width: Val::Px(720.0),
            ..Node::default()
        },
        text_node("", 20.0, ACCENT, TextKind::Hud),
    ));
}

/// Spawns the centered modal panel with text children.
fn spawn_modal(root: &mut ChildSpawnerCommands<'_>) {
    root.spawn(panel_node(
        Val::Percent(50.0),
        Val::Percent(10.0),
        MODAL_WIDTH,
        PanelKind::Modal,
    ))
    .with_children(|modal| {
        modal.spawn(text_node("", 26.0, ACCENT, TextKind::ModalTitle));
        modal.spawn(text_node("", 18.0, Color::WHITE, TextKind::ModalBody));
        modal.spawn(text_node(
            "",
            17.0,
            Color::srgb(0.88, 0.86, 0.72),
            TextKind::ModalOptions,
        ));
        modal.spawn(text_node("", 14.0, HINT, TextKind::ModalHint));
    });
}

/// Layout, background and hidden visibility shared by opening panels.
#[derive(Bundle)]
struct PanelVisuals {
    /// Absolute panel layout node with its anchored offsets.
    node: UiNode,

    /// Panel background colour drawn behind child text.
    background: BackgroundColor,

    /// Initial hidden visibility until the opening state reveals the panel.
    visibility: Visibility,
}

/// Panel entity bundle with its visuals and role marker.
#[derive(Bundle)]
struct PanelBundle {
    /// Node, background and visibility of the panel.
    visuals: PanelVisuals,

    /// Panel role consumed by the opening visibility system.
    kind: PanelKind,
}

/// Text payload, font and colour shared by opening text nodes.
#[derive(Bundle)]
struct TextVisuals {
    /// Text payload written by the opening view system.
    text: Text,

    /// Font size configured for this text role.
    font: TextFont,

    /// Foreground colour configured for this text role.
    color: TextColor,
}

/// Text entity bundle tagged with the opening text role it displays.
#[derive(Bundle)]
struct TextNodeBundle {
    /// Text payload, font and colour of the node.
    visuals: TextVisuals,

    /// Opening text role consumed by the view system.
    kind: TextKind,
}

/// Builds a hidden panel node anchored at an absolute position.
fn panel_node(left: Val, top: Val, width: f32, kind: PanelKind) -> PanelBundle {
    PanelBundle {
        visuals: PanelVisuals {
            node: UiNode {
                position_type: absolute_position(),
                left,
                top,
                width: Val::Px(width),
                margin: UiRect::left(Val::Px(-width / 2.0)),
                padding: UiRect::all(Val::Px(22.0)),
                flex_direction: column_flex(),
                row_gap: Val::Px(12.0),
                display: hidden_display(),
                ..UiNode::default()
            },
            background: BackgroundColor(PANEL),
            visibility: Visibility::Hidden,
        },
        kind,
    }
}

/// Builds one marked text bundle for the opening overlay.
fn text_node(content: &str, size: f32, color: Color, kind: TextKind) -> TextNodeBundle {
    TextNodeBundle {
        visuals: TextVisuals {
            text: Text::new(content),
            font: crate::ui::font(size),
            color: TextColor(color),
        },
        kind,
    }
}

/// Builds one hidden side panel node anchored to the right edge.
fn side_panel_node(top: Val, width: f32, align_items: AlignItems, row_gap: f32) -> Node {
    Node {
        position_type: absolute_position(),
        right: Val::Px(44.0),
        top,
        width: Val::Px(width),
        padding: UiRect::all(Val::Px(16.0)),
        flex_direction: column_flex(),
        align_items,
        row_gap: Val::Px(row_gap),
        display: hidden_display(),
        ..Node::default()
    }
}

/// Spawns the live 3D appearance preview panel.
fn spawn_preview(root: &mut ChildSpawnerCommands<'_>) {
    root.spawn((
        side_panel_node(Val::Px(132.0), 240.0, AlignItems::Center, 10.0),
        BackgroundColor(PANEL),
        Visibility::Hidden,
        PanelKind::PreviewRoot,
    ))
    .with_children(|preview| {
        preview.spawn(text_node("Live Preview", 18.0, ACCENT, TextKind::Hud));
        preview.spawn((
            ImageNode::default(),
            Node {
                width: Val::Px(208.0),
                height: Val::Px(260.0),
                ..Node::default()
            },
            super::PreviewImage,
        ));
        preview.spawn((
            Text::new("Live preview updates with race, hair and eyes."),
            crate::ui::font(13.0),
            TextColor(HINT),
        ));
    });
}

/// Spawns the bottom subtitle panel.
fn spawn_dialogue(root: &mut ChildSpawnerCommands<'_>) {
    root.spawn((
        Node {
            position_type: absolute_position(),
            left: Val::Percent(50.0),
            bottom: Val::Px(48.0),
            width: Val::Px(DIALOGUE_WIDTH),
            margin: UiRect::left(Val::Px(-DIALOGUE_WIDTH / 2.0)),
            padding: UiRect::axes(Val::Px(22.0), Val::Px(14.0)),
            flex_direction: column_flex(),
            row_gap: Val::Px(6.0),
            display: hidden_display(),
            ..Node::default()
        },
        BackgroundColor(PANEL),
        Visibility::Hidden,
        PanelKind::Dialogue,
    ))
    .with_children(|dialogue| {
        dialogue.spawn(text_node("", 17.0, ACCENT, TextKind::DialogueSpeaker));
        dialogue.spawn(text_node("", 20.0, Color::WHITE, TextKind::DialogueText));
        dialogue.spawn(text_node(
            "Enter or click to continue",
            13.0,
            HINT,
            TextKind::DialogueHint,
        ));
    });
}

/// Spawns the right side dialogue topic menu.
fn spawn_menu(root: &mut ChildSpawnerCommands<'_>) {
    root.spawn((
        Node {
            max_height: Val::Percent(64.0),
            overflow: Overflow::clip_y(),
            ..side_panel_node(Val::Percent(28.0), MENU_WIDTH, AlignItems::Stretch, 8.0)
        },
        BackgroundColor(PANEL),
        Visibility::Hidden,
        PanelKind::Menu,
    ))
    .with_children(|menu| {
        let mut title = crate::ui::UiText::new("Choose a response", 18.0);
        title.color = TextColor(ACCENT);
        menu.spawn(title);
        menu.spawn(text_node("", 17.0, Color::WHITE, TextKind::MenuText));
        menu.spawn(text_node(
            "Up/Down select - Enter choose",
            13.0,
            HINT,
            TextKind::MenuHint,
        ));
    });
}

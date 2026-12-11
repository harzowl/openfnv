//! Debug panels for the inventory, container contents and crosshair.

use bevy::prelude::*;

use super::overlay::{
    OVERLAY_FONT_SIZE, OVERLAY_PADDING_PX, OVERLAY_TEXT_COLOR, left_panel, text_panel,
};
use super::{ContainerOverlay, CrosshairState, InventoryOverlay, ItemHoverOverlay};

/// Spawns the hidden debug inventory panel.
pub(super) fn spawn_inventory(mut commands: Commands) {
    commands.spawn((left_panel("Inventory", 260.0), InventoryPanel));
}

/// Spawns the hidden container-contents panel beside the crosshair.
pub(super) fn spawn_container(mut commands: Commands) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            left: Val::Px(0.0),
            top: Val::Px(0.0),
            padding: UiRect::left(Val::Percent(50.0)),
            display: Display::Flex,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::FlexStart,
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                text_panel(
                    "Container",
                    Node {
                        padding: UiRect::all(Val::Px(OVERLAY_PADDING_PX)),
                        margin: UiRect::left(Val::Px(40.0)),
                        max_width: Val::Px(320.0),
                        ..default()
                    },
                ),
                ContainerPanel,
            ));
        });
}

/// Spawns the hidden item-name label under the crosshair.
pub(super) fn spawn_hover(mut commands: Commands) {
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            left: Val::Px(0.0),
            top: Val::Percent(50.0),
            padding: UiRect::top(Val::Px(32.0)),
            display: Display::Flex,
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                text_panel(
                    "",
                    Node {
                        padding: UiRect::all(Val::Px(4.0)),
                        max_width: Val::Px(320.0),
                        ..default()
                    },
                ),
                HoverItemPanel,
            ));
        });
}

/// Draws the loose-item label from the game-written resource.
pub(super) fn sync_hover(
    overlay: Res<ItemHoverOverlay>,
    mut panels: Query<(&mut Text, &mut Visibility), With<HoverItemPanel>>,
) {
    for (mut text, mut visibility) in &mut panels {
        *visibility = if overlay.visible && !overlay.label.is_empty() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        text.0 = overlay.label.clone();
    }
}

/// Draws the inventory panel from the game-written resource.
pub(super) fn sync_inventory(
    overlay: Res<InventoryOverlay>,
    mut panels: Query<(&mut Text, &mut Visibility), With<InventoryPanel>>,
) {
    for (mut text, mut visibility) in &mut panels {
        *visibility = if overlay.visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };

        if overlay.lines.is_empty() {
            text.0 = "Inventory".to_string();
        } else {
            text.0 = overlay.lines.join("\n");
        }
    }
}

/// Draws the container-contents panel from the game-written resource.
pub(super) fn sync_container(
    overlay: Res<ContainerOverlay>,
    mut panels: Query<(&mut Text, &mut Visibility), With<ContainerPanel>>,
) {
    for (mut text, mut visibility) in &mut panels {
        *visibility = if overlay.visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };

        text.0 = if overlay.lines.is_empty() {
            "Container".to_string()
        } else {
            overlay.lines.join("\n")
        };
    }
}

/// Spawns the center-screen debug crosshair.
pub(super) fn spawn_crosshair(mut commands: Commands) {
    commands
        .spawn((Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            top: Val::Px(0.0),
            left: Val::Px(0.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },))
        .with_children(|parent| {
            parent.spawn((
                Text::new("><"),
                TextFont::from_font_size(OVERLAY_FONT_SIZE),
                TextColor(OVERLAY_TEXT_COLOR),
                CrosshairText,
            ));
        });
}

/// Updates the crosshair when an interaction becomes available.
pub(super) fn sync_crosshair(
    state: Res<CrosshairState>,
    mut crosshairs: Query<&mut Text, With<CrosshairText>>,
) {
    let label = if state.interactable { "[><]" } else { "><" };

    for mut text in &mut crosshairs {
        if text.0 != label {
            text.0 = label.to_string();
        }
    }
}

/// Marks the debug crosshair text entity.
#[derive(Component)]
pub(super) struct CrosshairText;

/// Marks the debug inventory text entity.
#[derive(Component)]
pub(super) struct InventoryPanel;

/// Marks the debug container-contents text entity.
#[derive(Component)]
pub(super) struct ContainerPanel;

/// Marks the hover item-name text entity.
#[derive(Component)]
pub(super) struct HoverItemPanel;

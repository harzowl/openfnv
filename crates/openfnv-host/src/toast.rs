//! Temporary top-right toast notifications.
// TODO(#266): remove or replace with the retail notification UI.

use bevy::prelude::*;

use crate::debug::DEBUG_BORDER;

/// How long one toast stays visible, in seconds.
const TOAST_LIFETIME: f32 = 3.0;

/// Width of the top-right toast column in logical pixels.
const TOAST_COLUMN_WIDTH: f32 = 320.0;

/// Background colour of a toast panel.
const TOAST_BACKGROUND: Color = Color::srgba(0.07, 0.08, 0.1, 0.92);

/// Pending messages waiting for the toast UI to spawn them.
#[derive(Resource, Default)]
pub struct Toasts {
    /// Messages queued since the last UI update.
    pending: Vec<String>,
}

impl Toasts {
    /// Queues a toast message for the next update.
    pub fn push(&mut self, message: impl Into<String>) {
        self.pending.push(message.into());
    }
}

/// The top-right toast column root.
#[derive(Component)]
pub(crate) struct ToastRoot;

/// Remaining display time for one toast.
#[derive(Component)]
pub(crate) struct ToastLifetime {
    /// Seconds remaining before this toast is removed.
    remaining: f32,
}

/// Spawns the top-right toast column.
pub(crate) fn setup(mut commands: Commands) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(16.0),
            right: Val::Px(16.0),
            width: Val::Px(TOAST_COLUMN_WIDTH),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            row_gap: Val::Px(8.0),
            ..Node::default()
        },
        ToastRoot,
    ));
}

/// Spawns queued toasts and removes expired ones.
pub(crate) fn update(
    mut commands: Commands,
    time: Res<Time>,
    mut toasts: ResMut<Toasts>,
    root: Query<Entity, With<ToastRoot>>,
    mut active: Query<(Entity, &mut ToastLifetime)>,
) {
    let Ok(root) = root.single() else {
        return;
    };
    let delta = time.delta_secs();

    for message in toasts.pending.drain(..) {
        commands
            .spawn((
                Node {
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    border_radius: BorderRadius::all(Val::Px(4.0)),
                    ..Node::default()
                },
                BackgroundColor(TOAST_BACKGROUND),
                BorderColor::all(DEBUG_BORDER),
                ToastLifetime {
                    remaining: TOAST_LIFETIME,
                },
                ChildOf(root),
            ))
            .with_children(|toast| {
                toast.spawn((
                    Text::new(message),
                    TextFont {
                        font_size: bevy::text::FontSize::Px(16.0),
                        ..TextFont::default()
                    },
                    TextColor(Color::WHITE),
                ));
            });
    }

    for (entity, mut lifetime) in &mut active {
        lifetime.remaining -= delta;

        if lifetime.remaining <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

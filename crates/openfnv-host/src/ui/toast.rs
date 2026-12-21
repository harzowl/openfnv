//! Top-right toast notifications.

use crate::ui::{absolute_position, column_flex};

use bevy::ecs::query::QueryData;
use bevy::prelude::*;

use crate::debug::OVERLAY_BACKGROUND;

/// How long one toast stays visible, in seconds.
const TOAST_LIFETIME: f32 = 3.0;

/// Width of the top-right toast column in logical pixels.
const TOAST_COLUMN_WIDTH: f32 = 320.0;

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
            position_type: absolute_position(),
            top: Val::Px(16.0),
            right: Val::Px(16.0),
            width: Val::Px(TOAST_COLUMN_WIDTH),
            flex_direction: column_flex(),
            align_items: AlignItems::FlexEnd,
            row_gap: Val::Px(8.0),
            ..Node::default()
        },
        ToastRoot,
    ));
}

/// Entity queried for one active toast.
#[derive(QueryData)]
struct ToastEntityQuery {
    /// Entity despawned when the toast lifetime expires.
    entity: Entity,
}

/// Active toast entity paired with its remaining lifetime.
#[derive(QueryData)]
#[query_data(mutable)]
pub(crate) struct ActiveToastQuery {
    /// Remaining display time decremented each frame.
    lifetime: &'static mut ToastLifetime,

    /// Entity owning the active toast node.
    owner: ToastEntityQuery,
}

/// Spawns queued toasts and removes expired ones.
pub(crate) fn update(
    mut commands: Commands,
    time: Res<Time>,
    mut toasts: ResMut<Toasts>,
    root: Query<Entity, With<ToastRoot>>,
    mut active: Query<ActiveToastQuery>,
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
                    ..Node::default()
                },
                BackgroundColor(OVERLAY_BACKGROUND),
                ToastLifetime {
                    remaining: TOAST_LIFETIME,
                },
                ChildOf(root),
            ))
            .with_children(|toast| {
                toast.spawn(crate::ui::UiText::body(message));
            });
    }

    for mut toast in &mut active {
        toast.lifetime.remaining -= delta;

        if toast.lifetime.remaining <= 0.0 {
            commands.entity(toast.owner.entity).despawn();
        }
    }
}

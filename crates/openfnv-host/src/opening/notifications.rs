//! Non-modal opening notification forwarding.

use bevy::prelude::*;
use openfnv_game::MessageModal;

use crate::SessionHost;
use crate::ui::toast::Toasts;

/// Formats one non-modal opening message for the host notification area.
fn notification_text(message: MessageModal) -> String {
    let title = message.title.trim();
    let body = message.body.trim();

    if title.is_empty() {
        body.to_string()
    } else if body.is_empty() {
        title.to_string()
    } else {
        format!("{title}\n{body}")
    }
}

/// Drains non-modal opening notifications into host toasts.
pub(crate) fn forward_notifications(
    mut host: Option<ResMut<SessionHost>>,
    mut toasts: Option<ResMut<Toasts>>,
) {
    let Some(host) = host.as_deref_mut() else {
        return;
    };
    let Some(session) = host.session.as_mut() else {
        return;
    };
    let notifications = session.take_opening_notifications();

    if notifications.is_empty() {
        return;
    }

    let Some(toasts) = toasts.as_deref_mut() else {
        return;
    };

    for message in notifications {
        toasts.push(notification_text(message));
    }
}

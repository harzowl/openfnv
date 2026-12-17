//! Read-only console handlers backed by the player pose.

use openfnv_core::Radians;
use openfnv_data::Rotation;

use super::super::CommandResult;
use super::super::parser::{Invocation, PLAYER_REFERENCE};
use crate::{DataDirectory, SessionHost};

/// Which player reference pose component a query handler prints.
#[derive(Clone, Copy)]
enum PoseComponent {
    /// Reference feet position coordinates.
    Position,

    /// Reference rotation angle coordinates.
    Angles,
}

/// Prints one player position axis.
fn get_pos(
    invocation: Invocation,
    host: &mut SessionHost,
    _data: Option<&DataDirectory>,
) -> CommandResult {
    query_axis(invocation, host, PoseComponent::Position)
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("GetPos", get_pos)
}

/// Prints one player rotation angle axis.
fn get_angle(
    invocation: Invocation,
    host: &mut SessionHost,
    _data: Option<&DataDirectory>,
) -> CommandResult {
    query_axis(invocation, host, PoseComponent::Angles)
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("GetAngle", get_angle)
}

/// Prints one validated axis component resolved for the player reference.
fn query_axis(
    invocation: Invocation,
    host: &SessionHost,
    component: PoseComponent,
) -> CommandResult {
    if invocation.owner != Some(PLAYER_REFERENCE) {
        return CommandResult::error("Unsupported reference.");
    }

    let Some(axis) = invocation.axis(0) else {
        return CommandResult::failed(invocation.usage());
    };
    let Some((position, angles)) = pose_axes(host) else {
        return CommandResult::done();
    };
    let values = match component {
        PoseComponent::Position => position,
        PoseComponent::Angles => angles,
    };

    CommandResult::ok(vec![format!(
        "{} = {:.2}",
        axis.label(),
        values[axis.index()]
    )])
}

/// Returns the player's reference feet position and reference angle degrees.
fn pose_axes(host: &SessionHost) -> Option<([f32; 3], [f32; 3])> {
    let pose = host.pose()?;
    let position = pose.transform.position;
    let feet = [position.x, position.y, position.z - pose.center_height];
    let reference = Rotation::new(
        Radians::new(-pose.transform.rotation.pitch),
        Radians::ZERO,
        Radians::new(-pose.transform.rotation.yaw),
    );
    let angles = [
        reference.pitch.to_degrees(),
        reference.roll.to_degrees(),
        reference.yaw.to_degrees(),
    ];

    Some((feet, angles))
}

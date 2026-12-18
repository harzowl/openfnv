//! Read-only console handlers backed by the player pose.

use openfnv_core::{FormId, Radians};
use openfnv_data::{Rotation, Transform};

use super::super::CommandResult;
use super::super::parser::{Invocation, PLAYER_REFERENCE};
use super::ConsoleContext;
use crate::SessionHost;

/// Which player reference pose component a query handler prints.
#[derive(Clone, Copy)]
enum PoseComponent {
    /// Reference feet position coordinates.
    Position,

    /// Reference rotation angle coordinates.
    Angles,
}

/// Prints one player position axis.
fn get_pos(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    query_axis(invocation, context.host, PoseComponent::Position)
}

inventory::submit! {
    crate::console::commands::handlers::HandlerRegistration::new("GetPos", get_pos)
}

/// Prints one player rotation angle axis.
fn get_angle(invocation: Invocation, context: ConsoleContext<'_>) -> CommandResult {
    query_axis(invocation, context.host, PoseComponent::Angles)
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
    let Some(axis) = invocation.axis(0) else {
        return CommandResult::failed(invocation.usage());
    };
    let Some(owner) = invocation.owner else {
        return CommandResult::error("Unsupported reference.");
    };
    let Some((position, angles)) = owner_axes(host, owner) else {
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

/// Returns one reference's feet position and reference angle degrees.
fn owner_axes(host: &SessionHost, owner: FormId) -> Option<([f32; 3], [f32; 3])> {
    if owner == PLAYER_REFERENCE {
        return pose_axes(host);
    }

    let session = host.session.as_ref()?;
    let transform = session.with_world(|world| world.reference_transform(owner))?;

    Some(transform_axes(transform))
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

/// Converts one stored reference transform to console axes.
fn transform_axes(transform: Transform) -> ([f32; 3], [f32; 3]) {
    let position = transform.position;
    let rotation = transform.rotation;

    (
        [position.x, position.y, position.z],
        [
            rotation.pitch.to_degrees(),
            rotation.roll.to_degrees(),
            rotation.yaw.to_degrees(),
        ],
    )
}

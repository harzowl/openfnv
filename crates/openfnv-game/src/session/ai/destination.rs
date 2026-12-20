//! Package destinations, approach radii and furniture model markers.

use std::collections::BTreeMap;

use openfnv_core::{FormId, Position};
use openfnv_data::Package;

use super::Session;
use super::facing::wrap_angle;

/// Player reference form used by package conditions.
const PLAYER_REFERENCE: FormId = FormId::from_raw(0x0000_0014);

/// Retail fallback search radius when a package location resolves to no radius.
const MIN_LOCATION_RADIUS_SETTING: &str = "iAIDistanceRadiusMinLocation";

/// Retail fallback for the minimum location radius setting.
const DEFAULT_MIN_LOCATION_RADIUS: f32 = 100.0;

/// Retail approach radius for a furniture package location without an explicit radius.
const FURNITURE_APPROACH_RADIUS: f32 = 10.0;

/// Retail approach radius for an XMarker or XMarkerHeading location.
const MARKER_APPROACH_RADIUS: f32 = 20.0;

/// One furniture model marker in model space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FurnitureMarker {
    /// Marker position in the furniture model's local space.
    pub position: Position,

    /// Marker heading in radians relative to the furniture reference.
    pub heading: f32,

    /// Marker kind or index byte from the model.
    pub kind: u8,
}

impl Session {
    /// Replaces the furniture model marker table keyed by furniture base form.
    pub fn set_furniture_markers(&mut self, markers: BTreeMap<FormId, Vec<FurnitureMarker>>) {
        self.furniture_markers = markers;

        let actors: Vec<FormId> = self.ai.actors.keys().copied().collect();

        for actor in actors {
            let Some(package) = self.ai.actors.get(&actor).and_then(|state| state.package) else {
                continue;
            };
            let Some(package_data) =
                self.with_world(|world| world.package_by_form(package).cloned())
            else {
                continue;
            };
            let (target, target_yaw) = self.resolve_package_destination(actor, &package_data);

            if let Some(state) = self.ai.actors.get_mut(&actor) {
                if state.target != target {
                    state.path.clear();
                    state.path_index = 0;
                }

                state.target = target;
                state.target_yaw = target_yaw;
            }
        }
    }

    /// Returns the approach radius for an actor's active package.
    pub(super) fn actor_arrival_radius(&self, actor: FormId) -> f32 {
        let Some(package) = self.active_actor_package(actor) else {
            return DEFAULT_MIN_LOCATION_RADIUS;
        };

        self.with_world(|world| {
            let Some(package) = world.package_by_form(package) else {
                return DEFAULT_MIN_LOCATION_RADIUS;
            };

            if package.location.radius != 0 {
                return package.location.radius.max(0) as f32;
            }

            if let Some(reference) = package.location.reference() {
                return reference_arrival_radius(world, reference);
            }

            world
                .game_setting_int(MIN_LOCATION_RADIUS_SETTING)
                .map_or(DEFAULT_MIN_LOCATION_RADIUS, |value| value.max(0) as f32)
        })
    }

    /// Resolves a package's destination world position and arrival heading.
    pub(crate) fn resolve_package_destination(
        &self,
        actor: FormId,
        package: &Package,
    ) -> (Option<Position>, Option<f32>) {
        if actor == PLAYER_REFERENCE {
            return (None, None);
        }

        let Some(reference) = package.location.reference() else {
            return (None, None);
        };
        let Some(transform) = self.actor_world_transform(reference) else {
            return (None, None);
        };
        let furniture_base = self.with_world(|world| {
            let base = world.reference_base(reference)?;

            world.furniture_by_form(base).map(|_| base)
        });

        if let Some(base) = furniture_base
            && let Some(markers) = self.furniture_markers.get(&base)
            && !markers.is_empty()
        {
            let actor_position = self
                .actor_world_transform(actor)
                .map_or(transform.position, |transform| transform.position);
            let rotation = transform.rotation.matrix();
            let marker = markers
                .iter()
                .min_by(|left, right| {
                    let left = marker_world_position(transform.position, rotation, left.position);
                    let right = marker_world_position(transform.position, rotation, right.position);

                    distance_squared(left, actor_position)
                        .total_cmp(&distance_squared(right, actor_position))
                })
                .expect("non-empty markers");
            let position = marker_world_position(transform.position, rotation, marker.position);
            let yaw = wrap_angle(marker.heading + transform.rotation.yaw);

            return (Some(position), Some(yaw));
        }

        (Some(transform.position), Some(transform.rotation.yaw))
    }

    /// Resolves the active package's destination heading, when present.
    pub(super) fn package_target_yaw(&self, actor: FormId) -> Option<f32> {
        self.ai
            .actors
            .get(&actor)
            .and_then(|state| state.target_yaw)
    }
}

/// Returns the retail approach radius for one reference-typed package location.
fn reference_arrival_radius(world: &openfnv_world::World, reference: FormId) -> f32 {
    let Some(base) = world.reference_base(reference) else {
        return 20.0;
    };

    if world.furniture_by_form(base).is_some() {
        return FURNITURE_APPROACH_RADIUS;
    }

    if is_marker_base(world, base) {
        return MARKER_APPROACH_RADIUS;
    }

    world
        .reference_base_bounds(reference)
        .map_or(20.0, |bounds| bound_radius(bounds) + 20.0)
}

/// Transforms one local furniture marker position into the reference's world space.
fn marker_world_position(
    origin: Position,
    rotation: openfnv_core::RotationMatrix,
    local: Position,
) -> Position {
    let rotated = rotation.apply_position(local);

    Position::new(
        origin.x + rotated.x,
        origin.y + rotated.y,
        origin.z + rotated.z,
    )
}

/// Returns squared 3D distance between two positions.
fn distance_squared(left: Position, right: Position) -> f32 {
    let dx = left.x - right.x;
    let dy = left.y - right.y;
    let dz = left.z - right.z;

    dx * dx + dy * dy + dz * dz
}

/// Returns whether a base form is an XMarker or XMarkerHeading marker.
fn is_marker_base(world: &openfnv_world::World, base: FormId) -> bool {
    if matches!(base.object_id().raw(), 0x34 | 0x3b) {
        return true;
    }

    world
        .form(base)
        .and_then(|handle| world.static_data(handle))
        .and_then(|data| data.editor_id.as_deref())
        .is_some_and(|name| {
            name.eq_ignore_ascii_case("XMarker") || name.eq_ignore_ascii_case("XMarkerHeading")
        })
}

/// Returns a base's bounding radius from its object bounds diagonal.
fn bound_radius(bounds: openfnv_data::ObjectBounds) -> f32 {
    let dx = bounds.max.x - bounds.min.x;
    let dy = bounds.max.y - bounds.min.y;
    let dz = bounds.max.z - bounds.min.z;

    (dx * dx + dy * dy + dz * dz).sqrt() * 0.5
}

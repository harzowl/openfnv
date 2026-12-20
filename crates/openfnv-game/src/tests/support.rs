//! Shared builders for synthetic game test worlds.

use openfnv_core::{FormId, Position, Radians};
use openfnv_data::{
    ActorBase, Furniture, Package, PackageLocation, RecordKind, Reference as ReferenceData,
    Rotation, Static, Transform,
};
use openfnv_world::World;

/// Places one reference at a game-space position and yaw.
pub(crate) fn place_reference(
    world: &mut World,
    cell: FormId,
    form: FormId,
    base: FormId,
    position: Position,
    yaw: f32,
) {
    let cell = world.cell_by_id(cell).expect("cell");
    let base_handle = world.form(base).expect("base handle");
    let form = world
        .add_form(form, RecordKind::Reference, 0)
        .expect("reference form");

    world
        .place_reference(
            form,
            base_handle,
            cell,
            ReferenceData {
                base,
                transform: Transform::new(position, Rotation::yaw(Radians::new(yaw))),
                scale: 1.0,
                ..ReferenceData::default()
            },
        )
        .expect("place reference");
}

/// Adds one actor base record for a placed actor.
pub(crate) fn add_actor_base(world: &mut World, base_raw: u32) -> FormId {
    let base = FormId::from_raw(base_raw);
    let handle = world
        .add_form(base, RecordKind::ActorBase, 0)
        .expect("actor base");

    world
        .set_actor_base(handle, ActorBase::default())
        .expect("actor base data");

    base
}

/// Adds one placed actor reference with a fresh actor base.
pub(crate) fn add_actor(
    world: &mut World,
    cell: FormId,
    actor: FormId,
    position: Position,
    yaw: f32,
) {
    let base = add_actor_base(world, actor.raw() + 0x1000);

    place_reference(world, cell, actor, base, position, yaw);
}

/// Adds one static target reference.
pub(crate) fn add_static_target(
    world: &mut World,
    cell: FormId,
    base_raw: u32,
    form_raw: u32,
    position: Position,
    yaw: f32,
) -> FormId {
    let base = FormId::from_raw(base_raw);
    let handle = world
        .add_form(base, RecordKind::Static, 0)
        .expect("target base");

    world
        .set_static(handle, Static::default())
        .expect("target static");

    let form = FormId::from_raw(form_raw);

    place_reference(world, cell, form, base, position, yaw);

    form
}

/// Adds one furniture target reference.
pub(crate) fn add_furniture_target(
    world: &mut World,
    cell: FormId,
    base_id: u32,
    placed_id: u32,
    at: Position,
    heading: f32,
) -> FormId {
    let furniture_base = FormId::from_raw(base_id);
    let handle = world
        .add_form(furniture_base, RecordKind::Furniture, 0)
        .expect("furniture base");

    world
        .set_furniture(handle, Furniture::default())
        .expect("furniture data");

    let placed = FormId::from_raw(placed_id);
    place_reference(world, cell, placed, furniture_base, at, heading);

    placed
}

/// Adds one package targeting a reference.
pub(crate) fn add_reference_package(
    world: &mut World,
    package_raw: u32,
    target: FormId,
    radius: i32,
) -> FormId {
    let package_form = FormId::from_raw(package_raw);
    let package = world
        .add_form(package_form, RecordKind::Package, 0)
        .expect("package form");

    world
        .set_package(
            package,
            Package {
                kind: 6,
                location: PackageLocation {
                    location_type: 0,
                    value: target.raw(),
                    radius,
                },
                ..Package::default()
            },
        )
        .expect("package data");

    package_form
}

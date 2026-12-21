//! Base image-space selection tests.

use openfnv_data::{Cell as CellData, ImageSpace, Named, RecordKind, Worldspace};

use crate::{CellHandle, FormHandle, World};

use super::{add, cell_value, id};

fn add_image_space(world: &mut World, raw: u32, editor_id: &str) -> FormHandle {
    let form = add(world, raw, RecordKind::ImageSpace);
    world
        .set_image_space(
            form,
            ImageSpace {
                editor_id: Some(editor_id.to_string()),
                ..ImageSpace::default()
            },
        )
        .expect("image space");

    form
}

fn set_worldspace(world: &mut World, raw: u32, data: Worldspace) -> FormHandle {
    let form = add(world, raw, RecordKind::Worldspace);
    world.set_worldspace(form, data).expect("worldspace");

    form
}

fn add_cell(world: &mut World, raw: u32, data: CellData, space: Option<FormHandle>) -> CellHandle {
    let form = add(world, raw, RecordKind::Cell);

    world.add_cell(form, data, space).expect("cell")
}

fn parent_space(world: &mut World) -> FormHandle {
    set_worldspace(
        world,
        0x801,
        Worldspace {
            image_space: Some(id(0x810)),
            ..Worldspace::default()
        },
    )
}

fn child_space(world: &mut World, flags: u16) -> FormHandle {
    set_worldspace(
        world,
        0x800,
        Worldspace {
            parent: Some(id(0x801)),
            inheritance: openfnv_data::WorldspaceInheritance {
                parent_use_flags: flags,
                ..openfnv_data::WorldspaceInheritance::default()
            },
            ..Worldspace::default()
        },
    )
}

fn assert_space(world: &World, cell: CellHandle, expected: &str) {
    let actual = world
        .usable_image_space(cell)
        .and_then(|space| space.editor_id.as_deref());

    assert_eq!(actual, Some(expected));
}

#[test]
fn cell_image_space_wins_over_its_worldspace() {
    let mut world = World::new();
    add_image_space(&mut world, 0x810, "CellSpace");
    add_image_space(&mut world, 0x811, "WorldSpace");

    let space = set_worldspace(
        &mut world,
        0x800,
        Worldspace {
            image_space: Some(id(0x811)),
            ..Worldspace::default()
        },
    );
    let data = CellData {
        image_space: Some(id(0x810)),
        ..cell_value(0, 0)
    };

    let cell = add_cell(&mut world, 0x900, data, Some(space));

    assert_space(&world, cell, "CellSpace");
}

#[test]
fn exterior_cells_follow_the_parent_image_space_flag() {
    for (flags, expected) in [(1 << 5, "ParentSpace"), (0, "DefaultExterior")] {
        let mut world = World::new();
        add_image_space(&mut world, 0x810, "ParentSpace");
        add_image_space(&mut world, 0x161, "DefaultExterior");
        parent_space(&mut world);

        let child = child_space(&mut world, flags);
        let cell = add_cell(&mut world, 0x900, cell_value(0, 0), Some(child));

        assert_space(&world, cell, expected);
    }
}

#[test]
fn interiors_use_the_interior_default_and_fake_exteriors_use_the_exterior_default() {
    let mut world = World::new();
    add_image_space(&mut world, 0x160, "DefaultInterior");
    add_image_space(&mut world, 0x161, "DefaultExterior");

    let interior = add_cell(&mut world, 0x900, CellData::default(), None);
    let fake_data = CellData {
        named: Named {
            flags: 0x80,
            ..Named::default()
        },
        ..CellData::default()
    };

    let fake = add_cell(&mut world, 0x901, fake_data, None);

    assert_space(&world, interior, "DefaultInterior");
    assert_space(&world, fake, "DefaultExterior");
}

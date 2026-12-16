use openfnv_core::{Radians, Seconds};

use bevy::prelude::*;
use openfnv_core::FormId;
use openfnv_data::{Position, Reference as ReferenceData, Rotation, Static, Teleport, Transform};
use openfnv_game::Session;
use openfnv_physics::PhysicsWorld;
use openfnv_world::World;

use super::{advance, app, flat_cell};
use crate::SessionHost;
use crate::ui::crosshair::{CrosshairOutline, CrosshairText};

fn add_door(world: &mut World, cell_id: FormId) -> FormId {
    let cell = world.cell_by_id(cell_id).expect("cell");
    let base = world
        .add_form(FormId::from_raw(0x802), openfnv_data::RecordKind::Static, 0)
        .expect("base");
    world.set_static(base, Static::default()).expect("static");

    let form = world
        .add_form(
            FormId::from_raw(0x805),
            openfnv_data::RecordKind::Reference,
            0,
        )
        .expect("reference");
    world
        .place_reference(
            form,
            base,
            cell,
            ReferenceData {
                editor_id: None,
                base: FormId::from_raw(0x802),
                transform: Transform::new(Position::new(14_336.0, 18_432.0, 0.0), Rotation::ZERO),
                scale: 1.0,
                initially_disabled: false,
                enable_parent: None,
                teleport: Some(Teleport {
                    door: FormId::from_raw(0x803),
                    transform: Transform::default(),
                }),
            },
        )
        .expect("place door");

    FormId::from_raw(0x805)
}

fn door_host() -> Session {
    let (mut world, cell_id) = flat_cell();
    let door = add_door(&mut world, cell_id);
    let mut session = Session::new(world, cell_id, 2).expect("session");
    let mut physics = PhysicsWorld::new(openfnv_core::Acceleration::new(0.0, 0.0, -800.0));
    let hull = openfnv_test_support::box_hull(
        Position::new(14_336.0, 18_512.0, 110.0),
        openfnv_core::Extents::new(25.0, 5.0, 50.0),
    );
    assert!(physics.add_owned_static_convex_hull(door, &hull).is_some());
    assert!(session.replace_physics(physics, cell_id));

    session
}

fn named_crosshair_text(app: &mut App) -> String {
    app.world_mut()
        .query_filtered::<&Text, With<CrosshairText>>()
        .iter(app.world())
        .map(|text| text.0.clone())
        .next()
        .expect("crosshair text")
}

#[test]
fn crosshair_starts_as_plain_chevrons() {
    let mut app = app();
    app.update();

    assert_eq!(named_crosshair_text(&mut app), "><");
}

fn door_app() -> App {
    let mut app = app();
    app.world_mut().resource_mut::<SessionHost>().session = Some(door_host());
    app.update();

    app
}

#[test]
fn crosshair_brackets_an_activatable_door() {
    let mut app = door_app();

    assert_eq!(named_crosshair_text(&mut app), "[><]");
}

#[test]
fn crosshair_clears_when_not_aiming_at_the_door() {
    let mut app = door_app();
    assert_eq!(named_crosshair_text(&mut app), "[><]");

    let mut host = app.world_mut().resource_mut::<SessionHost>();
    let session = host.session.as_mut().expect("session");
    session.step(
        openfnv_game::Input {
            look: Rotation::yaw(Radians::new(std::f32::consts::PI)),
            ..openfnv_game::Input::default()
        },
        Seconds::new(0.0),
    );
    advance(&mut app, 1.0 / 60.0);

    assert_eq!(named_crosshair_text(&mut app), "><");
}

#[test]
fn crosshair_has_a_slight_black_outline() {
    let mut app = app();
    app.update();

    let world = app.world_mut();
    let mut outline = world.query_filtered::<(&Text, &TextColor), With<CrosshairOutline>>();
    let labels: Vec<_> = outline
        .iter(world)
        .map(|(text, color)| (text.0.clone(), color.0))
        .collect();

    assert_eq!(labels.len(), 8);
    assert!(
        labels
            .iter()
            .all(|(text, color)| text == "><" && *color == Color::BLACK)
    );
}

#[test]
fn crosshair_outline_tracks_the_activation_label() {
    let mut app = door_app();

    let world = app.world_mut();
    let mut outline = world.query_filtered::<&Text, With<CrosshairOutline>>();

    assert!(outline.iter(world).all(|text| text.0 == "[><]"));
}

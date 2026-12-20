//! Retail HUD reticle tests.

use bevy::prelude::*;
use openfnv_core::{Extents, FormId, Position, Radians, Seconds};
use openfnv_data::{Reference as ReferenceData, Rotation, Static, Teleport, Transform};
use openfnv_game::Session;
use openfnv_physics::PhysicsWorld;
use openfnv_world::World;

use super::{advance, app, flat_cell};
use crate::SessionHost;
use crate::menu::StartMenu;
use crate::ui::reticle::{ReticleImage, ReticleLayout, ReticleRoot, layout, texture_path};

#[test]
fn reticle_uses_the_retail_textures_and_template_layout() {
    assert_eq!(texture_path(false), r"Interface\HUD\glow_crosshair.dds");
    assert_eq!(
        texture_path(true),
        r"Interface\HUD\glow_crosshair_filled.dds"
    );

    let shape = layout(1920.0, 1080.0);
    assert!((shape.left - 923.4375).abs() < 0.01, "{shape:?}");
    assert!((shape.top - 504.5625).abs() < 0.01, "{shape:?}");
    assert_eq!(
        shape,
        ReticleLayout {
            left: shape.left,
            top: shape.top,
            width: 72.0,
            height: 72.0,
        }
    );
}

#[test]
fn reticle_is_an_image_not_text_and_tracks_activation_targets() {
    let mut plain_app = app();
    plain_app.update();

    let world = plain_app.world_mut();

    let images = world.query::<&ReticleImage>().iter(world).count();
    assert_eq!(images, 1);
    assert!(
        world
            .query::<&Text>()
            .iter(world)
            .all(|text| text.0 != "><" && text.0 != "[><]")
    );

    let world = plain_app.world_mut();

    let image_node = world
        .query::<(&ImageNode, &ReticleImage)>()
        .iter(world)
        .count();
    assert_eq!(image_node, 1);

    let mut door_app = app();
    door_app.world_mut().resource_mut::<SessionHost>().session = Some(door_session());
    door_app.update();
    advance(&mut door_app, 1.0 / 60.0);
    assert!(named_filled(&mut door_app));

    let mut host = door_app.world_mut().resource_mut::<SessionHost>();

    let session = host.session.as_mut().expect("session");
    session.step(
        openfnv_game::Input {
            look: Rotation::yaw(Radians::new(std::f32::consts::PI)),
            ..openfnv_game::Input::default()
        },
        Seconds::new(0.0),
    );
    advance(&mut door_app, 1.0 / 60.0);
    assert!(!named_filled(&mut door_app));
}

fn named_filled(app: &mut App) -> bool {
    app.world_mut()
        .query::<&ReticleImage>()
        .single(app.world())
        .expect("reticle image")
        .filled
}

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
                ..Default::default()
            },
        )
        .expect("place door");

    FormId::from_raw(0x805)
}

fn door_session() -> Session {
    let (mut world, cell_id) = flat_cell();

    let door = add_door(&mut world, cell_id);

    let mut session = Session::new(world, cell_id, 2).expect("session");

    let mut physics = PhysicsWorld::new(openfnv_core::Acceleration::new(0.0, 0.0, -800.0));

    let hull = openfnv_test_support::box_hull(
        Position::new(14_336.0, 18_512.0, 110.0),
        Extents::new(25.0, 5.0, 50.0),
    );
    assert!(physics.add_owned_static_convex_hull(door, &hull).is_some());
    assert!(session.replace_physics(physics, cell_id));

    session
}

#[test]
fn retail_reticle_textures_decode_when_available() {
    let Some(data_dir) = std::env::var_os("OPENFNV_GAME_DATA_DIR") else {
        return;
    };

    let assets = openfnv_assets::AssetSource::open(data_dir).expect("archives");

    for path in [texture_path(false), texture_path(true)] {
        let bytes = assets.read_texture(path).expect("reticle texture");

        let image = openfnv_render::image_from_shared_bytes(bytes).expect("decode reticle texture");
        assert_eq!(
            (
                image.texture_descriptor.size.width,
                image.texture_descriptor.size.height
            ),
            (64, 64)
        );
    }
}

fn reticle_visible(app: &mut App) -> bool {
    let node = app
        .world_mut()
        .query_filtered::<&Node, With<ReticleRoot>>()
        .single(app.world())
        .expect("reticle root");

    node.display != Display::None
}

#[test]
fn reticle_hide_rules_follow_the_host_and_gameplay_settings() {
    let mut app = app();
    app.insert_resource(openfnv_render::RenderSettings::default());
    app.update();
    assert!(reticle_visible(&mut app));

    app.world_mut()
        .resource_mut::<crate::debug::DebugUi>()
        .panel_visible = true;
    advance(&mut app, 1.0 / 60.0);
    assert!(!reticle_visible(&mut app));

    app.world_mut()
        .resource_mut::<crate::debug::DebugUi>()
        .panel_visible = false;
    advance(&mut app, 1.0 / 60.0);
    assert!(reticle_visible(&mut app));

    app.world_mut()
        .resource_mut::<StartMenu>()
        .open_title(None, None);
    advance(&mut app, 1.0 / 60.0);
    assert!(!reticle_visible(&mut app));

    app.world_mut().resource_mut::<StartMenu>().close();
    advance(&mut app, 1.0 / 60.0);
    assert!(reticle_visible(&mut app));

    app.world_mut()
        .resource_mut::<openfnv_render::RenderSettings>()
        .settings_mut()
        .gameplay
        .crosshair = false;
    advance(&mut app, 1.0 / 60.0);
    assert!(!reticle_visible(&mut app));

    app.world_mut()
        .resource_mut::<openfnv_render::RenderSettings>()
        .settings_mut()
        .gameplay
        .crosshair = true;
    app.world_mut()
        .resource_mut::<crate::console::ConsoleState>()
        .set_open(true);
    advance(&mut app, 1.0 / 60.0);
    assert!(reticle_visible(&mut app));
}

mod screenshot;

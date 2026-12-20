//! Session tests with a synthetic cell and the retail cell.

mod ai;
mod dialogue;
mod interior;
mod inventory;
mod lip;
mod opening;
mod player;
mod save;
mod script;
mod support;
mod world;

use std::f32::consts::{PI, TAU};

use openfnv_core::{FormId, GameTime, Radians, Seconds};
use openfnv_data::{
    ByteRgba, Cell as CellData, CellGrid, CellLighting, GameSetting, Landscape, RecordKind,
    Rotation, Worldspace,
};
use openfnv_formats_esm::Signature;
use openfnv_world::{CellHandle, FormHandle, World};

use crate::{Input, Session, SessionError};

fn flat_landscape() -> Landscape {
    let mut heights = Vec::with_capacity(1096);

    heights.extend_from_slice(&0.0f32.to_le_bytes());
    heights.extend_from_slice(&[0u8; 1089]);
    heights.extend_from_slice(&[0, 0, 0]);

    Landscape::decode([(Signature::new(*b"VHGT"), heights.as_slice())]).expect("landscape")
}

fn world() -> (World, FormId) {
    let id = FormId::from_raw(0x900);
    let mut world = World::new();
    let form = world.add_form(id, RecordKind::Cell, 0).expect("form");
    let cell = world
        .add_cell(
            form,
            CellData {
                grid: Some(CellGrid { x: 0, y: 0 }),
                ..CellData::default()
            },
            None,
        )
        .expect("cell");

    world
        .set_landscape(cell, flat_landscape())
        .expect("landscape");

    (world, id)
}

pub(crate) fn add_landscape_cell(
    world: &mut World,
    raw: u32,
    grid: CellGrid,
    worldspace: Option<FormHandle>,
) -> CellHandle {
    let form = world
        .add_form(FormId::from_raw(raw), RecordKind::Cell, 0)
        .expect("cell form");
    let cell = world
        .add_cell(
            form,
            CellData {
                grid: Some(grid),
                ..CellData::default()
            },
            worldspace,
        )
        .expect("cell");
    world
        .set_landscape(cell, flat_landscape())
        .expect("landscape");

    cell
}

fn streaming_world() -> (World, FormId, FormId) {
    let mut world = World::new();
    let space_form = world
        .add_form(FormId::from_raw(0x800), RecordKind::Worldspace, 0)
        .expect("worldspace form");
    world
        .set_worldspace(space_form, Worldspace::default())
        .expect("worldspace");

    for (raw, x) in [(0x900, -18), (0x901, -17)] {
        add_landscape_cell(&mut world, raw, CellGrid { x, y: 0 }, Some(space_form));
    }

    (world, FormId::from_raw(0x900), FormId::from_raw(0x901))
}

fn settle(session: &mut Session) {
    for _ in 0..180 {
        session.step(Input::default(), Seconds::new(1.0 / 60.0));
    }
}

fn session_at_hour(hour: f32) -> Session {
    let (world, id) = world();
    let mut session = Session::new(world, id, 2).expect("session");
    session.set_game_hour(GameTime::from_hours(hour));

    session
}

fn settled_session() -> Session {
    let (world, id) = world();
    let mut session = Session::new(world, id, 2).expect("session");

    settle(&mut session);

    session
}

fn jump_step(session: &mut Session, dt: f32) {
    session.step(
        Input {
            jump: true,
            ..Input::default()
        },
        Seconds::new(dt),
    );
}

fn peak_over(session: &mut Session, mut peak: f32, frames: usize) -> f32 {
    for _ in 0..frames {
        session.step(Input::default(), Seconds::new(1.0 / 60.0));
        peak = peak.max(session.pose().expect("pose").transform.position.z);
    }

    peak
}

fn walk(session: &mut Session, frames: usize) {
    for _ in 0..frames {
        session.step(
            Input {
                forward: 1.0,
                ..Input::default()
            },
            Seconds::new(1.0 / 60.0),
        );
    }
}

fn wrap_angle(angle: f32) -> f32 {
    let angle = angle.rem_euclid(TAU);

    if angle >= PI { angle - TAU } else { angle }
}

fn look(session: &mut Session, look: Rotation) {
    session.step(
        Input {
            look,
            ..Input::default()
        },
        Seconds::new(0.0),
    );
}

fn wrapped_yaw(session: &Session) -> f32 {
    let yaw = session.pose().expect("pose").transform.rotation.yaw;

    assert!((-PI..PI).contains(&yaw), "{yaw}");

    yaw
}

#[test]
fn starts_at_ten_and_advances_time() {
    let (world, id) = world();
    let mut session = Session::new(world, id, 2).expect("session");

    let start_hour = Session::initial_game_hour().hours();
    assert!((session.game_hour().hours() - start_hour).abs() < 1e-6);

    session.step(Input::default(), Seconds::new(1.0));

    assert!((session.game_hour().hours() - (start_hour + 30.0 / 3600.0)).abs() < 1e-4);
}

#[test]
fn sets_the_game_hour_with_day_wrap() {
    let mut session = session_at_hour(18.5);

    assert!((session.game_hour().hours() - 18.5).abs() < 1e-6);

    session.set_game_hour(GameTime::from_hours(26.0));

    assert!((session.game_hour().hours() - 2.0).abs() < 1e-6);
}

#[test]
fn advances_days_when_the_clock_wraps() {
    let mut session = session_at_hour(23.99);
    session.step(Input::default(), Seconds::new(2.0));

    assert_eq!(session.days_passed(), 1);
    assert!(session.game_hour().hours() < 0.5);
}

#[test]
fn global_time_multiplier_scales_the_clock() {
    let (world, id) = world();
    let mut session = Session::new(world, id, 2).expect("session");
    let start_hour = session.game_hour().hours();

    session.set_global_time_multiplier(0.5, true);
    assert!((session.global_time_multiplier() - 0.5).abs() < f32::EPSILON);
    assert!(session.audio_ignores_time_multiplier());

    session.step(Input::default(), Seconds::new(1.0));

    let expected = start_hour + 15.0 / 3600.0;
    assert!((session.game_hour().hours() - expected).abs() < 1e-4);

    session.set_global_time_multiplier(0.0, false);

    let frozen = session.game_hour().hours();
    session.step(Input::default(), Seconds::new(1.0));
    assert!((session.game_hour().hours() - frozen).abs() < 1e-6);
}

#[test]
fn session_lands_and_walks() {
    let mut session = settled_session();
    let start = session.pose().expect("pose");

    assert!((start.transform.position.z - 66.1).abs() < 2.0, "{start:?}");

    walk(&mut session, 60);

    let walked = session.pose().expect("pose");

    let distance = walked.transform.position.y - start.transform.position.y;

    assert!(
        (300.0..316.0).contains(&distance),
        "{walked:?} from {start:?}"
    );
}

#[test]
fn buffers_a_jump_until_a_fixed_step() {
    let mut session = settled_session();
    let ground = session.pose().expect("pose").transform.position.z;

    // A frame without a fixed step latches the press for the next step.
    jump_step(&mut session, 0.0);
    session.step(Input::default(), Seconds::new(1.0 / 60.0));

    let peak = peak_over(&mut session, ground, 10);

    assert!(peak > ground + 2.0, "{peak} from {ground}");
}

#[test]
fn look_applies_on_a_frame_without_a_fixed_step() {
    let mut session = settled_session();
    let start = session.pose().expect("pose").transform.rotation;

    look(
        &mut session,
        Rotation::new(Radians::new(0.25), Radians::ZERO, Radians::new(-0.5)),
    );

    let looked = session.pose().expect("pose").transform.rotation;

    assert!((looked.pitch - start.pitch - 0.25).abs() < 1e-6);
    assert!((looked.yaw - wrap_angle(start.yaw - 0.5)).abs() < 1e-6);
}

#[test]
fn look_clamps_pitch_to_the_retail_limit() {
    let mut session = settled_session();

    let limit = Session::look_limit().value();
    look(
        &mut session,
        Rotation::new(Radians::new(10.0), Radians::ZERO, Radians::ZERO),
    );
    assert_eq!(
        session.pose().expect("pose").transform.rotation.pitch,
        limit
    );

    look(
        &mut session,
        Rotation::new(Radians::new(-20.0), Radians::ZERO, Radians::ZERO),
    );
    assert_eq!(
        session.pose().expect("pose").transform.rotation.pitch,
        -limit
    );
}

#[test]
fn look_wraps_yaw() {
    let mut session = settled_session();
    let start = session.pose().expect("pose").transform.rotation.yaw;

    look(&mut session, Rotation::yaw(Radians::new(TAU * 2.0)));

    let yaw = wrapped_yaw(&session);

    assert!((yaw - start).abs() < 1e-4, "{yaw} from {start}");

    look(&mut session, Rotation::yaw(Radians::new(4.0)));

    wrapped_yaw(&session);
}

#[test]
fn static_hulls_block_the_character() {
    let mut session = settled_session();
    let start = session.pose().expect("pose");
    let position = start.transform.position;
    let (x, y, z) = (position.x, position.y, position.z);
    let hull = [
        openfnv_core::Position::new(x - 200.0, y + 80.0, z - 50.0),
        openfnv_core::Position::new(x + 200.0, y + 80.0, z - 50.0),
        openfnv_core::Position::new(x + 200.0, y + 80.0, z + 100.0),
        openfnv_core::Position::new(x - 200.0, y + 80.0, z + 100.0),
        openfnv_core::Position::new(x - 200.0, y + 120.0, z - 50.0),
        openfnv_core::Position::new(x + 200.0, y + 120.0, z - 50.0),
        openfnv_core::Position::new(x + 200.0, y + 120.0, z + 100.0),
        openfnv_core::Position::new(x - 200.0, y + 120.0, z + 100.0),
    ];

    assert!(session.add_static_hull(&hull));

    walk(&mut session, 60);

    let end = session.pose().expect("pose");
    let moved = end.transform.position.y - start.transform.position.y;

    assert!((20.0..120.0).contains(&moved), "{moved}");
}

#[test]
fn a_session_needs_a_cell() {
    let (world, _) = world();

    assert!(matches!(
        Session::new(world, FormId::from_raw(0x901), 2),
        Err(SessionError::MissingCell { .. })
    ));
}

pub(crate) fn retail_world() -> Option<World> {
    let path = openfnv_test_support::game_data_file("FalloutNV.esm")?;
    let plugins = openfnv_formats_esm::PluginSet::open([path]).expect("open plugin");
    let mut world = World::default();

    openfnv_loader::Loader::load_set(&plugins, &mut world).expect("build world");

    Some(world)
}

#[test]
fn starts_in_doc_mitchells_house_when_available() {
    let Some(world) = retail_world() else {
        return;
    };
    let cell = FormId::from_raw(0x0010_3df9);
    let session = Session::new(world, cell, 2).expect("Doc Mitchell house session");
    let pose = session.pose().expect("pose");

    assert_eq!(pose.cell, cell);
    assert!(
        (pose.transform.position.x - 2351.98).abs() < 0.2,
        "{pose:?}"
    );
    assert!(
        (pose.transform.position.y - 1603.60).abs() < 0.2,
        "{pose:?}"
    );
    assert!((pose.transform.position.z - 7360.0 - pose.center_height).abs() < 1.0);
}

#[test]
fn runs_on_goodsprings_when_available() {
    let Some(world) = retail_world() else {
        return;
    };
    let cell = FormId::from_raw(0x000d_aebb);
    let mut session = Session::new(world, cell, 2).expect("Goodsprings session");

    settle(&mut session);

    let start = session.pose().expect("pose");

    walk(&mut session, 60);

    let walked = session.pose().expect("pose");

    assert!(start.transform.position.z > 8000.0, "{start:?}");
    assert!(
        (walked.transform.position.y - start.transform.position.y).abs() > 50.0,
        "{walked:?} from {start:?}"
    );
}

pub(crate) fn add_setting(world: &mut World, raw: u32, editor_id: &str, data: Vec<u8>) {
    let form = world
        .add_form(FormId::from_raw(raw), RecordKind::GameSetting, 0)
        .expect("setting form");
    world
        .set_game_setting(
            form,
            GameSetting {
                editor_id: Some(editor_id.to_string()),
                data,
            },
        )
        .expect("game setting");
}

fn add_game_setting(world: &mut World, raw: u32, name: &str, value: f32) {
    add_setting(world, raw, name, value.to_le_bytes().to_vec());
}

#[test]
fn camera_projection_follows_the_retail_settings_and_scene_far_distance() {
    let (world, _) = world();
    let interior = Session::new(world, FormId::from_raw(0x900), 0).expect("interior");
    assert_eq!(interior.camera_far(), 163_840.0);
    assert_eq!(interior.camera_near(), 5.0);
    assert_eq!(interior.camera_fov_degrees(), 75.0);

    let mut world = World::new();
    let color = ByteRgba {
        red: 0,
        green: 0,
        blue: 0,
        alpha: 0,
    };
    let form = world
        .add_form(FormId::from_raw(0x920), RecordKind::Cell, 0)
        .expect("cell form");
    let cell = world
        .add_cell(
            form,
            CellData {
                grid: Some(CellGrid { x: 0, y: 0 }),
                lighting: Some(CellLighting {
                    ambient: color,
                    directional: color,
                    fog: color,
                    fog_near: 0.0,
                    fog_far: 0.0,
                    directional_xy: 0,
                    directional_z: 0,
                    directional_fade: 1.0,
                    fog_clip: 12_345.0,
                    fog_power: 1.0,
                }),
                ..CellData::default()
            },
            None,
        )
        .expect("cell");
    world
        .set_landscape(cell, flat_landscape())
        .expect("landscape");
    add_game_setting(&mut world, 0x930, "fDefaultWorldFOV", 90.0);
    add_game_setting(&mut world, 0x931, "fNearDistance", 7.0);

    let interior = Session::new(world, FormId::from_raw(0x920), 0).expect("lit interior");
    assert_eq!(interior.camera_far(), 12_345.0);
    assert_eq!(interior.camera_near(), 7.0);
    assert_eq!(interior.camera_fov_degrees(), 90.0);

    let (mut world, start, _) = streaming_world();
    add_game_setting(&mut world, 0x932, "fNoLODFarDistanceMin", 1_000.0);
    add_game_setting(&mut world, 0x933, "fNoLODFarDistanceMax", 8_000.0);
    add_game_setting(&mut world, 0x934, "fNoLODFarDistancePct", 0.5);

    let exterior = Session::new(world, start, 0).expect("exterior");
    assert_eq!(exterior.camera_far(), 4_500.0);
}

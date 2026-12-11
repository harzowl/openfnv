//! Save/load integration tests.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use bevy::prelude::*;
use openfnv_engine::{
    CharacterHandles, GamePhysics, OpenFnvDataDirectory, PhysicsConfig, SkyWeather,
};
use openfnv_formats::FormId;
use openfnv_game::{
    ActiveAidEffect, ActiveAidEffects, CellCoord, CellSpace, CurrentCell, InventoryItem,
    InventoryKind, MapSnapshot, MovementConfig, PlayerAmmo, SeenSnapshot, WeaponState,
};

use super::test_support::item;
use super::*;

/// Builds the app and its resources.
fn build_app(path: &Path, physics: GamePhysics) -> App {
    let mut app = App::new();

    app.add_plugins(MinimalPlugins)
        .insert_resource(OpenFnvDataDirectory {
            path: path.to_path_buf(),
        })
        .insert_resource(CellTarget {
            worldspace: "WastelandNV".to_string(),
            cell: "Goodsprings".to_string(),
        })
        .insert_resource(CurrentCell {
            space: Some(CellSpace::Exterior {
                coord: CellCoord::new(-18, 0),
            }),
            form_id: None,
            editor_id: Some("Goodsprings".to_string()),
        })
        .insert_resource(PlayerHealth {
            current: 75.0,
            max: 100.0,
        })
        .insert_resource(PlayerInventory::default())
        .insert_resource(Equipment {
            weapon: Some(9),
            apparel: None,
        })
        .insert_resource(PlayerAmmo::default())
        .insert_resource(ActiveAidEffects::default())
        .insert_resource(ContainerResetState::default())
        .insert_resource(PendingActorStates::default())
        .insert_resource(PickedUpItems::default())
        .insert_resource(MapState::default())
        .insert_resource(SkyWeather::default())
        .insert_resource(physics)
        .insert_resource(MovementConfig::default())
        .add_message::<CellReloadRequest>()
        .add_plugins(SavePlugin);

    {
        let mut sky = app.world_mut().resource_mut::<SkyWeather>();
        sky.total_hours = 12.5;
        sky.hour = 9.5;
        sky.timescale = 30.0;
        sky.label = Some("NVWastelandClear".to_string());
        sky.climate = Some("NVDefaultClimate".to_string());
    }

    app
}

/// Spawns the test player.
fn spawn_player(app: &mut App, handles: CharacterHandles) -> Entity {
    app.world_mut()
        .spawn((
            Player {
                body: handles.body,
                collider: handles.collider,
                vertical_velocity: 0.0,
                grounded: false,
                yaw: 0.5,
                pitch: -0.25,
                speed: 0.0,
                position: Vec3::new(1.0, 2.0, 3.0),
                flying: false,
            },
            Transform::from_translation(Vec3::new(1.0, 2.0, 3.0)),
        ))
        .id()
}

/// Spawns the test container.
fn spawn_container(app: &mut App) -> Entity {
    app.world_mut()
        .spawn(ContainerEntity {
            reference: FormId::from_raw(42),
            label: "Test".to_string(),
            items: vec![item(7, "Stimpak")],
            looted: false,
        })
        .id()
}

/// Builds the test app at a clean data directory.
fn app() -> (App, PathBuf, Entity, Entity) {
    let path = std::env::temp_dir().join(format!("openfnv-save-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);

    let mut physics = GamePhysics::new(&PhysicsConfig::default());
    let handles = physics.spawn_character(Vec3::new(1.0, 2.0, 3.0), 32.0, 64.0);
    let mut app = build_app(&path, physics);
    let player = spawn_player(&mut app, handles);
    let container = spawn_container(&mut app);

    (app, path, player, container)
}

fn player_ammo() -> PlayerAmmo {
    PlayerAmmo {
        instance: Some(9),
        weapon: Some(FormId::from_raw(9)),
        ammo: Some(FormId::from_raw(10)),
        magazine: 7,
        capacity: 12,
    }
}

/// Presses a key for the next update.
fn keys(app: &mut App, key: KeyCode) {
    let mut input = ButtonInput::<KeyCode>::default();
    input.press(key);
    app.insert_resource(input);
}

/// Seeds the map and detached-container state.
fn seed_state(app: &mut App) -> MapSnapshot {
    let marker = FormId::from_raw(15);
    let seen = MapSnapshot {
        seen: BTreeMap::from([(
            CellCoord::new(-17, 1),
            SeenSnapshot {
                bits: [8, 7, 6, 5, 4, 3, 2, 1],
                count: 9,
                fully_seen: true,
            },
        )]),
        markers: BTreeMap::from([(marker, "Test Marker".to_string())]),
    };

    app.world_mut()
        .resource_mut::<MapState>()
        .restore(seen.clone());
    app.world_mut()
        .resource_mut::<PlayerInventory>()
        .restore(vec![InventoryItem {
            item: FormId::from_raw(9),
            label: "10mm Pistol".to_string(),
            count: 1,
            kind: InventoryKind::Weapon,
            weight: 3.0,
            instance: Some(9),
            weapon: Some(WeaponState::default()),
        }]);
    app.world_mut().resource_mut::<ContainerResetState>().save(
        FormId::from_raw(43),
        vec![item(8, "Cap")],
        true,
        12.5,
        true,
    );
    app.world_mut()
        .resource_mut::<PickedUpItems>()
        .insert(FormId::from_raw(44));
    *app.world_mut().resource_mut::<PlayerAmmo>() = player_ammo();
    app.world_mut()
        .resource_mut::<ActiveAidEffects>()
        .restore(vec![ActiveAidEffect {
            rate: 2.0,
            remaining: 5.0,
        }]);

    seen
}

/// Changes every saved value after the save.
fn mutate_state(app: &mut App, player_entity: Entity, container_entity: Entity) {
    app.world_mut().resource_mut::<PlayerHealth>().current = 1.0;
    app.world_mut()
        .resource_mut::<PlayerInventory>()
        .restore(Vec::new());
    app.world_mut().resource_mut::<Equipment>().weapon = None;
    app.world_mut()
        .resource_mut::<MapState>()
        .restore(MapSnapshot::default());
    app.world_mut().resource_mut::<SkyWeather>().total_hours = 0.0;
    app.world_mut()
        .resource_mut::<ContainerResetState>()
        .restore(Vec::new());
    app.world_mut()
        .resource_mut::<PickedUpItems>()
        .restore(Vec::new());
    *app.world_mut().resource_mut::<PlayerAmmo>() = PlayerAmmo::default();
    app.world_mut()
        .resource_mut::<ActiveAidEffects>()
        .restore(Vec::new());

    if let Some(mut player) = app.world_mut().get_mut::<Player>(player_entity) {
        player.position = Vec3::new(9.0, 9.0, 9.0);
    }

    if let Some(mut container) = app.world_mut().get_mut::<ContainerEntity>(container_entity) {
        container.items.clear();
        container.looted = true;
    }
}

/// Asserts that the loop state came back.
fn assert_restored(app: &App, seen: &MapSnapshot, player_entity: Entity, container_entity: Entity) {
    let health = *app.world().resource::<PlayerHealth>();
    let equipment = *app.world().resource::<Equipment>();
    let map = app.world().resource::<MapState>().snapshot();
    let detached = app.world().resource::<ContainerResetState>().snapshot();
    let picked_up = app.world().resource::<PickedUpItems>().snapshot();
    let clock = app.world().resource::<SkyWeather>().total_hours;
    let ammo = *app.world().resource::<PlayerAmmo>();
    let inventory = app.world().resource::<PlayerInventory>();
    let aid = app.world().resource::<ActiveAidEffects>().snapshot();
    let player = *app.world().get::<Player>(player_entity).expect("player");
    let container = app
        .world()
        .get::<ContainerEntity>(container_entity)
        .expect("container");

    assert_eq!(health.current, 75.0);
    assert_eq!(health.max, 100.0);
    assert_eq!(equipment.weapon, Some(9));
    assert_eq!(map, *seen);
    assert_eq!(detached.len(), 1);
    assert_eq!(detached[0].reference, FormId::from_raw(43));
    assert_eq!(picked_up, vec![FormId::from_raw(44)]);
    assert_eq!(clock, 12.5);
    assert_eq!(ammo, player_ammo());

    let weapon = inventory.weapon(9).expect("weapon restored");
    let state = weapon.weapon.expect("weapon state restored");
    assert_eq!(state.ammo, Some(FormId::from_raw(10)));
    assert_eq!(state.magazine, 7);
    assert_eq!(
        aid,
        vec![ActiveAidEffect {
            rate: 2.0,
            remaining: 5.0,
        }]
    );
    assert_eq!(player.position, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(player.yaw, 0.5);
    assert_eq!(player.pitch, -0.25);
    assert_eq!(container.reference, FormId::from_raw(42));
    assert!(!container.looted);
    assert_eq!(container.items.len(), 1);
}

#[test]
fn quicksave_restores_the_loop_state() {
    let (mut app, path, player, container) = app();
    let seen = seed_state(&mut app);

    keys(&mut app, KeyCode::F6);
    app.update();

    mutate_state(&mut app, player, container);
    keys(&mut app, KeyCode::F9);
    app.update();

    assert_restored(&app, &seen, player, container);

    let _ = std::fs::remove_dir_all(path);
}

use super::*;
use openfnv_core::{Direction, Offset, Radians};
use openfnv_data::{Position, Rotation, Transform};

type ActivatorVisual = <ActiveActivator as std::ops::Deref>::Target;

#[test]
fn places_activator_relative_to_the_camera_eye() {
    let activator = ActiveActivator {
        form: openfnv_core::FormId::from_raw(0x0100_0a01),
        transform: Transform::new(
            Position::new(110.0, 220.0, 330.0),
            Rotation::yaw(Radians::new(std::f32::consts::FRAC_PI_2)),
        ),
        visual: ActivatorVisual {
            model: "test\\rain.nif".to_string(),
            scale: 2.0,
        },
    };
    let placement = activator_placement(&activator, Position::new(100.0, 200.0, 300.0));

    assert_eq!(placement.translation, Offset::new(10.0, 20.0, 30.0));
    assert_eq!(placement.scale.value(), 2.0);

    let rotated = placement.apply_direction(Direction::from_xy(1.0, 0.0));
    assert!((rotated.x - 0.0).abs() < 1e-5);
    assert!((rotated.y + 1.0).abs() < 1e-5);
}

#[test]
fn moving_an_activator_keeps_its_binding_key() {
    let first = ActiveActivator {
        form: openfnv_core::FormId::from_raw(0x0100_0a01),
        transform: Transform::new(
            Position::new(1.0, 2.0, 3.0),
            Rotation::yaw(Radians::new(0.25)),
        ),
        visual: ActivatorVisual {
            model: "test\\rain.nif".to_string(),
            scale: 1.0,
        },
    };
    let mut moved = first.clone();
    moved.transform = Transform::new(
        Position::new(10.0, 20.0, 30.0),
        Rotation::yaw(Radians::new(-1.0)),
    );
    moved.visual.scale = 2.0;

    assert_eq!(ActivatorKey::of(&first), ActivatorKey::of(&moved));

    let mut replaced = first.clone();
    replaced.visual.model = "test\\other.nif".to_string();
    assert_ne!(ActivatorKey::of(&first), ActivatorKey::of(&replaced));
}

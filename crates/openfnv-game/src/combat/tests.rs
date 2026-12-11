//! Combat state and formula tests.

use super::*;

use openfnv_formats::FormId;

fn actor() -> HostileActor {
    HostileActor {
        reference: Some(FormId::from_raw(7)),
        name: "Gecko".to_string(),
        health: 20.0,
        max_health: 20.0,
        damage: 15.0,
        damage_threshold: 0.0,
        damage_resistance: 0.0,
        attack_reach: 35.0,
        speed: 77.0,
        attack_cooldown: 0.0,
        hit_center: Vec3::new(0.0, 40.0, 0.0),
        hit_radius: 72.0,
        dead: false,
    }
}

#[test]
fn saved_actor_state_restores_pose_health_and_death() {
    let mut actor = actor();
    let mut transform = Transform::default();
    let mut visibility = Visibility::Inherited;
    let state = ActorSnapshot {
        reference: FormId::from_raw(7),
        position: Vec3::new(1.0, 2.0, 3.0),
        yaw: 0.75,
        health: 4.0,
        max_health: 20.0,
        dead: true,
    };

    apply_actor_state(&mut actor, &mut transform, &mut visibility, state);

    assert_eq!(actor.health, 4.0);
    assert!(actor.dead);
    assert_eq!(transform.translation, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(visibility, Visibility::Hidden);
}

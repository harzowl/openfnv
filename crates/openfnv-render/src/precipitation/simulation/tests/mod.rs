use openfnv_core::{Acceleration, Direction, Position, Velocity};
use openfnv_formats_nif::{
    PrecipitationBillboard, PrecipitationEmitter, PrecipitationSystem, PrecipitationTemplate,
    PrecipitationTransform, PrecipitationVolume,
};

use super::*;
use crate::precipitation::geometry::{Random, build_geometry};
use crate::precipitation::root::geometry_mesh;

fn system(life_span: f32) -> PrecipitationSystem {
    PrecipitationSystem {
        billboard: PrecipitationBillboard::CameraUp,
        texture: None,
        emitter: PrecipitationEmitter {
            speed: 10.0,
            speed_variation: 2.0,
            declination: 0.0,
            declination_variation: 0.0,
            planar_angle: 0.0,
            planar_angle_variation: 0.0,
            initial_radius: 2.0,
            initial_radius_variation: 0.0,
            life_span,
            life_span_variation: 0.0,
            birth_rate: 4.0,
            volume: PrecipitationVolume::Box {
                transform: PrecipitationTransform::IDENTITY,
                width: 4.0,
                height: 4.0,
                depth: 2.0,
            },
        },
        rotation_speed: 0.0,
        gravity: Acceleration::new(0.0, 0.0, -10.0),
        grow_fade: None,
        placement: PrecipitationTransform::IDENTITY,
        world_space: false,
        template: PrecipitationTemplate::Quad,
    }
}

const TEST_SEED: u32 = 0x1234_5678;

fn simulation_with(system: &PrecipitationSystem) -> (StandardSimulation, PrecipitationGeometry) {
    let geometry = build_geometry(system, TEST_SEED).expect("geometry");
    let simulation =
        StandardSimulation::new(system, &geometry, Random::new(TEST_SEED)).expect("simulation");

    (simulation, geometry)
}

#[test]
fn spawns_box_particles_in_the_retail_draw_order() {
    let system = system(1.0);
    let (simulation, _geometry) = simulation_with(&system);
    let particle = &simulation.particles[0];

    assert!((particle.life - 1.0).abs() < 1e-5);
    assert!(
        (particle.velocity.z - 10.425_764).abs() < 1e-4,
        "{:?}",
        particle.velocity
    );
    assert!(
        (particle.position.x + 1.243_995_5).abs() < 1e-4,
        "{:?}",
        particle.position
    );
    assert!(
        (particle.position.y + 0.263_008_5).abs() < 1e-4,
        "{:?}",
        particle.position
    );
    assert!(
        (particle.position.z - 0.431_073_94).abs() < 1e-4,
        "{:?}",
        particle.position
    );
    assert!((particle.radius_scale - 1.0).abs() < 1e-5);

    let second = &simulation.particles[1];
    assert!(
        (second.velocity.z - 10.447_188).abs() < 1e-4,
        "{:?}",
        second.velocity
    );
    assert!(
        (second.position.x - 0.388_622_7).abs() < 1e-4,
        "{:?}",
        second.position
    );
    assert!(
        (second.position.y + 1.592_638_9).abs() < 1e-4,
        "{:?}",
        second.position
    );
    assert!(
        (second.position.z - 0.184_545_43).abs() < 1e-4,
        "{:?}",
        second.position
    );
}

fn base_simulation(count: usize) -> (StandardSimulation, Mesh) {
    let system = system(10.0);
    let (mut simulation, geometry) = simulation_with(&system);
    let mesh = geometry_mesh(&geometry);
    simulation.particles.truncate(count);

    (simulation, mesh)
}

fn particle(position: [f32; 3], velocity: [f32; 3]) -> Particle {
    Particle {
        position: Position::new(position[0], position[1], position[2]),
        velocity: Velocity::new(velocity[0], velocity[1], velocity[2]),
        age: 0.0,
        life: 10.0,
        radius_scale: 1.0,
    }
}

fn single_particle(position: [f32; 3], velocity: [f32; 3]) -> (StandardSimulation, Mesh) {
    let (mut simulation, mesh) = base_simulation(1);
    simulation.particles[0] = particle(position, velocity);
    simulation.gravity = Acceleration::new(0.0, 0.0, -10.0);

    (simulation, mesh)
}

#[test]
fn prewarm_advances_initial_particles_to_their_phase_age() {
    let system = system(1.0);
    let (mut simulation, _geometry) = simulation_with(&system);
    let raw: Vec<_> = simulation
        .particles
        .iter()
        .map(|particle| (particle.position, particle.velocity, particle.age))
        .collect();

    let mut history = FrameHistory::default();

    for _ in 0..120 {
        history.record(1.0 / 60.0);
    }

    simulation.prewarm(&history);

    for (particle, (position, velocity, age)) in simulation.particles.iter().zip(raw) {
        assert!((particle.age - age).abs() < 1e-6);
        assert!((particle.velocity.z - (velocity.z - 10.0 * age)).abs() < 1e-4);
        assert!((particle.position.x - position.x).abs() < 1e-4);
        assert!((particle.position.y - position.y).abs() < 1e-4);

        if age > 0.0 {
            assert!(
                (particle.position.z - position.z).abs() > 1e-3,
                "{age} {} {}",
                position.z,
                particle.position.z
            );
        }
    }
}

#[test]
fn integrates_gravity_with_variable_frame_history() {
    let (mut simulation, mut mesh) = single_particle([0.0, 0.0, 100.0], [1.0, 0.0, 0.0]);

    simulation.update(0.1, Direction::new(0.0, 1.0, 0.0), &mut mesh);
    simulation.update(0.05, Direction::new(0.0, 1.0, 0.0), &mut mesh);

    let particle = &simulation.particles[0];
    assert!((particle.position.x - 0.15).abs() < 1e-5);

    // Step 1: vz = -1, z += -0.1. Step 2: vz = -1.5, z += -0.075.
    assert!(
        (particle.position.z - 99.825).abs() < 1e-4,
        "{}",
        particle.position.z
    );

    let closed_form = 100.0 - 10.0 * 0.15 * (0.15 + 0.05) * 0.5;
    assert!((particle.position.z - closed_form).abs() > 1e-5);
}

#[test]
fn clamps_large_frame_steps_before_integration() {
    let (mut simulation, mut mesh) = single_particle([0.0; 3], [0.0; 3]);

    simulation.update(1.0, Direction::new(0.0, 1.0, 0.0), &mut mesh);

    let clamped = simulation.particles[0].position;

    simulation.particles[0].position = Position::ZERO;
    simulation.particles[0].velocity = Velocity::ZERO;
    simulation.particles[0].age = 0.0;
    simulation.update(0.166, Direction::new(0.0, 1.0, 0.0), &mut mesh);
    assert!((simulation.particles[0].position.z - clamped.z).abs() < 1e-5);
}

#[test]
fn sorts_particle_indices_far_to_near_along_view_direction() {
    let (mut simulation, mut mesh) = base_simulation(2);
    simulation.particles[0] = particle([0.0, 0.0, 0.0], [0.0; 3]);
    simulation.particles[1] = particle([0.0, 10.0, 0.0], [0.0; 3]);
    simulation.gravity = Acceleration::ZERO;
    simulation.update(0.0, Direction::new(0.0, 1.0, 0.0), &mut mesh);

    let Some(Indices::U32(indices)) = mesh.indices() else {
        panic!("indices");
    };
    let verts = simulation.vertices_per_particle as u32;
    assert_eq!(indices[0], verts);
    assert_eq!(indices[6], 0);
}

#[test]
fn prewarm_uses_recorded_variable_step_history() {
    let (mut simulation, _mesh) = single_particle([0.0, 0.0, 0.0], [0.0; 3]);
    simulation.particles[0].age = 0.15;

    let mut history = FrameHistory::default();
    history.record(0.1);
    history.record(0.05);

    simulation.prewarm(&history);

    let particle = &simulation.particles[0];
    assert!((particle.velocity.z + 1.5).abs() < 1e-5);
    assert!(
        (particle.position.z + 0.175).abs() < 1e-5,
        "{}",
        particle.position.z
    );
}

#[test]
fn shared_random_stream_interleaves_systems_in_draw_order() {
    let shared = Random::new(1234);
    let mut first = shared.fork();
    let mut second = shared.fork();
    let mut expected = Random::new(1234);

    let drawn_first = first.draw();
    let drawn_second = second.draw();
    let drawn_again = first.draw();

    assert_eq!(drawn_first, expected.draw());
    assert_eq!(drawn_second, expected.draw());
    assert_eq!(drawn_again, expected.draw());
}

#[test]
fn frame_history_clamps_and_retains_recent_steps() {
    let mut history = FrameHistory::default();
    history.record(f32::NAN);
    history.record(-1.0);
    history.record(0.05);
    history.record(1.0);

    let steps: Vec<f32> = history.steps().iter().copied().collect();
    assert_eq!(steps.len(), 2);
    assert!((steps[0] - 0.05).abs() < 1e-6);
    assert!((steps[1] - MAX_FRAME_SECONDS).abs() < 1e-6);
}

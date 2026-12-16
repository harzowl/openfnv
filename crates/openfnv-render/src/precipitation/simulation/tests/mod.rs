use openfnv_formats_nif::{
    PrecipitationBillboard, PrecipitationEmitter, PrecipitationSystem, PrecipitationTemplate,
    PrecipitationTransform, PrecipitationVolume,
};

use super::*;
use crate::precipitation::geometry::{build_geometry, model_seed};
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
        gravity: [0.0, 0.0, -10.0],
        grow_fade: None,
        placement: PrecipitationTransform::IDENTITY,
        world_space: false,
        template: PrecipitationTemplate::Quad,
    }
}

fn simulation_with(system: &PrecipitationSystem) -> (StandardSimulation, PrecipitationGeometry) {
    let geometry = build_geometry(system, model_seed(0)).expect("geometry");
    let simulation = StandardSimulation::new(system, &geometry, model_seed(0)).expect("simulation");

    (simulation, geometry)
}

#[test]
fn spawns_box_particles_in_the_retail_draw_order() {
    let system = system(1.0);
    let (simulation, _geometry) = simulation_with(&system);
    let particle = &simulation.particles[0];

    assert!((particle.life - 1.0).abs() < 1e-5);
    assert!(
        (particle.velocity[2] - 10.425_764).abs() < 1e-4,
        "{:?}",
        particle.velocity
    );
    assert!(
        (particle.position[0] + 1.243_995_5).abs() < 1e-4,
        "{:?}",
        particle.position
    );
    assert!(
        (particle.position[1] + 0.263_008_5).abs() < 1e-4,
        "{:?}",
        particle.position
    );
    assert!(
        (particle.position[2] - 0.431_073_94).abs() < 1e-4,
        "{:?}",
        particle.position
    );
    assert!((particle.radius_scale - 1.0).abs() < 1e-5);

    let second = &simulation.particles[1];
    assert!(
        (second.velocity[2] - 10.447_188).abs() < 1e-4,
        "{:?}",
        second.velocity
    );
    assert!(
        (second.position[0] - 0.388_622_7).abs() < 1e-4,
        "{:?}",
        second.position
    );
    assert!(
        (second.position[1] + 1.592_638_9).abs() < 1e-4,
        "{:?}",
        second.position
    );
    assert!(
        (second.position[2] - 0.184_545_43).abs() < 1e-4,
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
        position,
        velocity,
        age: 0.0,
        life: 10.0,
        radius_scale: 1.0,
    }
}

fn single_particle(position: [f32; 3], velocity: [f32; 3]) -> (StandardSimulation, Mesh) {
    let (mut simulation, mesh) = base_simulation(1);
    simulation.particles[0] = particle(position, velocity);
    simulation.gravity = [0.0, 0.0, -10.0];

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

    simulation.prewarm();

    for (particle, (position, velocity, age)) in simulation.particles.iter().zip(raw) {
        assert!((particle.age - age).abs() < 1e-6);
        assert!((particle.velocity[2] - (velocity[2] - 10.0 * age)).abs() < 1e-4);
        assert!((particle.position[0] - position[0]).abs() < 1e-4);
        assert!((particle.position[1] - position[1]).abs() < 1e-4);

        if age > 0.0 {
            assert!(
                (particle.position[2] - position[2]).abs() > 1e-3,
                "{age} {} {}",
                position[2],
                particle.position[2]
            );
        }
    }
}

#[test]
fn integrates_gravity_with_variable_frame_history() {
    let (mut simulation, mut mesh) = single_particle([0.0, 0.0, 100.0], [1.0, 0.0, 0.0]);

    simulation.update(0.1, [0.0, 1.0, 0.0], &mut mesh);
    simulation.update(0.05, [0.0, 1.0, 0.0], &mut mesh);

    let particle = &simulation.particles[0];
    assert!((particle.position[0] - 0.15).abs() < 1e-5);

    // Step 1: vz = -1, z += -0.1. Step 2: vz = -1.5, z += -0.075.
    assert!(
        (particle.position[2] - 99.825).abs() < 1e-4,
        "{}",
        particle.position[2]
    );

    let closed_form = 100.0 - 10.0 * 0.15 * (0.15 + 0.05) * 0.5;
    assert!((particle.position[2] - closed_form).abs() > 1e-5);
}

#[test]
fn clamps_large_frame_steps_before_integration() {
    let (mut simulation, mut mesh) = single_particle([0.0; 3], [0.0; 3]);

    simulation.update(1.0, [0.0, 1.0, 0.0], &mut mesh);

    let clamped = simulation.particles[0].position;

    simulation.particles[0].position = [0.0; 3];
    simulation.particles[0].velocity = [0.0; 3];
    simulation.particles[0].age = 0.0;
    simulation.update(0.166, [0.0, 1.0, 0.0], &mut mesh);
    assert!((simulation.particles[0].position[2] - clamped[2]).abs() < 1e-5);
}

#[test]
fn sorts_particle_indices_far_to_near_along_view_direction() {
    let (mut simulation, mut mesh) = base_simulation(2);
    simulation.particles[0] = particle([0.0, 0.0, 0.0], [0.0; 3]);
    simulation.particles[1] = particle([0.0, 10.0, 0.0], [0.0; 3]);
    simulation.gravity = [0.0; 3];
    simulation.update(0.0, [0.0, 1.0, 0.0], &mut mesh);

    let Some(Indices::U32(indices)) = mesh.indices() else {
        panic!("indices");
    };
    let verts = simulation.vertices_per_particle as u32;
    assert_eq!(indices[0], verts);
    assert_eq!(indices[6], 0);
}

//! Shared precipitation test fixtures and geometry builders.

use openfnv_core::{Acceleration, Extents, Offset, Position, TextureCoordinate, Velocity};
use openfnv_formats_nif::{
    Nif, PrecipitationBillboard, PrecipitationEmitter, PrecipitationMesh, PrecipitationSystem,
    PrecipitationTemplate, PrecipitationTransform, PrecipitationVolume,
};

use crate::precipitation::geometry::{PrecipitationGeometry, build_geometry};

pub(crate) fn approx(actual: f32, expected: f32) {
    openfnv_test_support::assert_close(actual, expected, 1e-4);
}

pub(super) trait ArrayComponents {
    fn array(&self) -> [f32; 3];
}

impl ArrayComponents for Position {
    fn array(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

impl ArrayComponents for Offset {
    fn array(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

impl ArrayComponents for Acceleration {
    fn array(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

impl ArrayComponents for Velocity {
    fn array(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

impl ArrayComponents for Extents {
    fn array(&self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

pub(super) fn approx_vec(actual: impl ArrayComponents, expected: [f32; 3]) {
    let values = actual.array();
    openfnv_test_support::assert_close_vec(
        Position::new(values[0], values[1], values[2]),
        Position::new(expected[0], expected[1], expected[2]),
        1e-4,
    );
}

pub(super) fn emitter(volume: PrecipitationVolume) -> PrecipitationEmitter {
    PrecipitationEmitter {
        speed: 0.0,
        speed_variation: 0.0,
        declination: 0.0,
        declination_variation: 0.0,
        planar_angle: 0.0,
        planar_angle_variation: 0.0,
        initial_radius: 1.0,
        initial_radius_variation: 0.0,
        life_span: 1.0,
        life_span_variation: 0.0,
        birth_rate: 1.0,
        volume,
    }
}

pub(super) fn system(
    template: PrecipitationTemplate,
    volume: PrecipitationVolume,
) -> PrecipitationSystem {
    PrecipitationSystem {
        billboard: PrecipitationBillboard::CameraUp,
        texture: None,
        emitter: emitter(volume),
        rotation_speed: 0.0,
        gravity: Acceleration::ZERO,
        grow_fade: None,
        placement: PrecipitationTransform::IDENTITY,
        world_space: false,
        template,
    }
}

pub(super) fn box_volume(translation: Offset, dimensions: Extents) -> PrecipitationVolume {
    PrecipitationVolume::Box {
        transform: PrecipitationTransform {
            translation,
            ..PrecipitationTransform::IDENTITY
        },
        width: dimensions.x,
        height: dimensions.y,
        depth: dimensions.z,
    }
}

pub(super) fn triangle_mesh() -> PrecipitationMesh {
    PrecipitationMesh {
        positions: vec![
            Position::new(0.0, 0.0, 0.0),
            Position::new(2.0, 0.0, 0.0),
            Position::new(0.0, 4.0, 0.0),
        ],
        uvs: vec![
            TextureCoordinate::new(0.0, 1.0),
            TextureCoordinate::new(1.0, 1.0),
            TextureCoordinate::new(1.0, 0.0),
        ],
        indices: vec![0, 1, 2],
        bound_center: Position::ZERO,
        bound_radius: 5.0,
    }
}

pub(crate) fn decode(nif: &Nif) -> PrecipitationSystem {
    let model = nif
        .parse_precipitation_model()
        .expect("precipitation model");

    model.systems.into_iter().next().expect("system")
}

pub(crate) fn build_system(system: &PrecipitationSystem) -> PrecipitationGeometry {
    build_geometry(system, 17).expect("geometry")
}

pub(super) fn two_meter_quad_system() -> PrecipitationSystem {
    system(
        PrecipitationTemplate::Quad,
        box_volume(Offset::ZERO, Extents::new(2.0, 2.0, 2.0)),
    )
}

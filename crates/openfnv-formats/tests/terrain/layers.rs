use openfnv_formats::FormId;
use openfnv_formats::esm::{LandscapeLayer, Vector3};
use openfnv_formats::terrain::{
    GridPoint, QUADRANT_COUNT, QUADRANT_STRIDE, Quadrant, TerrainError, VertexWeight,
};

use crate::fixtures;

/// The `LAND` texture flag.
const TEXTURES: u32 = 0x0000_0004;

#[test]
fn groups_base_and_alpha_layers_by_quadrant() {
    let mut subrecords = vec![fixtures::base(1)];
    subrecords.extend(fixtures::alpha(3, 2, &[(5, 50.0), (288, 0.25)]));

    let record = fixtures::land(TEXTURES, &subrecords);
    let terrain = fixtures::terrain(&fixtures::plugin(&record));

    assert_eq!(
        terrain.quadrants[1].base_texture,
        Some(LandscapeLayer {
            texture: FormId::from_raw(fixtures::BASE_TEXTURE),
            quadrant: 1,
            layer: 0,
        })
    );

    let layer = &terrain.quadrants[3].alpha_layers[0];
    assert_eq!(
        layer.texture.texture,
        FormId::from_raw(fixtures::ALPHA_TEXTURE)
    );
    assert_eq!(layer.texture.layer, 2);
    assert_eq!(
        layer.weights,
        [
            VertexWeight {
                position: 5,
                weight: 0.5,
            },
            VertexWeight {
                position: 288,
                weight: 0.25,
            },
        ]
    );
}

#[test]
fn ignores_textures_without_the_flag() {
    let record = fixtures::land(0, &[fixtures::base(0)]);
    let terrain = fixtures::terrain(&fixtures::plugin(&record));

    assert!(!terrain.data.has_textures());
    assert!(
        terrain
            .quadrants
            .iter()
            .all(|quadrant| quadrant.base_texture.is_none() && quadrant.alpha_layers.is_empty())
    );
}

#[test]
fn quadrants_start_on_the_shared_edges() {
    let quadrants = [
        Quadrant::BottomLeft,
        Quadrant::BottomRight,
        Quadrant::TopLeft,
        Quadrant::TopRight,
    ];
    let expected = [
        (
            GridPoint::new(0, 0),
            Vector3 {
                x: -2048.0,
                y: -2048.0,
                z: 0.0,
            },
        ),
        (
            GridPoint::new(0, QUADRANT_STRIDE),
            Vector3 {
                x: 0.0,
                y: -2048.0,
                z: 0.0,
            },
        ),
        (
            GridPoint::new(QUADRANT_STRIDE, 0),
            Vector3 {
                x: -2048.0,
                y: 0.0,
                z: 0.0,
            },
        ),
        (
            GridPoint::new(QUADRANT_STRIDE, QUADRANT_STRIDE),
            Vector3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
        ),
    ];

    assert_eq!(quadrants.len(), QUADRANT_COUNT);

    for (quadrant, (start, origin)) in quadrants.into_iter().zip(expected) {
        assert_eq!(quadrant.start(), start);
        assert_eq!(quadrant.local_origin(), origin);
    }
}

#[test]
fn quadrant_flags_hide_their_quadrant() {
    assert!(!Quadrant::BottomLeft.is_hidden(0));
    assert!(Quadrant::BottomLeft.is_hidden(0b0001));
    assert!(Quadrant::BottomRight.is_hidden(0b0010));
    assert!(Quadrant::TopLeft.is_hidden(0b0100));
    assert!(Quadrant::TopRight.is_hidden(0b1000));
    assert!(!Quadrant::TopRight.is_hidden(0b0001));
}

#[test]
fn rejects_an_out_of_range_quadrant() {
    let record = fixtures::land(TEXTURES, &[fixtures::base(4)]);

    assert!(matches!(
        fixtures::error(&record),
        TerrainError::InvalidQuadrant { quadrant: 4, .. }
    ));
}

#[test]
fn rejects_an_out_of_range_alpha_layer() {
    let record = fixtures::land(TEXTURES, &fixtures::alpha(0, 6, &[]));

    assert!(matches!(
        fixtures::error(&record),
        TerrainError::InvalidLayer { layer: 6, .. }
    ));
}

#[test]
fn rejects_a_weight_outside_the_quadrant() {
    let record = fixtures::land(TEXTURES, &fixtures::alpha(0, 0, &[(289, 1.0)]));

    assert!(matches!(
        fixtures::error(&record),
        TerrainError::InvalidWeightPosition { position: 289, .. }
    ));
}

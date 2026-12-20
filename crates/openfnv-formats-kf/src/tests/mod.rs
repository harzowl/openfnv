//! Unit tests for KF parsing and interpolation.

use openfnv_core::{Offset, Position, Quaternion, Seconds};

use super::*;
use crate::interpolator::{
    FloatKey, SplineChannel, SplineData, SplineTransform, TransformInterpolator, TransformKeys,
    Vec3Key, quat_array, translation_array,
};

/// Builds a rotation quaternion from `w, x, y, z` values.
fn quat(w: f32, x: f32, y: f32, z: f32) -> Quaternion {
    Quaternion { x, y, z, w }
}

/// Builds a quaternion key at one absolute time.
fn quat_key(time: f32, value: Quaternion) -> crate::interpolator::QuatKey {
    crate::interpolator::QuatKey {
        time,
        rotation: value,
    }
}

/// Builds a translation key at one absolute time.
fn vec_key(time: f32, x: f32, y: f32, z: f32) -> Vec3Key {
    Vec3Key {
        time,
        translation: Offset { x, y, z },
    }
}

/// Builds a scalar key at one absolute time.
fn float_key(time: f32, value: f32) -> FloatKey {
    FloatKey { time, value }
}

/// Builds a keyed transform interpolator for sampling tests.
fn keyed_interpolator(keys: TransformKeys) -> TransformInterpolator {
    TransformInterpolator {
        default: KfTransform::IDENTITY,
        keys: Some(keys),
        spline: None,
    }
}

/// Builds one text key at an absolute time.
fn text_key(time: f32, text: &str) -> TextKey {
    TextKey {
        time,
        text: text.to_string(),
    }
}

/// Builds one single-track sequence with the supplied translation keys.
fn translation_sequence(
    name: &str,
    node: &str,
    stop_time: f32,
    translations: Vec<Vec3Key>,
    text_keys: Vec<TextKey>,
) -> KfSequence {
    let interpolator = keyed_interpolator(TransformKeys {
        rotations: Vec::new(),
        translations,
        scales: Vec::new(),
    });
    let track = ControllerTrack {
        node: node.to_string(),
        priority: 10,
        controller_type: Some("NiTransformController".to_string()),
        interpolator_id: None,
        interpolator: Some(Box::new(interpolator)),
    };

    KfSequence {
        name: name.to_string(),
        start_time: 0.0,
        stop_time,
        duration: stop_time,
        cycle_type: 0,
        frequency: 1.0,
        accum_root: Some(node.to_string()),
        tracks: vec![track],
        text_keys,
    }
}

/// Builds a two-key head track sequence for loop and clamp tests.
fn head_track_sequence() -> KfSequence {
    translation_sequence(
        "Test",
        "Bip01 Head",
        10.0,
        vec![vec_key(0.0, 0.0, 0.0, 0.0), vec_key(10.0, 10.0, 0.0, 0.0)],
        vec![
            text_key(0.0, "start"),
            text_key(2.0, "StartLoop"),
            text_key(4.0, "EndLoop"),
            text_key(10.0, "end"),
        ],
    )
}

#[test]
fn transform_converts_to_identity_matrix() {
    let matrix = KfTransform::IDENTITY.to_matrix();
    let point = matrix.transform_point(Position::new(1.0, 2.0, 3.0));

    assert_eq!(point, Position::new(1.0, 2.0, 3.0));
}

#[test]
fn rotation_matrix_uses_nif_wxyz_order() {
    let mut transform = KfTransform::IDENTITY;
    transform.rotation = quat(
        std::f32::consts::FRAC_1_SQRT_2,
        0.0,
        0.0,
        std::f32::consts::FRAC_1_SQRT_2,
    );

    let x = transform
        .to_matrix()
        .transform_point(Position::new(1.0, 0.0, 0.0));

    assert!(x.y > 0.99, "{x:?}");
}

#[test]
fn rejects_without_controller_sequence_root() {
    let error = parse(Vec::new()).expect_err("empty input must fail");

    assert!(matches!(error, KfError::Container { .. }));
}

#[test]
fn misses_oversized_animation_inputs_without_parsing() {
    let error = parse(vec![0u8; MAX_KF_BYTES + 1]).expect_err("oversized file must fail");

    assert!(matches!(error, KfError::TooLarge { .. }));
}

#[test]
fn keyframed_transform_interpolates_translation_rotation_and_scale() {
    let diagonal = std::f32::consts::FRAC_1_SQRT_2;
    let interpolator = keyed_interpolator(TransformKeys {
        rotations: vec![
            quat_key(0.0, quat(1.0, 0.0, 0.0, 0.0)),
            quat_key(2.0, quat(diagonal, 0.0, 0.0, diagonal)),
        ],
        translations: vec![vec_key(0.0, 0.0, 0.0, 0.0), vec_key(2.0, 10.0, 4.0, -2.0)],
        scales: vec![float_key(0.0, 1.0), float_key(2.0, 3.0)],
    });

    let middle = crate::sample::sample_transform(&interpolator, 1.0);
    let shift = translation_array(middle.translation);
    let spin = quat_array(middle.rotation);

    assert!((shift[0] - 5.0).abs() < 1e-5);
    assert!((shift[1] - 2.0).abs() < 1e-5);
    assert!((shift[2] + 1.0).abs() < 1e-5);
    assert!((middle.scale - 2.0).abs() < 1e-5);
    assert!((spin[0] - 0.923_879_5).abs() < 1e-4);
    assert!((spin[3] - 0.382_683_43).abs() < 1e-4);
}

#[test]
fn compact_spline_channel_dequantizes_and_clamps_endpoints() {
    let data = SplineData {
        floats: Vec::new(),
        compact: vec![
            0, 0, 0, 0, 16383, 16383, 16383, 16383, 32767, 32767, 32767, 32767, 0, 0, 0, 0,
        ],
    };
    let invalid = SplineChannel {
        handle: u32::MAX,
        offset: f32::MAX,
        half_range: f32::MAX,
    };
    let spline = SplineTransform {
        start: 0.0,
        stop: 1.0,
        control_points: 4,
        data,
        translation: invalid,
        rotation: SplineChannel {
            handle: 0,
            offset: 0.0,
            half_range: 10.0,
        },
        scale: invalid,
        default: KfTransform::IDENTITY,
    };
    let interpolator = TransformInterpolator {
        default: KfTransform::IDENTITY,
        keys: None,
        spline: Some(spline),
    };

    let start = crate::sample::sample_transform(&interpolator, 0.0);
    let end = crate::sample::sample_transform(&interpolator, 5.0);

    assert!(KfTransform::sane_vec(quat_array(start.rotation)));
    assert!(KfTransform::sane_vec(quat_array(end.rotation)));
    assert!(translation_array(start.translation)[0].abs() < 1e-5);
    assert!((end.scale - 1.0).abs() < 1e-5);
}

#[test]
fn sequence_loop_uses_marker_keys_and_clamp_holds_the_end() {
    let sequence = head_track_sequence();

    assert_eq!(sequence.loop_range(), (2.0, 4.0));

    let wrapped = sequence.sample_loop(Seconds::new(2.5));
    let head = wrapped.node("Bip01 Head").expect("head track");

    assert!(
        (translation_array(head.translation)[0] - 2.5).abs() < 1e-4,
        "{head:?}"
    );

    let clamped = sequence.sample_clamped(Seconds::new(50.0));
    let head = clamped.node("Bip01 Head").expect("head track");

    assert!(
        (translation_array(head.translation)[0] - 4.0).abs() < 1e-4,
        "{head:?}"
    );

    let events = sequence.text_keys_between(Seconds::new(1.0), Seconds::new(5.0));

    assert_eq!(events.len(), 2);
}

/// Builds a sequence whose accumulator root translates over its loop span.
fn root_track_sequence() -> KfSequence {
    translation_sequence(
        "Walk",
        "Bip01",
        4.0,
        vec![vec_key(0.0, 0.0, 0.0, 0.0), vec_key(4.0, 0.0, 20.0, 0.0)],
        vec![text_key(2.0, "StartLoop"), text_key(4.0, "EndLoop")],
    )
}

#[test]
fn root_speed_uses_the_accumulation_root_loop_span() {
    let sequence = root_track_sequence();
    let speed = sequence.root_speed().expect("root speed");

    assert!((speed - 5.0).abs() < 1.0e-4, "{speed}");
}

#[test]
fn sentinel_transform_channels_fall_back_to_identity_matrix() {
    let transform = KfTransform {
        translation: Offset {
            x: f32::NAN,
            y: 0.0,
            z: 0.0,
        },
        rotation: quat(0.0, 0.0, 0.0, 0.0),
        scale: -f32::MAX,
        translation_valid: false,
        rotation_valid: false,
        scale_valid: false,
    };
    let point = transform
        .to_matrix()
        .transform_point(Position::new(1.0, 2.0, 3.0));

    assert_eq!(point, Position::new(1.0, 2.0, 3.0));
}

/// Loads one retail animation and checks its sampled pose validity.
fn assert_retail_animation(assets: &openfnv_assets::AssetSource, path: &str) {
    let bytes = assets
        .read_model(path)
        .unwrap_or_else(|| panic!("missing {path}"));
    let sequence = parse(bytes).unwrap_or_else(|error| panic!("{path}: {error}"));

    assert!(sequence.duration > 0.0, "{path}");
    assert!(!sequence.tracks.is_empty(), "{path}");
    assert!(!sequence.text_keys.is_empty(), "{path}");

    let first = sequence.sample_loop(Seconds::new(0.1));
    let later = sequence.sample_loop(Seconds::new(sequence.duration * 0.5));
    let mut changed = false;

    for (name, transform) in &first.nodes {
        let matrix = transform.to_matrix();
        let row = matrix.first_row;

        assert!(
            row.x.is_finite()
                && row.y.is_finite()
                && row.z.is_finite()
                && row.w.is_finite()
                && matrix.second_row.w.is_finite()
                && matrix.third_row.w.is_finite(),
            "{path} {name}"
        );

        if let Some(other) = later.node(name)
            && (other.rotation != transform.rotation || other.translation != transform.translation)
        {
            changed = true;
        }
    }

    assert!(changed, "{path} animation did not advance between samples");
}

#[test]
fn parses_retail_opening_kf_assets_when_available() {
    let Some(plugin) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };
    let data_dir = plugin.parent().expect("data directory");
    let assets = match openfnv_assets::AssetSource::open(data_dir) {
        Ok(assets) => assets,
        Err(_) => return,
    };

    for path in [
        r"Characters\_Male\locomotion\mtidle.kf",
        r"Characters\_Male\IdleAnims\SmokingStanding.kf",
        r"Characters\_Male\IdleAnims\SpecialIdle_NVCG01PlayerWakeup.kf",
    ] {
        assert_retail_animation(&assets, path);
    }
}

#[test]
fn retail_walk_clips_parse_with_expected_root_motion() {
    let Some(plugin) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };
    let data_dir = plugin.parent().expect("data directory");
    let Ok(assets) = openfnv_assets::AssetSource::open(data_dir) else {
        return;
    };

    let male = assets
        .read_model(r"Characters\_Male\locomotion\male\mtforward.kf")
        .expect("male walk clip");
    let male = parse(male).expect("parse male walk clip");
    let speed = male.root_speed().expect("male root speed");

    assert!((speed - 85.26).abs() < 0.5, "male root speed {speed}");

    let female = assets
        .read_model(r"Characters\_Male\locomotion\female\mtforward.kf")
        .expect("female walk clip");
    let female = parse(female).expect("parse female walk clip");

    assert!(female.duration > 1.0, "{}", female.duration);
    assert!(female.cycles());
    assert_eq!(female.root_speed(), None);
}

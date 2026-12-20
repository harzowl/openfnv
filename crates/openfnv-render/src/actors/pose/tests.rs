use super::*;

/// Builds a pure translation matrix.
fn translate_matrix(x: f32, y: f32, z: f32) -> TransformMatrix {
    let mut matrix = TransformMatrix::IDENTITY;

    matrix.first_row.w = x;
    matrix.second_row.w = y;
    matrix.third_row.w = z;

    matrix
}

#[test]
fn weapon_bone_follows_hand_rotations() {
    let hand_world = translate_matrix(10.0, 0.0, 0.0);
    let weapon_world = translate_matrix(15.0, 0.0, 0.0);
    let hierarchy = vec![
        SceneNode {
            name: Some("Bip01 R Hand".to_string()),
            parent: None,
            local: hand_world,
            world: hand_world,
        },
        SceneNode {
            name: Some("Weapon".to_string()),
            parent: Some(0),
            local: translate_matrix(5.0, 0.0, 0.0),
            world: weapon_world,
        },
    ];
    let rotation = BoneRotation {
        bone: "Bip01 R Hand".to_string(),
        axis: Direction::new(0.0, 0.0, 1.0),
        angle: std::f32::consts::FRAC_PI_2,
    };
    let bones = pose_skeleton_bones(&hierarchy, &[rotation], None);
    let point = bones
        .get("Weapon")
        .expect("weapon bone")
        .transform_point(Position::ZERO);

    assert!((point.x - 10.0).abs() < 1e-4, "{point:?}");
    assert!((point.y - 5.0).abs() < 1e-4, "{point:?}");
}

#[test]
fn equipment_attachment_uses_named_bone_then_hand_fallback() {
    let weapon = translate_matrix(15.0, 0.0, 0.0);
    let hand = translate_matrix(10.0, 0.0, 0.0);
    let head = translate_matrix(0.0, 0.0, 112.0);
    let bones = HashMap::from([
        ("Weapon".to_string(), weapon),
        ("Bip01 R Hand".to_string(), hand),
        ("Bip01 Head".to_string(), head),
    ]);

    assert_eq!(
        equipment_attachment_bone(ActorPartKind::Weapon, Some("Weapon"), &bones, Some(&head)),
        Some(&weapon)
    );
    assert_eq!(
        equipment_attachment_bone(ActorPartKind::Weapon, Some("Missing"), &bones, Some(&head)),
        Some(&hand)
    );
    assert_eq!(
        equipment_attachment_bone(ActorPartKind::Equipment, None, &bones, Some(&head)),
        None
    );
}

#[test]
fn retail_walk_clip_root_translation_is_removed_for_controller_motion() {
    let Some(plugin) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };
    let Some(data_dir) = plugin.parent() else {
        return;
    };
    let assets = openfnv_assets::AssetSource::open(data_dir).expect("archives");
    let bytes = assets
        .read_model(r"Characters\_Male\locomotion\male\mtforward.kf")
        .expect("male walk clip");
    let sequence = openfnv_formats_kf::parse(bytes).expect("parse walk clip");
    let root = sequence.accum_root.clone().expect("accumulation root");
    let pose = sample_actor_animation(&sequence, Seconds::new(0.4), true);
    let sampled = pose.node(&root).expect("root track");

    assert!(!sampled.translation_valid, "root translation stays active");
    assert!(sampled.rotation_valid, "root rotation was removed");
}

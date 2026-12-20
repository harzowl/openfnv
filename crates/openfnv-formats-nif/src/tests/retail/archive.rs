//! Retail mesh tests.

use openfnv_formats_bsa::{Archive, ArchivePath};

use super::super::*;

fn retail_mesh() -> Option<Nif> {
    retail_nif(r"meshes\ammo\10mmammo.nif")
}

fn retail_nif(path: &str) -> Option<Nif> {
    archive_nif("Fallout - Meshes.bsa", path)
}

/// Reads and parses one NIF from a named retail archive.
pub(crate) fn archive_nif(archive_name: &str, path: &str) -> Option<Nif> {
    let archive_path = openfnv_test_support::game_data_file(archive_name)?;
    let archive = Archive::open(&archive_path).ok()?;
    let path = ArchivePath::parse(path).ok()?;
    let entry = archive.find(&path)?;
    let bytes = archive.read_entry(entry).ok()?;

    Nif::from_bytes(bytes).ok()
}

#[test]
fn parses_a_retail_mesh() {
    let Some(nif) = retail_mesh() else {
        return;
    };

    assert_eq!(nif.version(), 0x1402_0007);
    assert!(!nif.block_types().is_empty());
    assert!(!nif.blocks().is_empty());

    let root = nif
        .parse_node(nif.blocks()[nif.roots()[0]])
        .expect("parse root")
        .expect("root node");

    assert_eq!(root.object.name.as_deref(), Some("44MagnumAmmoBox"));
    assert_eq!(root.object.collision, Some(5));
    assert!(root.children.contains(&6));

    let data = nif
        .parse_geometry_data(block(&nif, "NiTriStripsData"))
        .expect("parse geometry")
        .expect("geometry");

    assert_eq!(data.positions.len(), 24);
    assert_eq!(data.normals.len(), 24);
    assert_eq!(data.tangents.len(), 24);
    assert_eq!(data.bitangents.len(), 24);
    assert_eq!(data.uvs.len(), 24);
    assert!(data.colors.is_empty());
    assert!(!data.indices.is_empty());
    assert_eq!(data.indices.len() % 3, 0);

    let scene = nif.build_scene().expect("scene");

    assert_eq!(scene.meshes.len(), 1);

    let mesh = &scene.meshes[0];

    assert_eq!(mesh.geometry.positions.len(), 24);
    assert!(mesh.material.shader.is_some());
    assert_eq!(
        mesh.material
            .textures
            .as_ref()
            .expect("textures")
            .paths
            .len(),
        6
    );
    assert!(mesh.material.material.is_some());
    assert!((mesh.world.third_row.w - 6.528).abs() < 0.01);
}

#[test]
fn parses_retail_materials() {
    let Some(nif) = retail_mesh() else {
        return;
    };

    let shader = nif
        .parse_shader(block(&nif, "BSShaderPPLightingProperty"))
        .expect("parse shader")
        .expect("shader");

    assert_eq!(shader.shader_type, 1);
    assert_eq!(shader.clamp_mode, 3);

    let texture_index = shader.texture_set.expect("texture set") as usize;

    assert_eq!(
        nif.block_type(nif.blocks()[texture_index]),
        Some("BSShaderTextureSet")
    );

    let textures = nif
        .parse_texture_set(block(&nif, "BSShaderTextureSet"))
        .expect("parse textures")
        .expect("textures");

    assert_eq!(textures.paths.len(), 6);
    assert!(textures.paths[0].ends_with("10mmAmmo.dds"));

    let material = nif
        .parse_material_property(block(&nif, "NiMaterialProperty"))
        .expect("parse material")
        .expect("material");

    assert_eq!(material.glossiness, 60.0);
    assert_eq!(material.alpha, 1.0);
}

#[test]
fn parses_the_ammo_collision_hull() {
    let Some(nif) = retail_mesh() else {
        return;
    };
    let bodies = nif.collision_bodies().expect("collision bodies");

    assert_eq!(bodies.len(), 1);

    let body = &bodies[0];

    assert_eq!(body.body, 4);
    assert_eq!(body.target, Some(0));
    assert_eq!(body.transform, crate::tests::identity_matrix());

    let vertices = match &body.shape {
        crate::CollisionShape::ConvexHull { vertices } => vertices,
        _ => panic!("expected a convex hull"),
    };

    assert_eq!(vertices.len(), 8);
    assert!(vertices.iter().all(|vertex| {
        [vertex.x, vertex.y, vertex.z]
            .iter()
            .all(|value| value.abs() < 100.0)
    }));
}

fn fence_mesh() -> Option<Nif> {
    retail_nif(r"meshes\scol\scolgoodpringsfenceb01.nif")
}

#[test]
fn parses_the_fence_packed_trimesh() {
    let Some(nif) = fence_mesh() else {
        return;
    };
    let bodies = nif.collision_bodies().expect("collision bodies");

    assert!(bodies.iter().any(|body| {
        let crate::CollisionShape::Trimesh {
            vertices,
            triangles,
        } = &body.shape
        else {
            return false;
        };

        !vertices.is_empty() && !triangles.is_empty()
    }));
}

#[test]
fn parses_the_atmosphere_and_cloud_sky_models() {
    let Some(atmosphere) = retail_nif(r"meshes\sky\atmosphere.nif") else {
        return;
    };
    let scene = atmosphere.build_scene().expect("atmosphere scene");

    assert_eq!(scene.meshes.len(), 1);
    assert_eq!(scene.meshes[0].geometry.positions.len(), 389);
    assert_eq!(scene.meshes[0].geometry.colors.len(), 389);

    let sky = scene.meshes[0]
        .material
        .sky
        .as_ref()
        .expect("atmosphere sky shader");

    assert_eq!(sky.kind, 2);
    assert!(sky.texture.is_empty());

    let Some(clouds) = retail_nif(r"meshes\sky\clouds.nif") else {
        return;
    };
    let scene = clouds.build_scene().expect("cloud scene");

    assert_eq!(scene.meshes.len(), 4);

    for mesh in &scene.meshes {
        assert_eq!(mesh.material.sky.as_ref().map(|sky| sky.kind), Some(3));
    }

    assert!(
        scene.meshes[0]
            .material
            .sky
            .as_ref()
            .expect("cloud dome")
            .texture
            .ends_with("cloudcloudy.dds")
    );
}

#[test]
fn resolves_the_vulture_no_lighting_texture() {
    let Some(nif) = retail_nif(r"meshes\effects\ambient\fxvulturesnv.nif") else {
        return;
    };
    let scene = nif.build_scene().expect("scene");

    assert!(!scene.meshes.is_empty());

    for mesh in &scene.meshes {
        assert!(mesh.material.no_lighting.is_some());

        let paths = &mesh.material.textures.as_ref().expect("textures").paths;
        let base = paths.first().expect("base texture");

        assert!(
            base.to_ascii_lowercase().ends_with("vulture01.dds"),
            "{base}"
        );
    }
}

#[test]
fn ignores_the_root_fade_rotation_on_a_room_tile() {
    let Some(nif) = retail_nif(r"meshes\dungeons\NV_Goodsprings\NVGSRmWallExSm.NIF") else {
        return;
    };
    let root = nif
        .parse_node(nif.blocks()[nif.roots()[0]])
        .expect("parse root")
        .expect("root node");
    let scene = nif.build_scene().expect("scene");

    assert!(
        root.object.rotation.first_row.y.abs() > 0.9,
        "tile root is rotated"
    );
    assert!(!scene.meshes.is_empty());

    for mesh in &scene.meshes {
        assert!(mesh.world.first_row.x > 0.999, "tile mesh is rotated");
        assert!(mesh.world.first_row.y.abs() < 1e-5, "tile mesh is rotated");
        assert!(mesh.world.second_row.y > 0.999, "tile mesh is rotated");
        assert!(mesh.world.third_row.z > 0.999, "tile mesh is rotated");
    }
}

fn axis_span(mesh: &crate::Mesh, axis: usize) -> f32 {
    let world = mesh.world;
    let row = match axis {
        0 => world.first_row,
        1 => world.second_row,
        _ => world.third_row,
    };
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;

    for p in &mesh.geometry.positions {
        let value = row.x * p.x + row.y * p.y + row.z * p.z + row.w;
        min = min.min(value);
        max = max.max(value);
    }

    max - min
}

#[test]
fn keeps_ceiling_fan_blades_horizontal() {
    let Some(nif) = retail_nif(r"meshes\clutter\nv_fan.nif") else {
        return;
    };
    let scene = nif.build_scene().expect("scene");
    let blades = scene
        .meshes
        .iter()
        .find(|mesh| {
            mesh.name
                .as_deref()
                .is_some_and(|name| name.starts_with("FanBlades"))
        })
        .expect("fan blades mesh");
    let (x, y, z) = (
        axis_span(blades, 0),
        axis_span(blades, 1),
        axis_span(blades, 2),
    );

    assert!(z < x * 0.5 && z < y * 0.5, "blade spans x {x} y {y} z {z}");
}

#[test]
fn reads_the_player_skeleton_bound() {
    let Some(nif) = retail_nif(r"meshes\characters\_male\skeleton.nif") else {
        return;
    };
    let bound = nif.bound().expect("skeleton BSBound");

    assert!((bound.center.x).abs() < 0.01);
    assert!((bound.center.y).abs() < 0.01);
    assert!((bound.center.z - 66.22).abs() < 0.05);
    assert!((bound.half_extents.x - 23.10).abs() < 0.05);
    assert!((bound.half_extents.y - 17.64).abs() < 0.05);
    assert!((bound.half_extents.z - 66.22).abs() < 0.05);
}

#[test]
fn parses_segments_of_a_retail_distant_object_block() {
    let Some(nif) =
        retail_nif(r"meshes\landscape\lod\wastelandnv\blocks\wastelandnv.level4.x-16.y0.nif")
    else {
        return;
    };
    let segments = segmented_shape_segments(&nif);
    let scene = nif.build_scene().expect("scene");
    let mesh = scene
        .meshes
        .iter()
        .find(|mesh| !mesh.segments.is_empty())
        .expect("segmented mesh");

    assert_eq!(segments.len(), 16);
    assert_eq!(mesh.segments, segments);
    assert_eq!(segments[0].first_triangle, 0);
    assert_eq!(
        segments
            .iter()
            .map(|segment| segment.triangles)
            .sum::<u32>(),
        (mesh.geometry.indices.len() / 3) as u32
    );

    for pair in segments.windows(2) {
        assert_eq!(
            pair[1].first_triangle,
            pair[0].first_triangle + pair[0].triangles
        );
    }
}

/// Returns the parsed segment table of a block's first segmented shape.
fn segmented_shape_segments(nif: &Nif) -> Vec<crate::Segment> {
    let shape = nif
        .blocks()
        .iter()
        .copied()
        .find(|block| nif.block_type(*block) == Some("BSSegmentedTriShape"))
        .expect("segmented shape");

    nif.segments(shape)
}

#[test]
fn parses_segmented_object_block_with_empty_cell_slots() {
    let Some(nif) =
        retail_nif(r"meshes\landscape\lod\wastelandnv\blocks\wastelandnv.level4.x4.y-28.nif")
    else {
        return;
    };
    let segments = segmented_shape_segments(&nif);

    assert_eq!(segments.len(), 16);
    assert_eq!(segments[2].triangles, 0);
    assert_eq!(
        segments
            .iter()
            .map(|segment| segment.triangles)
            .sum::<u32>(),
        7140
    );
}

#[test]
fn retail_head_skin_bind_pose_matches_scene_transform() {
    let Some(head) = archive_nif(
        "Fallout - Meshes.bsa",
        r"meshes\Characters\Head\HeadHuman.NIF",
    ) else {
        return;
    };
    let mut bones = std::collections::HashMap::new();

    for node in head.scene_nodes().expect("nodes") {
        if let Some(name) = node.name {
            bones.insert(name, node.world);
        }
    }

    let scene = head.build_scene().expect("head scene");
    let mesh = &scene.meshes[0];
    let skin = mesh.skin.as_ref().expect("skin");

    assert!(skin.bones.len() >= 5);
    assert!(!skin.weights.is_empty());
    assert!(skin.weights.iter().any(|weights| !weights.is_empty()));

    let mut max_error = 0.0f32;

    for (index, position) in mesh.geometry.positions.iter().enumerate() {
        let weights = &skin.weights[index];
        let mut skinned = openfnv_core::Position::new(0.0, 0.0, 0.0);
        let mut total = 0.0;

        for weight in weights {
            let bone = &skin.bones[usize::from(weight.bone)];
            let name = bone.name.as_deref().expect("bone name");
            let world = bones.get(name).expect("bind bone matrix");
            let point = world
                .multiply(&bone.inverse_bind)
                .transform_point(*position);

            skinned.x += point.x * weight.weight;
            skinned.y += point.y * weight.weight;
            skinned.z += point.z * weight.weight;
            total += weight.weight;
        }

        assert!(total > 0.0, "vertex {index} has no weights");

        let expected = mesh.world.transform_point(*position);
        let error = ((skinned.x / total - expected.x).powi(2)
            + (skinned.y / total - expected.y).powi(2)
            + (skinned.z / total - expected.z).powi(2))
        .sqrt();

        max_error = max_error.max(error);
    }

    assert!(max_error < 0.001, "bind error {max_error}");
}

#[test]
fn parses_retail_furniture_markers() {
    let Some(nif) = retail_nif(r"meshes\furniture\suburban\subchairdirty01.nif") else {
        return;
    };
    let markers = nif.furniture_markers().expect("furniture markers");

    assert_eq!(markers.len(), 3);
    assert!((markers[0].position.x + 53.747).abs() < 0.01);
    assert!((markers[0].position.y - 7.548).abs() < 0.01);
    assert!((markers[0].position.z + 35.557).abs() < 0.01);
    assert!((markers[0].heading - std::f32::consts::FRAC_PI_2).abs() < 0.01);
    assert_eq!(markers[0].kind, 11);
    assert!((markers[1].heading - std::f32::consts::PI * 1.5).abs() < 0.01);
    assert_eq!(markers[1].kind, 12);
    assert!((markers[2].position.y - 62.787).abs() < 0.01);
    assert!((markers[2].heading - std::f32::consts::PI).abs() < 0.01);
    assert_eq!(markers[2].kind, 14);
}

//! Retail mesh tests.

use openfnv_formats_bsa::{Archive, ArchivePath};

use super::*;

fn retail_mesh() -> Option<Nif> {
    retail_nif(r"meshes\ammo\10mmammo.nif")
}

fn retail_nif(path: &str) -> Option<Nif> {
    let archive_path = openfnv_test_support::game_data_file("Fallout - Meshes.bsa")?;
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
    assert!((mesh.world[2][3] - 6.528).abs() < 0.01);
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
    assert!(
        vertices
            .iter()
            .all(|vertex| vertex.iter().all(|value| value.abs() < 100.0))
    );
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

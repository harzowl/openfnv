//! Renderer state, upload and frame tests.

mod frame;
mod retail;
mod transform;

use openfnv_formats_dds::{Dds, PixelFormat};
use openfnv_formats_nif::{
    Alpha, GeometryData, Material, Mesh, Scene, Shader, Stencil, TextureSet, ZBuffer,
};

use crate::{
    BlendFactor, BlendMode, Compare, CullMode, Gpu, PipelineCache, PipelineKey, RenderMaterial,
    RenderScene, ShaderModel, Vertex,
};

fn geometry() -> GeometryData {
    GeometryData {
        positions: Vec::new(),
        normals: Vec::new(),
        tangents: Vec::new(),
        bitangents: Vec::new(),
        uvs: Vec::new(),
        colors: Vec::new(),
        indices: Vec::new(),
        bound_center: [0.0; 3],
        bound_radius: 0.0,
    }
}

fn mesh(material: Material, x: f32, name: &str) -> Mesh {
    Mesh {
        name: Some(name.to_string()),
        world: [
            [1.0, 0.0, 0.0, x],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ],
        geometry: geometry(),
        material,
    }
}

fn shader(shader_type: u32) -> Shader {
    Shader {
        property_flags: 0,
        shader_type,
        shader_flags: 0,
        shader_flags2: 0,
        environment_scale: 0.0,
        clamp_mode: 0,
        texture_set: None,
        refraction_strength: 0.0,
        refraction_fire_period: 0,
        parallax_max_passes: 0.0,
        parallax_scale: 0.0,
    }
}

#[test]
fn selects_lit_and_unlit_models() {
    let lit = RenderMaterial::from_nif(&Material::default());
    let unlit = RenderMaterial::from_nif(&Material {
        shader: Some(shader(33)),
        ..Material::default()
    });

    assert_eq!(lit.state.shader, ShaderModel::Lit);
    assert_eq!(unlit.state.shader, ShaderModel::Unlit);
}

#[test]
fn maps_blend_and_alpha_test() {
    let flags = 0x0001 | (6 << 1) | (7 << 5) | 0x0200 | (3 << 10);
    let material = RenderMaterial::from_nif(&Material {
        alpha: Some(Alpha {
            flags,
            threshold: 128,
        }),
        ..Material::default()
    });

    assert_eq!(
        material.state.blend,
        BlendMode::Blend {
            source: BlendFactor::SourceAlpha,
            destination: BlendFactor::InverseSourceAlpha,
        }
    );
    assert_eq!(
        material.state.alpha_test,
        Some(crate::AlphaTest {
            function: Compare::LessEqual,
            threshold: 128,
        })
    );
}

#[test]
fn maps_depth_and_cull() {
    let material = RenderMaterial::from_nif(&Material {
        zbuffer: Some(ZBuffer {
            flags: 0x0001 | 0x0002 | (4 << 2),
        }),
        stencil: Some(Stencil {
            flags: 0x0001 | (3 << 10),
            reference: 0,
            mask: 0,
        }),
        ..Material::default()
    });

    assert_eq!(material.state.depth.function, Compare::Greater);
    assert!(material.state.depth.test);
    assert!(material.state.depth.write);
    assert_eq!(material.state.cull, CullMode::None);
}

#[test]
fn carries_texture_paths() {
    let material = RenderMaterial::from_nif(&Material {
        textures: Some(TextureSet {
            paths: vec!["textures\\diffuse.dds".to_string()],
        }),
        ..Material::default()
    });

    assert_eq!(material.textures, ["textures\\diffuse.dds"]);
}

#[test]
fn pipeline_keys_include_state() {
    let opaque = PipelineKey::from_material(&Material::default());
    let blended = PipelineKey::from_material(&Material {
        alpha: Some(Alpha {
            flags: 0x0001,
            threshold: 0,
        }),
        ..Material::default()
    });

    assert_ne!(opaque, blended);
}

#[test]
fn orders_opaque_and_blended_draws() {
    let scene = Scene {
        meshes: vec![
            mesh(Material::default(), 1.0, "near-opaque"),
            mesh(
                Material {
                    alpha: Some(Alpha {
                        flags: 0x0001,
                        threshold: 0,
                    }),
                    ..Material::default()
                },
                2.0,
                "near-blended",
            ),
            mesh(
                Material {
                    alpha: Some(Alpha {
                        flags: 0x0001,
                        threshold: 0,
                    }),
                    ..Material::default()
                },
                10.0,
                "far-blended",
            ),
            mesh(Material::default(), 3.0, "far-opaque"),
        ],
    };
    let render = RenderScene::build(scene, [0.0, 0.0, 0.0]);

    assert_eq!(render.opaque.len(), 2);
    assert_eq!(render.blended.len(), 2);
    assert_eq!(render.blended[0].mesh.name.as_deref(), Some("far-blended"));
    assert_eq!(render.blended[1].mesh.name.as_deref(), Some("near-blended"));
}

#[test]
fn acquires_a_headless_device_when_available() {
    let Some(gpu) = Gpu::headless() else {
        return;
    };

    let info = gpu.adapter_info();

    assert!(!info.name.is_empty());
    assert!(gpu.device().limits().max_texture_dimension_2d > 0);
}

fn triangle_mesh(material: Material, x: f32) -> Mesh {
    let mut mesh = mesh(material, x, "triangle");

    mesh.geometry = GeometryData {
        positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
        normals: vec![[0.0, 0.0, 1.0]; 3],
        uvs: vec![[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]],
        indices: vec![0, 1, 2],
        ..geometry()
    };
    mesh
}

fn rgba_dds(width: u32, height: u32) -> Dds {
    let payload = (width * height * 4) as usize;
    let mut bytes = vec![0u8; 128 + payload];
    bytes[128..].fill(0xff);

    bytes[..4].copy_from_slice(b"DDS ");
    bytes[4..8].copy_from_slice(&124u32.to_le_bytes());
    bytes[12..16].copy_from_slice(&height.to_le_bytes());
    bytes[16..20].copy_from_slice(&width.to_le_bytes());
    bytes[24..28].copy_from_slice(&1u32.to_le_bytes());
    bytes[28..32].copy_from_slice(&1u32.to_le_bytes());
    bytes[76..80].copy_from_slice(&32u32.to_le_bytes());
    bytes[88..92].copy_from_slice(&32u32.to_le_bytes());

    Dds::from_bytes(bytes).expect("dds")
}

#[test]
fn applies_the_world_transform_to_vertices() {
    let mesh = triangle_mesh(Material::default(), 4.0);
    let vertices = Vertex::from_mesh(&mesh);

    assert_eq!(vertices.len(), 3);
    assert_eq!(vertices[0].position, [4.0, 0.0, 0.0]);
    assert_eq!(vertices[1].position, [5.0, 0.0, 0.0]);
    assert_eq!(vertices[2].normal, [0.0, 0.0, 1.0]);
    assert_eq!(vertices[0].color, [1.0; 4]);
}

#[test]
fn maps_dds_formats_to_texture_formats() {
    assert_eq!(
        crate::texture_format(PixelFormat::Dxt1),
        Some(wgpu::TextureFormat::Bc1RgbaUnormSrgb)
    );
    assert_eq!(
        crate::texture_format(PixelFormat::Dxt5),
        Some(wgpu::TextureFormat::Bc3RgbaUnormSrgb)
    );
    assert_eq!(
        crate::texture_format(PixelFormat::Ati2),
        Some(wgpu::TextureFormat::Bc5RgUnorm)
    );
    assert_eq!(
        crate::texture_format(PixelFormat::Uncompressed { bytes_per_pixel: 4 }),
        Some(wgpu::TextureFormat::Rgba8UnormSrgb)
    );
    assert_eq!(
        crate::texture_format(PixelFormat::Uncompressed { bytes_per_pixel: 1 }),
        None
    );
}

#[test]
fn uploads_a_mesh_and_a_texture() {
    let Some(gpu) = Gpu::headless() else {
        return;
    };

    let uploaded = gpu.upload_mesh(&triangle_mesh(Material::default(), 0.0));
    let texture = gpu.upload_texture(&rgba_dds(4, 4));

    let uploaded = uploaded.expect("mesh");
    let texture = texture.expect("texture");

    assert_eq!(uploaded.index_count(), 3);
    assert_eq!(texture.texture().width(), 4);
}

#[test]
fn caches_one_pipeline_per_key() {
    let Some(gpu) = Gpu::headless() else {
        return;
    };

    let mut cache = PipelineCache::new(gpu.device());
    let key = PipelineKey::from_render(&RenderMaterial::from_nif(&Material::default()));
    let blended = PipelineKey::from_render(&RenderMaterial::from_nif(&Material {
        alpha: Some(Alpha {
            flags: 0x0001,
            threshold: 0,
        }),
        ..Material::default()
    }));

    let first = cache.get(gpu.device(), key) as *const _;
    let second = cache.get(gpu.device(), key) as *const _;
    let other = cache.get(gpu.device(), blended) as *const _;

    assert_eq!(first, second);
    assert_ne!(first, other);
}

fn terrain_landscape() -> openfnv_data::Landscape {
    let mut heights = Vec::new();
    heights.extend_from_slice(&100.0f32.to_le_bytes());
    heights.extend_from_slice(&[0u8; 1089]);
    heights.extend_from_slice(&[0, 0, 0]);

    let base = [0x21u8, 0x43, 0, 0, 2, 9, 0xff, 0xff];

    openfnv_data::Landscape::decode([
        (
            openfnv_formats_esm::Signature::new(*b"VHGT"),
            heights.as_slice(),
        ),
        (
            openfnv_formats_esm::Signature::new(*b"VCLR"),
            vec![0u8; 3267].as_slice(),
        ),
        (
            openfnv_formats_esm::Signature::new(*b"BTXT"),
            base.as_slice(),
        ),
    ])
    .expect("landscape")
}

#[test]
fn builds_four_terrain_quadrants() {
    let landscape = terrain_landscape();
    let meshes = crate::terrain_meshes(&landscape, 2, 3);

    assert_eq!(meshes.len(), 4);
    assert_eq!(meshes[0].quadrant, openfnv_data::Quadrant::BottomLeft);
    assert_eq!(meshes[3].quadrant, openfnv_data::Quadrant::TopRight);

    for mesh in &meshes {
        assert_eq!(mesh.vertices.len(), 289);
        assert_eq!(mesh.indices.len(), 1536);
    }

    assert_eq!(
        meshes[0].vertices[0].position,
        [2.0 * 4096.0, 3.0 * 4096.0, 800.0]
    );
    assert_eq!(
        meshes[0].vertices[288].position,
        [2.0 * 4096.0 + 2048.0, 3.0 * 4096.0 + 2048.0, 800.0]
    );
    assert_eq!(
        meshes[3].vertices[0].position,
        [2.0 * 4096.0 + 2048.0, 3.0 * 4096.0 + 2048.0, 800.0]
    );
    assert_eq!(meshes[2].base_texture.map(|id| id.raw()), Some(0x4321));
    assert_eq!(meshes[0].vertices[0].uv, [0.0, 0.0]);
    assert_eq!(meshes[0].vertices[16].uv, [8.0, 0.0]);
    assert_eq!(meshes[3].vertices[0].uv, [8.0, 8.0]);
    assert_eq!(meshes[0].vertices[0].color, [0.0, 0.0, 0.0, 1.0]);
    assert_eq!(&meshes[0].indices[..6], &[0, 1, 17, 1, 18, 17]);
}

#[test]
fn terrain_triangles_face_up() {
    let landscape = terrain_landscape();
    let mesh = &crate::terrain_meshes(&landscape, 0, 0)[0];
    let first = mesh.vertices[0].position;
    let second = mesh.vertices[1].position;
    let third = mesh.vertices[17].position;
    let edge_a = [
        second[0] - first[0],
        second[1] - first[1],
        second[2] - first[2],
    ];
    let edge_b = [
        third[0] - first[0],
        third[1] - first[1],
        third[2] - first[2],
    ];
    let normal_z = edge_a[0] * edge_b[1] - edge_a[1] * edge_b[0];

    assert!(normal_z > 0.0);
}

#[test]
fn a_landscape_without_heights_has_no_meshes() {
    assert!(crate::terrain_meshes(&openfnv_data::Landscape::default(), 0, 0).is_empty());
}

#[test]
fn uploads_a_terrain_quadrant() {
    let Some(gpu) = Gpu::headless() else {
        return;
    };

    let landscape = terrain_landscape();
    let meshes = crate::terrain_meshes(&landscape, 0, 0);
    let mesh = gpu.upload_terrain(&meshes[0]).expect("terrain");

    assert_eq!(mesh.index_count(), 1536);
}

#[test]
fn first_person_keeps_world_up_near_vertical() {
    for target in [[0.017, 0.0, -0.999], [0.017, 0.0, 0.999]] {
        let camera = crate::Camera::first_person([0.0; 3], target, 1.0);
        let view = camera.view();

        assert_eq!(camera.up, [0.0, 0.0, 1.0]);
        assert!(view[0][2].abs() < 0.05, "{view:?}");
    }
}

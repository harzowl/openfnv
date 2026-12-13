//! Renderer state and ordering tests.

use openfnv_formats_nif::{
    Alpha, GeometryData, Material, Mesh, Scene, Shader, Stencil, TextureSet, ZBuffer,
};

use crate::{
    BlendFactor, BlendMode, Compare, CullMode, PipelineKey, RenderMaterial, RenderScene,
    ShaderModel,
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

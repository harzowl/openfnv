use openfnv_formats::nif::{
    AlphaMode, BlockId, CullMode, DrawMode, NifFile, NifMaterial, NifMesh, ShadeMode,
};

use crate::support::{
    NifBuilder, TestTransform, add_named_node, add_node, add_shape, add_shape_data,
    add_shape_using_data, add_strip_shape, alpha_body, bare_triangle_fixture,
    material_property_body, no_lighting_body, quad_fixture, shader_pp_body, source_texture_body,
    square_fixture, stencil_body, texture_set_body, texturing_property_body, triangle_fixture,
    zbuffer_body,
};

#[test]
fn composes_nested_node_and_shape_transforms() {
    let mut builder = NifBuilder::new();
    let root_name = builder.intern("Root");
    let child_name = builder.intern("Child");
    let shape_name = builder.intern("Shape");

    let shape_transform = TestTransform {
        translation: [0.0, 1.0, 0.0],
        ..TestTransform::default()
    };
    let shape = add_shape(
        &mut builder,
        Some(shape_name),
        &shape_transform,
        &triangle_fixture(),
        &[],
    );

    let child_transform = TestTransform {
        translation: [1.0, 0.0, 0.0],
        ..TestTransform::default()
    };
    let child = add_named_node(
        &mut builder,
        Some(child_name),
        &child_transform,
        &[shape],
        &[],
    );

    let root_transform = TestTransform {
        translation: [10.0, 0.0, 0.0],
        scale: 2.0,
        ..TestTransform::default()
    };
    let root = add_named_node(
        &mut builder,
        Some(root_name),
        &root_transform,
        &[child],
        &[],
    );

    let file = parse_scene(builder, &[root]);
    let scene = file.scene();
    let root_node = &scene.nodes[&BlockId::from_raw(root)];
    let child_node = &scene.nodes[&BlockId::from_raw(child)];
    let shape_node = &scene.shapes[&BlockId::from_raw(shape)];

    assert_eq!(root_node.name, "Root");
    assert_eq!(child_node.name, "Child");
    assert_eq!(shape_node.name, "Shape");
    assert_close(child_node.world_transform.translation.x, 12.0);
    assert_close(shape_node.world_transform.translation.x, 12.0);
    assert_close(shape_node.world_transform.translation.y, 2.0);
    assert_close(child_node.world_transform.scale, 2.0);
    assert!(shape_node.mesh.is_some());
}

#[test]
fn reads_positions_normals_tangents_uvs_colours_and_bounds() {
    let mut builder = NifBuilder::new();
    let shape = add_shape(
        &mut builder,
        None,
        &TestTransform::default(),
        &square_fixture(),
        &[],
    );

    let file = parse_scene(builder, &[shape]);
    let mesh = mesh_for(&file, shape);

    assert_eq!(mesh.positions.len(), 4);
    assert_eq!(mesh.normals.len(), 4);
    assert_eq!(mesh.tangents.len(), 4);
    assert_eq!(mesh.uvs.len(), 4);
    assert_eq!(mesh.colors.len(), 4);
    assert_eq!(mesh.indices.len(), 6);
    assert_close(mesh.bounds.min.x, -1.0);
    assert_close(mesh.bounds.max.y, 1.0);
    assert_eq!(mesh.normals[0].z, 1.0);
    assert_eq!(mesh.tangents[0].tangent.x, 1.0);
    assert_eq!(mesh.tangents[0].bitangent.y, 1.0);
    assert_eq!(mesh.uvs[1].x, 1.0);
    assert_eq!(mesh.colors[0].alpha, 1.0);
}

#[test]
fn expands_strips_with_the_parity_rule() {
    let mut builder = NifBuilder::new();
    let shape = add_strip_shape(&mut builder, &quad_fixture(), &[vec![0, 1, 2, 3]], &[]);

    let file = parse_scene(builder, &[shape]);
    let mesh = mesh_for(&file, shape);

    assert_eq!(mesh.indices, vec![0, 1, 2, 1, 3, 2]);
}

#[test]
fn computes_missing_normals() {
    let mut builder = NifBuilder::new();
    let shape = add_shape(
        &mut builder,
        None,
        &TestTransform::default(),
        &bare_triangle_fixture(),
        &[],
    );

    let file = parse_scene(builder, &[shape]);
    let mesh = mesh_for(&file, shape);

    assert_close(mesh.normals[0].z, 1.0);
    assert_close(mesh.normals[1].z, 1.0);
    assert_close(mesh.normals[2].z, 1.0);
}

#[test]
fn resolves_inherited_shader_and_state_properties() {
    let mut builder = NifBuilder::new();
    let texture_set = builder.add(
        "BSShaderTextureSet",
        texture_set_body(&[
            "textures\\base.dds",
            "textures\\normal.dds",
            "textures\\glow.dds",
            "",
            "",
            "",
        ]),
    );
    let body = shader_pp_body(&mut builder, texture_set);
    let shader = builder.add("BSShaderPPLightingProperty", body);
    let body = alpha_body(&mut builder, 0x0201, 128);
    let alpha = builder.add("NiAlphaProperty", body);
    let body = stencil_body(&mut builder, 0x0C00, 1, 0xFF);
    let stencil = builder.add("NiStencilProperty", body);
    let body = zbuffer_body(&mut builder, 0x0001);
    let zbuffer = builder.add("NiZBufferProperty", body);

    let properties = vec![shader, alpha, stencil, zbuffer];
    let shape = add_shape(
        &mut builder,
        None,
        &TestTransform::default(),
        &triangle_fixture(),
        &[],
    );
    let root = add_node(&mut builder, &[shape], &properties);

    let file = parse_scene(builder, &[root]);
    let material = material_for(&file, shape);

    assert_eq!(material.base_texture.as_deref(), Some("textures\\base.dds"));
    assert_eq!(
        material.normal_texture.as_deref(),
        Some("textures\\normal.dds")
    );
    assert_eq!(material.glow_texture.as_deref(), Some("textures\\glow.dds"));
    assert!(!material.unlit);
    assert!(material.alpha_state.blending);
    assert!(material.alpha_state.alpha_test);
    assert_eq!(material.alpha_state.threshold, 128);
    assert_eq!(
        material.alpha_state.mode(),
        AlphaMode::Mask { threshold: 128 },
    );
    assert_eq!(material.stencil_state.draw_mode, DrawMode::Both);
    assert_eq!(material.cull_mode, CullMode::None);
    assert!(material.depth_state.test);
    assert!(!material.depth_state.write);
    assert_eq!(material.shade_mode, ShadeMode::Smooth);
}

#[test]
fn resolves_an_unlit_shader() {
    let mut builder = NifBuilder::new();
    let body = no_lighting_body(&mut builder, "textures\\glow.dds");
    let shader = builder.add("BSShaderNoLightingProperty", body);
    let shape = add_shape(
        &mut builder,
        None,
        &TestTransform::default(),
        &triangle_fixture(),
        &[shader],
    );

    let file = parse_scene(builder, &[shape]);
    let material = material_for(&file, shape);

    assert!(material.unlit);
    assert_eq!(material.base_texture.as_deref(), Some("textures\\glow.dds"));
}

#[test]
fn resolves_the_legacy_texturing_fallback() {
    let mut builder = NifBuilder::new();
    let base = builder.intern("textures\\legacy.dds");
    let normal = builder.intern("textures\\legacy_normal.dds");
    let body = source_texture_body(&mut builder, base);
    let base_texture = builder.add("NiSourceTexture", body);
    let body = source_texture_body(&mut builder, normal);
    let normal_texture = builder.add("NiSourceTexture", body);
    let body = texturing_property_body(&mut builder, Some(base_texture), Some(normal_texture));
    let texturing = builder.add("NiTexturingProperty", body);
    let body = material_property_body(&mut builder, 0.5);
    let material = builder.add("NiMaterialProperty", body);

    let shape = add_shape(
        &mut builder,
        None,
        &TestTransform::default(),
        &triangle_fixture(),
        &[texturing, material],
    );

    let file = parse_scene(builder, &[shape]);
    let material = material_for(&file, shape);

    assert_eq!(
        material.base_texture.as_deref(),
        Some("textures\\legacy.dds")
    );
    assert_eq!(
        material.normal_texture.as_deref(),
        Some("textures\\legacy_normal.dds")
    );
    assert_close(material.alpha, 0.5);
    assert_close(material.glossiness, 8.0);
    assert_close(material.emissive_multiplier, 2.0);
    assert_close(material.specular_color.x, 0.5);
    assert_close(material.emissive_color.z, 0.3);
}

#[test]
fn shares_mesh_and_material_ids() {
    let mut builder = NifBuilder::new();
    let body = material_property_body(&mut builder, 1.0);
    let material = builder.add("NiMaterialProperty", body);
    let data = add_shape_data(&mut builder, &triangle_fixture());
    let first = add_shape_using_data(&mut builder, None, &TestTransform::default(), data, &[]);
    let second = add_shape_using_data(&mut builder, None, &TestTransform::default(), data, &[]);
    let root = add_node(&mut builder, &[first, second], &[material]);

    let file = parse_scene(builder, &[root]);
    let scene = file.scene();
    let first = &scene.shapes[&BlockId::from_raw(first)];
    let second = &scene.shapes[&BlockId::from_raw(second)];

    assert_eq!(first.mesh, second.mesh);
    assert_eq!(first.material, second.material);
    assert_eq!(scene.meshes.len(), 1);
    assert_eq!(scene.materials.len(), 1);
}

fn assert_close(left: f32, right: f32) {
    assert!(
        (left - right).abs() < 0.000_1,
        "expected {left} to equal {right}"
    );
}

fn parse_scene(builder: NifBuilder, roots: &[u32]) -> NifFile {
    NifFile::parse(builder.build(roots)).expect("scene should parse")
}

fn mesh_for(file: &NifFile, shape: u32) -> &NifMesh {
    let scene = file.scene();
    let mesh = scene.shapes[&BlockId::from_raw(shape)]
        .mesh
        .expect("shape should have geometry");

    &scene.meshes[&mesh]
}

fn material_for(file: &NifFile, shape: u32) -> &NifMaterial {
    let scene = file.scene();
    let material = scene.shapes[&BlockId::from_raw(shape)]
        .material
        .expect("shape should have a material");

    &scene.materials[&material]
}

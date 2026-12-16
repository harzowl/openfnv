use super::*;

#[test]
fn world_material_uses_its_centroid_vertex_shader() {
    let ShaderRef::Handle(handle) = WorldMaterial::vertex_shader() else {
        panic!("world material must use its own vertex shader");
    };
    assert_eq!(handle.id(), WORLD_MATERIAL_SHADER_HANDLE.id());

    let source = include_str!("../../world.wesl");
    assert!(source.contains("struct WorldVertexOutput"));
    assert!(
        source
            .matches("@interpolate(perspective, centroid)")
            .count()
            >= 4
    );
    assert!(source.contains("@interpolate(flat) instance_index"));
}

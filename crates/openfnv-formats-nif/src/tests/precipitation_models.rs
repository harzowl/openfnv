//! High-level synthetic precipitation models for parser tests.

use super::precipitation_fixture::{
    IDENTITY_ROTATION, RateSpec, TestModel, add_box_emitter, add_controller, add_cylinder_emitter,
    add_mesh_emitter, add_mesh_update, add_node, add_rotation, add_shape, add_sphere_emitter,
    add_system, add_texture, add_triangle_geometry, av_prefix, finish_with_root,
};

/// Billboard wrapper applied around a generated system.
pub(super) struct BillboardWrap {
    /// Serialized billboard mode.
    pub(super) mode: u16,

    /// Billboard node translation.
    pub(super) translation: [f32; 3],

    /// Billboard node rotation.
    pub(super) rotation: [[f32; 3]; 3],
}

/// Options for a synthetic box precipitation model.
pub(super) struct BoxOptions<'a> {
    /// Texture path stored on the no-lighting property.
    pub(super) texture: &'a str,

    /// Emitter node translation.
    pub(super) emitter_translation: [f32; 3],

    /// Box width, height and depth.
    pub(super) dimensions: [f32; 3],

    /// Particle lifetime.
    pub(super) life_span: f32,

    /// Birth-rate interpolator choice.
    pub(super) birth_rate: RateSpec,

    /// Whether the particle system resets its world transform.
    pub(super) world_space: bool,

    /// Optional rotation modifier speed.
    pub(super) rotation_speed: Option<f32>,

    /// Optional billboard parent wrapper.
    pub(super) billboard: Option<BillboardWrap>,
}

/// Builds a synthetic box precipitation model.
pub(super) fn box_model(options: BoxOptions<'_>) -> Vec<u8> {
    let mut model = TestModel::new();
    let name = model.string("NiPSysBoxEmitter:0");
    let texture = add_texture(&mut model, options.texture);
    let emitter_node = add_box_node(&mut model, options.emitter_translation);
    let controller = add_controller(&mut model, name, options.birth_rate);
    let emitter = add_box_emitter(
        &mut model,
        name,
        emitter_node,
        options.dimensions,
        options.life_span,
    );
    let mut modifiers = vec![emitter];

    if let Some(speed) = options.rotation_speed {
        modifiers.push(add_rotation(&mut model, name, speed));
    }

    let system = add_system(
        &mut model,
        "NiParticleSystem",
        controller,
        texture,
        options.world_space,
        &modifiers,
    );
    let children = box_children(&mut model, options.billboard, system, emitter_node);

    finish_with_root(&mut model, &children)
}

/// Adds a leaf emitter node used by box fixtures.
fn add_box_node(model: &mut TestModel, translation: [f32; 3]) -> u32 {
    let prefix = av_prefix(u32::MAX, &[], translation, IDENTITY_ROTATION, 1.0);

    add_node(model, "NiNode", prefix, &[], None)
}

/// Builds the root child list, wrapping the system in a billboard node when asked.
fn box_children(
    model: &mut TestModel,
    billboard: Option<BillboardWrap>,
    system: u32,
    emitter_node: u32,
) -> Vec<u32> {
    let Some(wrap) = billboard else {
        return vec![emitter_node, system];
    };
    let prefix = av_prefix(u32::MAX, &[], wrap.translation, wrap.rotation, 1.0);
    let node = add_node(
        model,
        "NiBillboardNode",
        prefix,
        &[system, emitter_node],
        Some(wrap.mode),
    );

    vec![node]
}

/// Shape parameters for a synthetic radial emitter model.
pub(super) enum RadialShape {
    /// Sphere radius.
    Sphere {
        /// Sphere radius.
        radius: f32,
    },

    /// Cylinder radius and height.
    Cylinder {
        /// Cylinder radius.
        radius: f32,

        /// Cylinder height.
        height: f32,
    },
}

/// Builds a synthetic sphere or cylinder precipitation model.
pub(super) fn radial_model(shape: RadialShape) -> Vec<u8> {
    let mut model = TestModel::new();
    let name = model.string("NiPSysSphereEmitter:0");
    let texture = add_texture(&mut model, "textures\\precip\\rain.dds");
    let prefix = av_prefix(u32::MAX, &[], [0.0; 3], IDENTITY_ROTATION, 1.0);
    let object = add_node(&mut model, "NiNode", prefix, &[], None);
    let rate = RateSpec::Constant { value: 10.0 };
    let controller = add_controller(&mut model, name, rate);
    let emitter = match shape {
        RadialShape::Sphere { radius } => add_sphere_emitter(&mut model, name, object, radius, 1.0),
        RadialShape::Cylinder { radius, height } => {
            add_cylinder_emitter(&mut model, name, object, radius, height, 1.0)
        }
    };
    let system = add_system(
        &mut model,
        "NiParticleSystem",
        controller,
        texture,
        false,
        &[emitter],
    );

    finish_with_root(&mut model, &[object, system])
}

/// Builds a synthetic mesh precipitation model with or without a strip shape.
pub(super) fn mesh_model(strips: bool) -> Vec<u8> {
    let mut model = TestModel::new();
    let name = model.string("NiPSysMeshEmitter:0");
    let update_name = model.string("NiPSysMeshUpdateModifier:0");
    let texture = add_texture(&mut model, "textures\\precip\\snow.dds");
    let geometry = add_triangle_geometry(&mut model);
    let shape_type = if strips { "NiTriStrips" } else { "NiTriShape" };
    let shape = add_shape(&mut model, shape_type, geometry);
    let controller = add_controller(&mut model, name, RateSpec::Constant { value: 5.0 });
    let update = add_mesh_update(&mut model, update_name, shape);
    let emitter = add_mesh_emitter(&mut model, name, shape);
    let system = add_system(
        &mut model,
        "NiMeshParticleSystem",
        controller,
        texture,
        false,
        &[update, emitter],
    );

    finish_with_root(&mut model, &[shape, system])
}

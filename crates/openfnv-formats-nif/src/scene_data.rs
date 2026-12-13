//! Flattened renderable scene data.

use crate::geometry::GeometryData;
use crate::materials::{MaterialProperty, Shader, TextureSet};
use crate::prelude::*;
use crate::properties::{Alpha, Property, Shade, Specular, Stencil, ZBuffer};
use crate::scene::is_node;
use crate::shape::is_shape;

/// The maximum node nesting a scene build follows.
const MAX_DEPTH: usize = 64;

/// A renderable mesh in world space.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    /// Shape name from the string table.
    pub name: Option<String>,

    /// World transform, row-major.
    pub world: [[f32; 4]; 4],

    /// Geometry data.
    pub geometry: GeometryData,

    /// Resolved material state.
    pub material: Material,
}

/// Resolved material state for one mesh.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Material {
    /// Bethesda shader.
    pub shader: Option<Shader>,

    /// Texture paths from the shader's texture set.
    pub textures: Option<TextureSet>,

    /// Material colours and gloss.
    pub material: Option<MaterialProperty>,

    /// Alpha state.
    pub alpha: Option<Alpha>,

    /// Stencil state.
    pub stencil: Option<Stencil>,

    /// Depth state.
    pub zbuffer: Option<ZBuffer>,

    /// Shading state.
    pub shade: Option<Shade>,

    /// Specular state.
    pub specular: Option<Specular>,
}

/// A flattened NIF scene.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    /// Meshes in traversal order.
    pub meshes: Vec<Mesh>,
}

impl Nif {
    /// Builds a flattened scene from the footer roots.
    pub fn build_scene(&self) -> Result<Scene> {
        let mut scene = Scene::default();

        for root in self.roots() {
            self.visit(
                *root as u32,
                identity(),
                &Material::default(),
                &mut scene,
                0,
            )?;
        }

        Ok(scene)
    }

    /// Visits one block and its children.
    fn visit(
        &self,
        index: u32,
        parent: [[f32; 4]; 4],
        inherited: &Material,
        scene: &mut Scene,
        depth: usize,
    ) -> Result<()> {
        if depth > MAX_DEPTH {
            return Err(NifError::SceneTooDeep { depth });
        }

        let block = *self
            .blocks()
            .get(index as usize)
            .ok_or(NifError::InvalidReference { index })?;
        let Some(type_name) = self.block_type(block) else {
            return Ok(());
        };

        if is_node(type_name) {
            let Some(node) = self.parse_node(block)? else {
                return Ok(());
            };
            let world = multiply(parent, object_matrix(&node.object));
            let mut material = inherited.clone();
            self.apply_properties(&node.object.properties, &mut material)?;

            for child in node.children {
                self.visit(child, world, &material, scene, depth + 1)?;
            }
        } else if is_shape(type_name) {
            let Some(shape) = self.parse_shape(block)? else {
                return Ok(());
            };
            let world = multiply(parent, object_matrix(&shape.object));
            let mut material = inherited.clone();
            self.apply_properties(&shape.object.properties, &mut material)?;

            let Some(data) = shape.data else {
                return Ok(());
            };
            let data_block = *self
                .blocks()
                .get(data as usize)
                .ok_or(NifError::InvalidReference { index: data })?;
            let Some(geometry) = self.parse_geometry_data(data_block)? else {
                return Ok(());
            };
            scene.meshes.push(Mesh {
                name: shape.object.name,
                world,
                geometry,
                material,
            });
        }

        Ok(())
    }

    /// Applies a property list to a material.
    fn apply_properties(&self, properties: &[u32], material: &mut Material) -> Result<()> {
        for index in properties {
            let block = *self
                .blocks()
                .get(*index as usize)
                .ok_or(NifError::InvalidReference { index: *index })?;

            if let Some(shader) = self.parse_shader(block)? {
                material.textures = match shader.texture_set {
                    Some(texture_set) => {
                        let texture_block = *self
                            .blocks()
                            .get(texture_set as usize)
                            .ok_or(NifError::InvalidReference { index: texture_set })?;

                        self.parse_texture_set(texture_block)?
                    }
                    None => None,
                };
                material.shader = Some(shader);
            }

            if let Some(value) = self.parse_material_property(block)? {
                material.material = Some(value);
            }

            if let Some(property) = self.parse_property(block)? {
                apply_property(material, property);
            }
        }

        Ok(())
    }
}

/// Applies one state property.
fn apply_property(material: &mut Material, property: Property) {
    match property {
        Property::Alpha { alpha } => material.alpha = Some(alpha),
        Property::Stencil { stencil } => material.stencil = Some(stencil),
        Property::ZBuffer { zbuffer } => material.zbuffer = Some(zbuffer),
        Property::Shade { shade } => material.shade = Some(shade),
        Property::Specular { specular } => material.specular = Some(specular),
    }
}

/// Returns an identity matrix.
const fn identity() -> [[f32; 4]; 4] {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// Builds the object's translation-rotation-scale matrix in column form.
///
/// The file stores rotation rows for row-vector multiplication; the transpose
/// makes the matrix usable as `matrix * point`.
fn object_matrix(object: &Object) -> [[f32; 4]; 4] {
    let scale = object.scale;
    let rotation = object.rotation;
    let translation = object.translation;

    [
        [
            rotation[0][0] * scale,
            rotation[1][0] * scale,
            rotation[2][0] * scale,
            translation[0],
        ],
        [
            rotation[0][1] * scale,
            rotation[1][1] * scale,
            rotation[2][1] * scale,
            translation[1],
        ],
        [
            rotation[0][2] * scale,
            rotation[1][2] * scale,
            rotation[2][2] * scale,
            translation[2],
        ],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// Multiplies two row-major matrices.
fn multiply(left: [[f32; 4]; 4], right: [[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0f32; 4]; 4];

    for (row, values) in out.iter_mut().enumerate() {
        for (column, value) in values.iter_mut().enumerate() {
            for index in 0..4 {
                *value += left[row][index] * right[index][column];
            }
        }
    }

    out
}

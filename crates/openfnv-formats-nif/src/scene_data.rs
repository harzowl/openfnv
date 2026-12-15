//! Flattened renderable scene data.

use std::collections::HashMap;

use crate::geometry::GeometryData;
use crate::materials::{MaterialProperty, Shader, TextureSet};
use crate::prelude::*;
use crate::properties::{Alpha, Property, Shade, Specular, Stencil, ZBuffer};
use crate::scene::is_node;
use crate::shape::is_shape;
use crate::texturing::{NoLightingProperty, TexturingProperty};

/// The maximum node nesting a scene build follows.
const MAX_DEPTH: usize = 64;

/// A renderable mesh in world space.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    /// Shape name from the string table.
    pub name: Option<String>,

    /// World transform, row-major.
    pub world: [[f32; 4]; 4],

    /// Geometry parsed from the scene graph.
    pub geometry: GeometryData,

    /// Resolved material state.
    pub material: Material,
}

/// Resolved material state for one mesh.
///
/// Properties are inherited from the parent node and overridden by the last
/// property of each kind seen on the object.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Material {
    /// Bethesda shader, present only for `BSShaderPPLightingProperty`.
    pub shader: Option<Shader>,

    /// Texture paths from the shader's texture set.
    pub textures: Option<TextureSet>,

    /// Colours and gloss from `NiMaterialProperty`.
    pub material: Option<MaterialProperty>,

    /// Alpha state from `NiAlphaProperty`, when present.
    pub alpha: Option<Alpha>,

    /// Stencil state from `NiStencilProperty`, when present.
    pub stencil: Option<Stencil>,

    /// Depth state from `NiZBufferProperty`, when present.
    pub zbuffer: Option<ZBuffer>,

    /// Shading state from `NiShadeProperty`, when present.
    pub shade: Option<Shade>,

    /// Specular state from `NiSpecularProperty`, when present.
    pub specular: Option<Specular>,

    /// Sky shader property for atmosphere, cloud and star models.
    pub sky: Option<crate::sky::SkyShader>,

    /// Legacy no-lighting shader property, when present.
    pub no_lighting: Option<NoLightingProperty>,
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
        self.visit_roots(&mut scene, None)?;

        Ok(scene)
    }

    /// Returns every node and shape world matrix from the footer roots.
    ///
    /// Collision bodies use the target object's matrix, so this shares the
    /// render scene's transform rules, including the root fade-node exception.
    pub fn object_world_matrices(&self) -> Result<HashMap<u32, [[f32; 4]; 4]>> {
        let mut matrices = HashMap::new();
        let mut scene = Scene::default();
        self.visit_roots(&mut scene, Some(&mut matrices))?;

        Ok(matrices)
    }

    /// Visits every footer root.
    fn visit_roots(
        &self,
        scene: &mut Scene,
        mut matrices: Option<&mut HashMap<u32, [[f32; 4]; 4]>>,
    ) -> Result<()> {
        for root in self.roots() {
            self.visit(
                *root as u32,
                identity(),
                &Material::default(),
                scene,
                0,
                matrices.as_deref_mut(),
            )?;
        }

        Ok(())
    }

    /// Resolves the object's properties on top of the inherited material.
    fn record_object(
        &self,
        index: u32,
        world: [[f32; 4]; 4],
        object: &Object,
        inherited: &Material,
        matrices: &mut Option<&mut HashMap<u32, [[f32; 4]; 4]>>,
    ) -> Result<Material> {
        if let Some(map) = matrices.as_deref_mut() {
            map.insert(index, world);
        }

        let mut material = inherited.clone();
        self.apply_properties(&object.properties, &mut material)?;

        Ok(material)
    }

    /// Visits one block and its children.
    fn visit(
        &self,
        index: u32,
        parent: [[f32; 4]; 4],
        inherited: &Material,
        scene: &mut Scene,
        depth: usize,
        mut matrices: Option<&mut HashMap<u32, [[f32; 4]; 4]>>,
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
            let world = multiply(parent, node_matrix(type_name, depth, &node.object));
            let material =
                self.record_object(index, world, &node.object, inherited, &mut matrices)?;

            for child in node.children {
                self.visit(
                    child,
                    world,
                    &material,
                    scene,
                    depth + 1,
                    matrices.as_deref_mut(),
                )?;
            }
        } else if is_shape(type_name) {
            let Some(shape) = self.parse_shape(block)? else {
                return Ok(());
            };

            if is_editor_marker(shape.object.name.as_deref()) {
                return Ok(());
            }

            let world = multiply(parent, object_matrix(&shape.object));
            let material =
                self.record_object(index, world, &shape.object, inherited, &mut matrices)?;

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
    pub(crate) fn apply_properties(
        &self,
        properties: &[u32],
        material: &mut Material,
    ) -> Result<()> {
        let mut legacy = None;

        for index in properties {
            let block = *self
                .blocks()
                .get(*index as usize)
                .ok_or(NifError::InvalidReference { index: *index })?;

            if let Some(shader) = self.parse_shader(block)? {
                material.textures = self.shader_textures(&shader)?;
                material.shader = Some(shader);
            }

            if let Some(value) = self.parse_no_lighting_property(block)? {
                if let Some(texture) = &value.texture {
                    material.textures = Some(TextureSet {
                        paths: vec![texture.clone()],
                    });
                }

                material.no_lighting = Some(value);
            }

            if let Some(value) = self.parse_texturing_property(block)? {
                legacy = Some(value);
            }

            if let Some(value) = self.parse_material_property(block)? {
                material.material = Some(value);
            }

            if let Some(value) = self.parse_sky_shader(block)? {
                material.sky = Some(value);
            }

            if let Some(property) = self.parse_property(block)? {
                apply_property(material, property);
            }
        }

        if let Some(legacy) = legacy {
            apply_legacy_textures(material, legacy);
        }

        Ok(())
    }

    /// Resolves the texture set referenced by a lighting shader.
    fn shader_textures(&self, shader: &Shader) -> Result<Option<TextureSet>> {
        let Some(texture_set) = shader.texture_set else {
            return Ok(None);
        };
        let texture_block = *self
            .blocks()
            .get(texture_set as usize)
            .ok_or(NifError::InvalidReference { index: texture_set })?;

        self.parse_texture_set(texture_block)
    }
}

/// Uses legacy texturing when no shader texture supplied a base or normal map.
fn apply_legacy_textures(material: &mut Material, legacy: TexturingProperty) {
    let has_shader_texture = material
        .textures
        .as_ref()
        .is_some_and(|set| set.paths.iter().take(2).any(|path| !path.is_empty()));

    if !has_shader_texture {
        material.textures = Some(legacy.into_texture_set());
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

/// Identity used when a scene node has no transform.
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
/// The file stores the rotation as three matrix rows that multiply a column
/// vector. Keeping each row in place matches the engine; transposing turns
/// ceiling-fan blades vertical and rotates room tiles.
fn object_matrix(object: &Object) -> [[f32; 4]; 4] {
    let scale = object.scale;
    let rotation = object.rotation;
    let translation = object.translation;

    [
        [
            rotation[0][0] * scale,
            rotation[0][1] * scale,
            rotation[0][2] * scale,
            translation[0],
        ],
        [
            rotation[1][0] * scale,
            rotation[1][1] * scale,
            rotation[1][2] * scale,
            translation[1],
        ],
        [
            rotation[2][0] * scale,
            rotation[2][1] * scale,
            rotation[2][2] * scale,
            translation[2],
        ],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// Builds the object's translation and scale matrix without rotation.
fn object_translation_scale(object: &Object) -> [[f32; 4]; 4] {
    let scale = object.scale;
    let translation = object.translation;

    [
        [scale, 0.0, 0.0, translation[0]],
        [0.0, scale, 0.0, translation[1]],
        [0.0, 0.0, scale, translation[2]],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// Returns whether a shape is an editor-only marker.
///
/// Ambient effect NIFs carry a box named `EditorMarker` next to the visible
/// card. The game hides it; drawing it leaves a large white frame.
fn is_editor_marker(name: Option<&str>) -> bool {
    name.is_some_and(|name| {
        let stem = name.split(':').next().unwrap_or(name);

        stem.to_ascii_lowercase().starts_with("editormarker")
    })
}

/// Builds a node's local matrix.
///
/// A root `BSFadeNode` rotation is a bounding and coordinate marker, not a
/// render transform. Applying it turns whole room tiles; keep its translation
/// and scale instead.
fn node_matrix(type_name: &str, depth: usize, object: &Object) -> [[f32; 4]; 4] {
    if depth == 0 && type_name == "BSFadeNode" {
        object_translation_scale(object)
    } else {
        object_matrix(object)
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn object() -> Object {
        Object {
            name: None,
            extra_data: Vec::new(),
            controller: None,
            flags: 0,
            translation: [1.0, 2.0, 3.0],
            rotation: [[0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
            scale: 2.0,
            properties: Vec::new(),
            collision: None,
        }
    }

    #[test]
    fn recognizes_editor_markers() {
        assert!(is_editor_marker(Some("EditorMarker:0")));
        assert!(is_editor_marker(Some("EditorMarker")));
        assert!(!is_editor_marker(Some("FXGlowSimpFillRnd02:1")));
        assert!(!is_editor_marker(None));
    }

    #[test]
    fn root_fade_node_ignores_rotation() {
        let matrix = node_matrix("BSFadeNode", 0, &object());

        assert_eq!(matrix[0], [2.0, 0.0, 0.0, 1.0]);
        assert_eq!(matrix[1], [0.0, 2.0, 0.0, 2.0]);
        assert_eq!(matrix[2], [0.0, 0.0, 2.0, 3.0]);
    }

    #[test]
    fn child_fade_node_keeps_rotation() {
        let matrix = node_matrix("BSFadeNode", 1, &object());

        assert_eq!(matrix[0], [0.0, 2.0, 0.0, 1.0]);
        assert_eq!(matrix[1], [-2.0, 0.0, 0.0, 2.0]);
    }
}

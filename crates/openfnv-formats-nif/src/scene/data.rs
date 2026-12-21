//! Flattened renderable scene data.

use std::collections::HashMap;

use crate::materials::properties::{Alpha, Property, Shade, Specular, Stencil, ZBuffer};
use crate::materials::texturing::{NoLightingProperty, TexturingProperty};
use crate::materials::{MaterialProperty, Shader, TextureSet};
use crate::prelude::*;
use crate::scene::Node;
use crate::scene::geometry::GeometryData;
use crate::scene::shape::Segment;

/// The maximum node nesting a scene build follows.
pub(crate) const MAX_DEPTH: usize = 64;

/// A renderable mesh in world space.
#[derive(Debug, Clone, PartialEq)]
pub struct Mesh {
    /// Shape name from the string table.
    pub name: Option<String>,

    /// World transform, row-major.
    pub world: TransformMatrix,

    /// Geometry parsed from the scene graph.
    pub geometry: GeometryData,

    /// Resolved material state.
    pub material: Material,

    /// Segment table for a `BSSegmentedTriShape`; empty for other shapes.
    pub segments: Vec<Segment>,

    /// Skeleton weights and inverse bind transforms for a skinned shape.
    pub skin: Option<crate::scene::skin::MeshSkin>,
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
    pub sky: Option<crate::materials::sky::SkyShader>,

    /// Legacy no-lighting shader property, when present.
    pub no_lighting: Option<NoLightingProperty>,
}

/// A flattened NIF scene.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    /// Meshes in traversal order.
    pub meshes: Vec<Mesh>,
}

/// Block index and known kind of one validated scene block.
pub(crate) struct CheckedBlock {
    /// Block located at the requested index in the NIF block table.
    pub(crate) block: Block,

    /// Canonical kind resolved from the block's type name.
    pub(crate) kind: BlockKind,
}

/// Scene node plus the known kind of the block it was parsed from.
pub(crate) struct CheckedNode {
    /// Canonical kind resolved from the node block's type name.
    pub(crate) kind: BlockKind,

    /// Decoded node fields parsed from the block at the checked index.
    pub(crate) node: Node,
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
    pub fn object_world_matrices(&self) -> Result<HashMap<u32, TransformMatrix>> {
        let mut matrices = HashMap::new();
        let mut scene = Scene::default();
        self.visit_roots(&mut scene, Some(&mut matrices))?;

        Ok(matrices)
    }

    /// Visits every footer root.
    fn visit_roots(
        &self,
        scene: &mut Scene,
        mut matrices: Option<&mut HashMap<u32, TransformMatrix>>,
    ) -> Result<()> {
        for root in self.roots() {
            self.visit(
                *root as u32,
                TransformMatrix::IDENTITY,
                &Material::default(),
                scene,
                0,
                matrices.as_deref_mut(),
            )?;
        }

        Ok(())
    }

    /// Validates one block index and returns its block and known kind.
    pub(crate) fn checked_block(&self, index: u32, depth: usize) -> Result<Option<CheckedBlock>> {
        if depth > MAX_DEPTH {
            return Err(NifError::SceneTooDeep { depth });
        }

        let block = *self
            .blocks()
            .get(index as usize)
            .ok_or(NifError::InvalidReference { index })?;

        Ok(self
            .block_kind(block)
            .map(|kind| CheckedBlock { block, kind }))
    }

    /// Returns one parsed scene node with its known kind.
    pub(crate) fn checked_node(&self, index: u32, depth: usize) -> Result<Option<CheckedNode>> {
        let Some(checked) = self.checked_block(index, depth)? else {
            return Ok(None);
        };
        let Some(node) = self.parse_node(checked.block)? else {
            return Ok(None);
        };

        Ok(Some(CheckedNode {
            kind: checked.kind,
            node,
        }))
    }

    /// Resolves the object's properties on top of the inherited material.
    fn record_object(
        &self,
        index: u32,
        world: TransformMatrix,
        object: &Object,
        inherited: &Material,
        matrices: &mut Option<&mut HashMap<u32, TransformMatrix>>,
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
        parent: TransformMatrix,
        inherited: &Material,
        scene: &mut Scene,
        depth: usize,
        mut matrices: Option<&mut HashMap<u32, TransformMatrix>>,
    ) -> Result<()> {
        let Some(checked) = self.checked_block(index, depth)? else {
            return Ok(());
        };
        let block = checked.block;
        let kind = checked.kind;

        if kind.is_node() {
            let Some(node) = self.parse_node(block)? else {
                return Ok(());
            };
            let world = parent.multiply(&node_matrix(kind, depth, &node.object));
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
        } else if kind.is_shape() {
            let Some(shape) = self.parse_shape(block)? else {
                return Ok(());
            };

            if is_editor_marker(shape.object.name.as_deref()) {
                return Ok(());
            }

            let world = parent.multiply(&object_matrix(&shape.object));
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
            let segments = self.segments(block);
            let skin = self.parse_skin(&shape, geometry.positions.len())?;
            scene.meshes.push(Mesh {
                name: shape.object.name,
                world,
                geometry,
                material,
                segments,
                skin,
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

/// Stores one parsed render-state property in the material.
///
/// Each NIF property type maps to its dedicated optional field on `Material`;
/// later properties overwrite earlier ones of the same category.
fn apply_property(material: &mut Material, property: Property) {
    match property {
        Property::Alpha { alpha } => material.alpha = Some(alpha),
        Property::Stencil { stencil } => material.stencil = Some(stencil),
        Property::ZBuffer { zbuffer } => material.zbuffer = Some(zbuffer),
        Property::Shade { shade } => material.shade = Some(shade),
        Property::Specular { specular } => material.specular = Some(specular),
    }
}

/// Builds a column-vector transform matrix from NIF rows, translation and scale.
///
/// The file stores the rotation as three matrix rows that multiply a column
/// vector. Keeping each row in place matches the engine; transposing turns
/// ceiling-fan blades vertical and rotates room tiles.
pub(crate) fn matrix_from_rotation(
    rotation: RotationMatrix,
    translation: Offset,
    scale: f32,
) -> TransformMatrix {
    let row = |values: RotationRow, offset: f32| {
        TransformRow::new(values.x * scale, values.y * scale, values.z * scale, offset)
    };

    TransformMatrix::from_rows(
        row(rotation.first_row, translation.x),
        row(rotation.second_row, translation.y),
        row(rotation.third_row, translation.z),
    )
}

/// Builds the object's translation-rotation-scale matrix in column form.
fn object_matrix(object: &Object) -> TransformMatrix {
    matrix_from_rotation(object.rotation, object.translation, object.scale)
}

/// Builds the object's translation and scale matrix without rotation.
fn object_translation_scale(object: &Object) -> TransformMatrix {
    let scale = object.scale;

    TransformMatrix::from_rows(
        TransformRow::x_row(scale, object.translation.x),
        TransformRow::y_row(scale, object.translation.y),
        TransformRow::z_row(scale, object.translation.z),
    )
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
pub(crate) fn node_matrix(kind: BlockKind, depth: usize, object: &Object) -> TransformMatrix {
    if depth == 0 && kind.root_ignores_rotation() {
        object_translation_scale(object)
    } else {
        object_matrix(object)
    }
}

#[cfg(test)]
mod tests;

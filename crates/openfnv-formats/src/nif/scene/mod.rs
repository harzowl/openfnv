//! Second pass: validate references, compose transforms, and resolve materials.

pub(crate) mod geometry;
mod material;
mod object;
mod parse;

use std::collections::{BTreeMap, BTreeSet};

use super::block::{BlockType, MaterialKind, StateKind};
use super::error::{NifWarning, Result};
use super::header::NifHeader;
use super::math::{Matrix3, Transform};
use super::table::BlockTable;
use super::types::{BlockId, MeshId, NifMesh, NifNode, NifScene, NifShape};
use material::{MaterialResolver, PropertySet};
use parse::{ParsedContents, ParsedNode, ParsedShape};

/// Builds the render scene from the parsed block table.
pub(crate) fn build(header: &NifHeader, table: &BlockTable) -> Result<NifScene> {
    let parsed = ParsedContents::parse(header, table)?;
    let mut warnings = parsed.warnings;
    let mut scene = NifScene::default();
    let meshes = parsed.meshes;

    insert_nodes(&mut scene, &mut warnings, parsed.nodes, table);
    insert_shapes(&mut scene, &mut warnings, parsed.shapes, &meshes, table);
    move_meshes(&mut scene, meshes);
    scene.roots = resolve_roots(table, &mut warnings);

    let mut resolver = MaterialResolver::new(&parsed.materials);
    let mut visited = BTreeSet::new();
    walk_scene(
        &mut scene,
        table,
        &mut resolver,
        &mut warnings,
        &mut visited,
    );
    scene.warnings = warnings;

    Ok(scene)
}

/// Validates and inserts every parsed node.
fn insert_nodes(
    scene: &mut NifScene,
    warnings: &mut Vec<NifWarning>,
    nodes: BTreeMap<BlockId, ParsedNode>,
    table: &BlockTable,
) {
    for (id, node) in nodes {
        let children = resolve_references(table, id, node.children, warnings, is_child);
        let properties = resolve_references(table, id, node.properties, warnings, is_property);

        // Root BSFadeNode rotations are bounding/coordinate markers, not
        // render transforms. Applying them rotates whole room tiles.
        let mut transform = node.transform;

        if table.roots().contains(&id) && table.type_name(id) == Some("BSFadeNode") {
            transform.rotation = Matrix3::IDENTITY;
        }

        scene.nodes.insert(
            id,
            NifNode {
                name: node.name,
                local_transform: transform,
                world_transform: transform,
                children,
                properties,
            },
        );
    }
}

/// Validates and inserts every parsed shape.
fn insert_shapes(
    scene: &mut NifScene,
    warnings: &mut Vec<NifWarning>,
    shapes: BTreeMap<BlockId, ParsedShape>,
    meshes: &BTreeMap<BlockId, NifMesh>,
    table: &BlockTable,
) {
    for (id, shape) in shapes {
        let properties = resolve_references(table, id, shape.properties, warnings, is_property);
        let mesh = resolve_mesh(id, shape.data, meshes, table, warnings);
        let has_vertex_colors = mesh
            .and_then(|mesh| meshes.get(&mesh.block()))
            .is_some_and(|mesh| !mesh.colors.is_empty());

        scene.shapes.insert(
            id,
            NifShape {
                name: shape.name,
                local_transform: shape.transform,
                world_transform: shape.transform,
                mesh,
                material: None,
                properties,
                has_vertex_colors,
                segments: shape.segments,
            },
        );
    }
}

/// Moves parsed geometry into the scene under shared mesh IDs.
fn move_meshes(scene: &mut NifScene, meshes: BTreeMap<BlockId, NifMesh>) {
    for (block, mesh) in meshes {
        scene.meshes.insert(MeshId::new(block), mesh);
    }
}

/// Filters one reference list, warning about every rejected block.
fn resolve_references(
    table: &BlockTable,
    source: BlockId,
    references: Vec<Option<BlockId>>,
    warnings: &mut Vec<NifWarning>,
    keep: fn(BlockType) -> bool,
) -> Vec<BlockId> {
    let offset = table.block_offset(source).unwrap_or(0);
    let mut valid = Vec::new();

    for reference in references.into_iter().flatten() {
        if table.block_type(reference).is_some_and(keep) {
            valid.push(reference);
        } else {
            warnings.push(NifWarning::InvalidReference {
                source,
                reference,
                offset,
            });
        }
    }

    valid
}

/// Returns whether a block can be a scene-graph child.
fn is_child(kind: BlockType) -> bool {
    matches!(kind, BlockType::Node { .. } | BlockType::Shape { .. })
}

/// Returns whether a block can appear in a property list.
fn is_property(kind: BlockType) -> bool {
    matches!(kind, BlockType::Material { .. } | BlockType::State { .. })
}

/// Resolves a shape's data reference to usable geometry.
fn resolve_mesh(
    shape: BlockId,
    data: Option<BlockId>,
    meshes: &BTreeMap<BlockId, NifMesh>,
    table: &BlockTable,
    warnings: &mut Vec<NifWarning>,
) -> Option<MeshId> {
    let offset = table.block_offset(shape).unwrap_or(0);

    let Some(data) = data else {
        warnings.push(NifWarning::MissingShapeData { shape, offset });
        return None;
    };

    let Some(mesh) = meshes.get(&data) else {
        warnings.push(NifWarning::InvalidShapeData {
            shape,
            data,
            offset,
        });
        return None;
    };

    if mesh.positions.is_empty() || mesh.indices.is_empty() {
        warnings.push(NifWarning::EmptyGeometry { shape, data });
        return None;
    }

    Some(MeshId::new(data))
}

/// Keeps footer roots that name a node or shape.
fn resolve_roots(table: &BlockTable, warnings: &mut Vec<NifWarning>) -> Vec<BlockId> {
    let mut roots = Vec::new();

    for reference in table.roots() {
        if matches!(
            table.block_type(*reference),
            Some(BlockType::Node { .. } | BlockType::Shape { .. })
        ) {
            roots.push(*reference);
        } else {
            warnings.push(NifWarning::InvalidRoot {
                reference: *reference,
                offset: 0,
            });
        }
    }

    roots
}

/// Walks every footer root, then any orphan node or shape.
fn walk_scene(
    scene: &mut NifScene,
    table: &BlockTable,
    resolver: &mut MaterialResolver<'_>,
    warnings: &mut Vec<NifWarning>,
    visited: &mut BTreeSet<BlockId>,
) {
    let properties = PropertySet::default();
    let mut context = WalkContext {
        table,
        resolver,
        warnings,
        visited,
    };

    let roots = scene.roots.clone();

    for root in roots {
        context.walk(scene, root, Transform::IDENTITY, &properties);
    }

    context.walk_orphans(scene, &properties);
}

/// Shared traversal state for one scene build.
struct WalkContext<'a, 'b> {
    /// The block table.
    table: &'a BlockTable,

    /// Material resolver.
    resolver: &'a mut MaterialResolver<'b>,

    /// Accumulated warnings.
    warnings: &'a mut Vec<NifWarning>,

    /// Blocks already visited to stop cycles and shared references.
    visited: &'a mut BTreeSet<BlockId>,
}

impl WalkContext<'_, '_> {
    /// Walks nodes and shapes that the footer does not reach.
    fn walk_orphans(&mut self, scene: &mut NifScene, properties: &PropertySet) {
        let orphans: Vec<BlockId> = scene
            .nodes
            .keys()
            .chain(scene.shapes.keys())
            .copied()
            .filter(|id| !self.visited.contains(id))
            .collect();

        for block in orphans {
            self.walk(scene, block, Transform::IDENTITY, properties);
        }
    }

    /// Walks one node or shape.
    fn walk(
        &mut self,
        scene: &mut NifScene,
        block: BlockId,
        parent_world: Transform,
        parent_properties: &PropertySet,
    ) {
        if !self.visited.insert(block) {
            return;
        }

        if scene.nodes.contains_key(&block) {
            self.walk_node(scene, block, parent_world, parent_properties);
        } else if scene.shapes.contains_key(&block) {
            self.walk_shape(scene, block, parent_world, parent_properties);
        }
    }

    /// Applies a node's transform and descends into its children.
    fn walk_node(
        &mut self,
        scene: &mut NifScene,
        block: BlockId,
        parent_world: Transform,
        parent_properties: &PropertySet,
    ) {
        let Some(node) = scene.nodes.get(&block) else {
            return;
        };
        let local = node.local_transform;
        let children = node.children.clone();
        let node_properties = node.properties.clone();
        let world = Transform::compose(parent_world, local);

        if let Some(node) = scene.nodes.get_mut(&block) {
            node.world_transform = world;
        }

        let mut properties = parent_properties.clone();
        apply_properties(
            &node_properties,
            &mut properties,
            self.table,
            block,
            self.warnings,
        );

        for child in children {
            self.walk(scene, child, world, &properties);
        }
    }

    /// Applies a shape's transform and resolves its material.
    fn walk_shape(
        &mut self,
        scene: &mut NifScene,
        block: BlockId,
        parent_world: Transform,
        parent_properties: &PropertySet,
    ) {
        let Some(shape) = scene.shapes.get(&block) else {
            return;
        };
        let local = shape.local_transform;
        let shape_properties = shape.properties.clone();
        let world = Transform::compose(parent_world, local);

        if let Some(shape) = scene.shapes.get_mut(&block) {
            shape.world_transform = world;
        }

        let mut properties = parent_properties.clone();
        apply_properties(
            &shape_properties,
            &mut properties,
            self.table,
            block,
            self.warnings,
        );

        let material = self.resolver.resolve(&properties, scene);

        if let Some(shape) = scene.shapes.get_mut(&block) {
            shape.material = Some(material);
        }
    }
}

/// Folds one object's property list into the inherited set.
fn apply_properties(
    references: &[BlockId],
    set: &mut PropertySet,
    table: &BlockTable,
    source: BlockId,
    warnings: &mut Vec<NifWarning>,
) {
    let offset = table.block_offset(source).unwrap_or(0);

    for reference in references {
        match table.block_type(*reference) {
            Some(BlockType::Material { kind }) => apply_material(*reference, kind, set),
            Some(BlockType::State { kind }) => apply_state(*reference, kind, set),
            _ => warnings.push(NifWarning::InvalidReference {
                source,
                reference: *reference,
                offset,
            }),
        }
    }
}

/// Writes a material property into its inheritance slot.
fn apply_material(block: BlockId, kind: MaterialKind, set: &mut PropertySet) {
    match kind {
        MaterialKind::MaterialProperty => set.material = Some(block),
        MaterialKind::TexturingProperty => set.texturing = Some(block),
        MaterialKind::ShaderPpLighting => set.shader_pp = Some(block),
        MaterialKind::ShaderNoLighting => set.shader_no_lighting = Some(block),
    }
}

/// Writes a state property into its inheritance slot.
fn apply_state(block: BlockId, kind: StateKind, set: &mut PropertySet) {
    match kind {
        StateKind::Alpha => set.alpha = Some(block),
        StateKind::Stencil => set.stencil = Some(block),
        StateKind::Culling => set.culling = Some(block),
        StateKind::Specular => set.specular = Some(block),
        StateKind::Shade => set.shade = Some(block),
        StateKind::ZBuffer => set.zbuffer = Some(block),
        StateKind::Wireframe => set.wireframe = Some(block),
    }
}

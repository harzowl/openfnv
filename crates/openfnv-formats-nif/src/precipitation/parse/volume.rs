//! Emitter volume resolution in particle-system space.

use crate::precipitation::{
    BoxDimensions, CylinderDimensions, MeshEmission, PrecipitationMesh, PrecipitationTransform,
    PrecipitationVolume, Radius,
};
use crate::prelude::*;

use super::modifier::RawShape;
use super::walk::Graph;

/// Scalar volume shape before resolving its system transform.
enum VolumeShape {
    /// Axis-aligned box dimensions.
    Box {
        /// Box dimensions.
        size: BoxDimensions,
    },

    /// Spherical emitter radius.
    Sphere {
        /// Sphere radius.
        radius: Radius,
    },

    /// Cylindrical emitter dimensions.
    Cylinder {
        /// Cylinder dimensions.
        dimensions: CylinderDimensions,
    },
}

/// Decoded volume target before resolving its system transform.
enum VolumeTarget {
    /// Placed shape and referenced emitter object.
    Placed {
        /// Referenced emitter object block.
        object: Option<u32>,

        /// Decoded scalar shape.
        shape: VolumeShape,
    },

    /// Mesh emitter references and surface sampling mode.
    Mesh {
        /// Referenced mesh object blocks.
        mesh_refs: Vec<u32>,

        /// Surface sampling mode serialized on the emitter.
        emission_type: u32,
    },
}

/// Builds box dimensions from the serialized width, height and depth.
fn box_dimensions(width: f32, height: f32, depth: f32) -> BoxDimensions {
    BoxDimensions {
        width,
        height,
        depth,
    }
}

/// Builds cylinder dimensions from the serialized radius and height.
fn cylinder_dimensions(radius: f32, height: f32) -> CylinderDimensions {
    CylinderDimensions { radius, height }
}

/// Converts a serialized emitter volume into its resolution target.
fn volume_target(shape: RawShape) -> VolumeTarget {
    match shape {
        RawShape::Box {
            object,
            width,
            height,
            depth,
        } => VolumeTarget::Placed {
            object,
            shape: VolumeShape::Box {
                size: box_dimensions(width, height, depth),
            },
        },
        RawShape::Sphere { object, radius } => VolumeTarget::Placed {
            object,
            shape: VolumeShape::Sphere {
                radius: Radius::new(radius),
            },
        },
        RawShape::Cylinder {
            object,
            radius,
            height,
        } => VolumeTarget::Placed {
            object,
            shape: VolumeShape::Cylinder {
                dimensions: cylinder_dimensions(radius, height),
            },
        },
        RawShape::Mesh {
            mesh_refs,
            emission_type,
        } => VolumeTarget::Mesh {
            mesh_refs,
            emission_type,
        },
    }
}

/// Resolves one placed volume shape against the system transform.
fn resolve_placed_volume(
    graph: &Graph,
    system_world: PrecipitationTransform,
    object: Option<u32>,
    shape: VolumeShape,
) -> Result<Option<PrecipitationVolume>> {
    let Some(transform) = relative_transform(graph, system_world, object)? else {
        return Ok(None);
    };
    let volume = match shape {
        VolumeShape::Box { size } => PrecipitationVolume::Box { transform, size },
        VolumeShape::Sphere { radius } => PrecipitationVolume::Sphere { transform, radius },
        VolumeShape::Cylinder { dimensions } => PrecipitationVolume::Cylinder {
            transform,
            dimensions,
        },
    };

    Ok(Some(volume))
}

impl PrecipitationVolume {
    /// Resolves the emitter volume's transform relative to particle-system space.
    pub(super) fn resolve(
        nif: &Nif,
        graph: &Graph,
        system_world: PrecipitationTransform,
        shape: RawShape,
    ) -> Result<Option<Self>> {
        match volume_target(shape) {
            VolumeTarget::Placed { object, shape } => {
                resolve_placed_volume(graph, system_world, object, shape)
            }
            VolumeTarget::Mesh {
                mesh_refs,
                emission_type,
            } => resolve_mesh_volume(nif, graph, system_world, &mesh_refs, emission_type),
        }
    }
}

/// Resolves the first mesh emitter object and its geometry.
fn resolve_mesh_volume(
    nif: &Nif,
    graph: &Graph,
    system_world: PrecipitationTransform,
    mesh_refs: &[u32],
    emission_type: u32,
) -> Result<Option<PrecipitationVolume>> {
    let Some(first) = mesh_refs.first() else {
        return Ok(None);
    };
    let Some(transform) = relative_transform(graph, system_world, Some(*first))? else {
        return Ok(None);
    };
    let Some(geometry) = PrecipitationMesh::resolve(nif, *first, false)? else {
        return Ok(None);
    };

    Ok(Some(PrecipitationVolume::Mesh {
        transform,
        mesh: geometry,
        emission: MeshEmission::new(emission_type),
    }))
}

/// Computes `inverse(system_world) * object_world`.
fn relative_transform(
    graph: &Graph,
    system_world: PrecipitationTransform,
    object: Option<u32>,
) -> Result<Option<PrecipitationTransform>> {
    let object_world = match object {
        Some(index) => match graph.worlds.get(&index).copied() {
            Some(world) => world,
            None => return Ok(None),
        },
        None => PrecipitationTransform::IDENTITY,
    };

    Ok(Some(system_world.inverse().then_child(&object_world)))
}

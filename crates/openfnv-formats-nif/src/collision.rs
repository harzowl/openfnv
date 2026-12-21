//! Havok collision blocks linked from scene objects.

use crate::prelude::*;

/// Bit 0 of the collision-object flags; set when the body is active.
const ACTIVE_FLAG: u16 = 0x0001;

/// Maximum wrapper nesting for one shape.
///
/// The reader follows MOPP wrapper references down to this depth. Deeper
/// chains return `None` instead of recursing without bound on malformed input.
const MAX_SHAPE_DEPTH: usize = 8;

/// Bytes in one packed triangle record, including two trailing pad bytes.
const PACKED_TRIANGLE_BYTES: usize = 8;

/// Bytes in the three 16-bit indices of a packed triangle.
const PACKED_INDEX_BYTES: usize = 6;

/// Bytes in one packed sub-shape record after the vertex table.
const PACKED_SUB_SHAPE_BYTES: usize = 12;

/// Bytes in one compressed packed vertex: three IEEE binary16 coordinates.
const PACKED_HALF_VERTEX_BYTES: usize = 6;

/// Bytes in one uncompressed packed vertex: three little-endian floats.
const PACKED_FLOAT_VERTEX_BYTES: usize = 12;

/// Bytes in one `bhkConvexVerticesShape` vertex: four little-endian floats.
const CONVEX_VERTEX_BYTES: usize = 16;

/// Bytes in one `bhkConvexVerticesShape` plane normal: three little-endian
/// floats.
const CONVEX_NORMAL_BYTES: usize = 12;

/// Fields decoded from a `bhkCollisionObject` block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollisionObject {
    /// Target scene object reference.
    pub target: u32,

    /// Raw flags; bit 0 marks an active body.
    pub flags: u16,

    /// Rigid-body reference.
    pub body: u32,
}

/// Local offset stored on a `bhkRigidBodyT`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BodyOffset {
    /// Translation in Havok units.
    pub translation: Offset,

    /// Rotation quaternion in x, y, z, w order.
    pub rotation: Quaternion,
}

/// A `bhkRigidBody` or `bhkRigidBodyT` block.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigidBody {
    /// Block index of the shape; `None` when the reference is null.
    pub shape: Option<u32>,

    /// Offset, only present on `bhkRigidBodyT`.
    pub offset: Option<BodyOffset>,
}

/// A collision shape in its own space.
#[derive(Debug, Clone, PartialEq)]
pub enum CollisionShape {
    /// A convex hull built from stored vertices.
    ConvexHull {
        /// Hull vertices in shape space.
        vertices: Vec<Position>,
    },

    /// An axis-aligned box described by half extents.
    Cuboid {
        /// Half extents along each local axis.
        half_extents: Extents,
    },

    /// A sphere centred on the body origin.
    Sphere {
        /// Radius before body scaling.
        radius: Radius,
    },

    /// A capsule around a line segment.
    Capsule {
        /// First endpoint in shape space.
        first: Position,

        /// Second endpoint in shape space.
        second: Position,

        /// Smaller of the two stored endpoint radii.
        radius: Radius,
    },

    /// A triangle mesh in shape space.
    Trimesh {
        /// Mesh vertices in shape space.
        vertices: Vec<Position>,

        /// Triangle indices.
        triangles: Vec<Triangle>,
    },
}

/// Block references describing one collision object and its rigid body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollisionBlockRefs {
    /// Index of the `bhkCollisionObject` block.
    pub collision_object: u32,

    /// Index of the rigid-body block.
    pub body: u32,

    /// Target scene object, when the reference is not null.
    pub target: Option<u32>,
}

/// One active collision object with its rigid body and shape.
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionBody {
    /// Collision-object, rigid-body and target block references.
    pub blocks: CollisionBlockRefs,

    /// Shape decoded from the body reference.
    pub shape: CollisionShape,

    /// NIF-space transform of the collision object's target node.
    pub transform: TransformMatrix,

    /// Local body offset, only present on `bhkRigidBodyT`.
    pub offset: Option<BodyOffset>,
}

/// Returns the identity transform used when a block has no placement.
///
/// Keeps collision body construction total without storing a fallback matrix
/// in every body record.
const fn identity() -> TransformMatrix {
    TransformMatrix::IDENTITY
}

impl Nif {
    /// Parses a `bhkCollisionObject`; returns `None` for another block type.
    pub fn parse_collision_object(&self, block: Block) -> Result<Option<CollisionObject>> {
        if self.block_kind(block) != Some(BlockKind::CollisionObject) {
            return Ok(None);
        }

        let mut cursor = Cursor::start(self.block_body(block));
        let target = cursor.u32()?;
        let flags = cursor.u16()?;
        let body = cursor.u32()?;

        Ok(Some(CollisionObject {
            target,
            flags,
            body,
        }))
    }

    /// Parses the shape reference of a `bhkRigidBody` or `bhkRigidBodyT`;
    /// only the transformed variant carries the local offset.
    pub fn parse_rigid_body(&self, block: Block) -> Result<Option<RigidBody>> {
        let Some(kind) = self.block_kind(block) else {
            return Ok(None);
        };

        if !matches!(kind, BlockKind::RigidBody | BlockKind::RigidBodyTransformed) {
            return Ok(None);
        }

        let transformed = kind == BlockKind::RigidBodyTransformed;
        let mut cursor = Cursor::start(self.block_body(block));
        let shape = optional_ref(&mut cursor, self)?;
        let offset = if transformed {
            cursor.take(48)?;

            let translation = Offset::new(cursor.f32()?, cursor.f32()?, cursor.f32()?);
            let _translation_w = cursor.f32()?;
            let rotation =
                Quaternion::new(cursor.f32()?, cursor.f32()?, cursor.f32()?, cursor.f32()?);

            Some(BodyOffset {
                translation,
                rotation,
            })
        } else {
            None
        };

        Ok(Some(RigidBody { shape, offset }))
    }

    /// Parses a supported collision shape; unsupported block types and MOPP
    /// chains deeper than 8 wrappers return `None`.
    pub fn parse_collision_shape(&self, block: Block) -> Result<Option<CollisionShape>> {
        self.parse_shape_inner(block, 0)
    }

    /// Parses one shape, following MOPP wrappers.
    fn parse_shape_inner(&self, block: Block, depth: usize) -> Result<Option<CollisionShape>> {
        if depth > MAX_SHAPE_DEPTH {
            return Ok(None);
        }

        let Some(kind) = self.block_kind(block) else {
            return Ok(None);
        };

        match kind {
            BlockKind::ConvexVerticesShape => self.convex_vertices(block).map(Some),
            BlockKind::BoxShape => self.box_shape(block).map(Some),
            BlockKind::SphereShape => self.sphere_shape(block).map(Some),
            BlockKind::CapsuleShape => self.capsule_shape(block).map(Some),
            BlockKind::PackedTriStripsShape => self.packed(block),
            BlockKind::MoppBvTreeShape => {
                let mut cursor = Cursor::start(self.block_body(block));
                let Some(child) = optional_ref(&mut cursor, self)? else {
                    return Ok(None);
                };
                let Some(child) = self.blocks().get(child as usize) else {
                    return Ok(None);
                };

                self.parse_shape_inner(*child, depth + 1)
            }
            _ => Ok(None),
        }
    }

    /// Returns every active collision object with a supported shape.
    ///
    /// Inactive objects and unresolved body or shape links are skipped rather
    /// than failing the whole file.
    pub fn collision_bodies(&self) -> Result<Vec<CollisionBody>> {
        let mut bodies = Vec::new();
        let matrices = self.object_world_matrices()?;

        for (index, block) in self.blocks().iter().enumerate() {
            let Some(object) = self.parse_collision_object(*block)? else {
                continue;
            };

            if object.flags & ACTIVE_FLAG == 0 {
                continue;
            }

            let Some(body_block) = self.blocks().get(object.body as usize) else {
                continue;
            };
            let Some(body) = self.parse_rigid_body(*body_block)? else {
                continue;
            };
            let Some(shape_block) = body
                .shape
                .and_then(|shape| self.blocks().get(shape as usize))
            else {
                continue;
            };
            let Some(shape) = self.parse_collision_shape(*shape_block)? else {
                continue;
            };

            let transform = if object.target == u32::MAX {
                identity()
            } else {
                matrices
                    .get(&object.target)
                    .copied()
                    .unwrap_or_else(identity)
            };

            bodies.push(CollisionBody {
                blocks: CollisionBlockRefs {
                    collision_object: index as u32,
                    body: object.body,
                    target: (object.target != u32::MAX).then_some(object.target),
                },
                shape,
                transform,
                offset: body.offset,
            });
        }

        Ok(bodies)
    }

    /// Reads a shape's surface and shell, then skips its padding.
    fn shape_cursor(&self, block: Block, padding: usize) -> Result<Cursor<'_>> {
        let mut cursor = Cursor::start(self.block_body(block));
        let _surface = cursor.u32()?;
        let _shell = cursor.f32()?;

        cursor.take(padding)?;

        Ok(cursor)
    }

    /// Reads a box shape's half extents.
    fn box_shape(&self, block: Block) -> Result<CollisionShape> {
        let mut cursor = self.shape_cursor(block, 8)?;

        let x = cursor.f32()?;
        let y = cursor.f32()?;
        let z = cursor.f32()?;
        cursor.take(4)?;

        Ok(CollisionShape::Cuboid {
            half_extents: Extents::new(x, y, z),
        })
    }

    /// Reads a sphere's radius.
    fn sphere_shape(&self, block: Block) -> Result<CollisionShape> {
        let mut cursor = Cursor::start(self.block_body(block));
        let _surface = cursor.u32()?;
        let radius = cursor.f32()?;

        Ok(CollisionShape::Sphere {
            radius: Radius::new(radius),
        })
    }

    /// Reads a capsule's endpoints and radius.
    fn capsule_shape(&self, block: Block) -> Result<CollisionShape> {
        let mut cursor = self.shape_cursor(block, 8)?;
        let first = Position::new(cursor.f32()?, cursor.f32()?, cursor.f32()?);
        let first_radius = cursor.f32()?;
        let second = Position::new(cursor.f32()?, cursor.f32()?, cursor.f32()?);
        let second_radius = cursor.f32()?;

        Ok(CollisionShape::Capsule {
            first,
            second,
            radius: Radius::new(first_radius.min(second_radius)),
        })
    }

    /// Reads a packed triangle shape and its data block.
    fn packed(&self, block: Block) -> Result<Option<CollisionShape>> {
        let mut cursor = Cursor::start(self.block_body(block));
        let _user = cursor.u32()?;

        cursor.take(4)?;

        let _radius = cursor.f32()?;

        cursor.take(4)?;

        let scale = cursor.f32()?;

        cursor.take(4 + 8)?;

        let _radius_copy = cursor.f32()?;

        cursor.take(16)?;

        let Some(data) = optional_ref(&mut cursor, self)? else {
            return Ok(None);
        };
        let Some(data) = self.blocks().get(data as usize) else {
            return Ok(None);
        };

        if self.block_kind(*data) != Some(BlockKind::PackedTriStripsData) {
            return Ok(None);
        }

        let mut cursor = Cursor::start(self.block_body(*data));
        let triangle_count = cursor.u32()? as usize;
        cursor.ensure_count(triangle_count, PACKED_TRIANGLE_BYTES)?;

        let mut triangles = Vec::with_capacity(triangle_count);

        for _ in 0..triangle_count {
            let a = u32::from(cursor.u16()?);
            let b = u32::from(cursor.u16()?);
            let c = u32::from(cursor.u16()?);
            cursor.take(PACKED_TRIANGLE_BYTES - PACKED_INDEX_BYTES)?;

            triangles.push(Triangle::new(a, b, c));
        }

        let vertex_count = cursor.u32()? as usize;
        let compressed = cursor.u8()? != 0;
        let vertex_bytes = if compressed {
            PACKED_HALF_VERTEX_BYTES
        } else {
            PACKED_FLOAT_VERTEX_BYTES
        };
        cursor.ensure_count(vertex_count, vertex_bytes)?;

        let mut vertices = Vec::with_capacity(vertex_count);

        for _ in 0..vertex_count {
            let vertex = if compressed {
                Position::new(
                    read_half(&mut cursor)?,
                    read_half(&mut cursor)?,
                    read_half(&mut cursor)?,
                )
            } else {
                Position::new(cursor.f32()?, cursor.f32()?, cursor.f32()?)
            };

            vertices.push(vertex.scaled(scale));
        }

        let sub_shape_count = usize::from(cursor.u16()?);
        let _ = cursor.take_repeated(sub_shape_count, PACKED_SUB_SHAPE_BYTES)?;

        Ok(Some(CollisionShape::Trimesh {
            vertices,
            triangles,
        }))
    }

    /// Reads a `bhkConvexVerticesShape` hull.
    fn convex_vertices(&self, block: Block) -> Result<CollisionShape> {
        // Three world-object property records sit between the shell and the count.
        let mut cursor = self.shape_cursor(block, 24)?;
        let vertex_count = cursor.u32()? as usize;
        cursor.ensure_count(vertex_count, CONVEX_VERTEX_BYTES)?;

        let mut vertices = Vec::with_capacity(vertex_count);

        for _ in 0..vertex_count {
            let x = cursor.f32()?;
            let y = cursor.f32()?;
            let z = cursor.f32()?;
            let _w = cursor.f32()?;

            vertices.push(Position::new(x, y, z));
        }

        let normal_count = cursor.u32()? as usize;
        let _ = cursor.take_repeated(normal_count, CONVEX_NORMAL_BYTES)?;

        Ok(CollisionShape::ConvexHull { vertices })
    }
}

/// Reads one IEEE binary16 value.
fn read_half(cursor: &mut Cursor<'_>) -> Result<f32> {
    let bits = cursor.u16()?;
    let sign = if bits & 0x8000 == 0 { 1.0 } else { -1.0 };
    let exponent = (bits & 0x7c00) >> 10;
    let mantissa = bits & 0x03ff;
    let magnitude = if exponent == 0 {
        f32::from(mantissa) / 16_777_216.0
    } else if exponent == 0x1f {
        if mantissa == 0 {
            f32::INFINITY
        } else {
            f32::NAN
        }
    } else {
        (1.0 + f32::from(mantissa) / 1024.0) * 2.0f32.powi(i32::from(exponent) - 15)
    };

    Ok(sign * magnitude)
}

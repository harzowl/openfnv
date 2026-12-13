//! Havok collision blocks linked from scene objects.

use crate::prelude::*;

/// Active flag in `bhkCollisionObject`.
const ACTIVE_FLAG: u16 = 0x0001;

/// A `bhkCollisionObject` block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CollisionObject {
    /// Target scene object reference.
    pub target: u32,

    /// Collision-object flags.
    pub flags: u16,

    /// Rigid-body reference.
    pub body: u32,
}

/// A `bhkRigidBody` or `bhkRigidBodyT` block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RigidBody {
    /// Shape reference.
    pub shape: Option<u32>,
}

/// A collision shape in its own space.
#[derive(Debug, Clone, PartialEq)]
pub enum CollisionShape {
    /// A convex hull built from stored vertices.
    ConvexHull {
        /// Hull vertices in shape space.
        vertices: Vec<[f32; 3]>,
    },
}

/// One active collision object with its rigid body and shape.
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionBody {
    /// Index of the `bhkCollisionObject` block.
    pub collision_object: u32,

    /// Index of the rigid-body block.
    pub body: u32,

    /// Target scene object, when the reference is not null.
    pub target: Option<u32>,

    /// Parsed shape.
    pub shape: CollisionShape,

    /// NIF-space transform of the collision object's target node.
    pub transform: [[f32; 4]; 4],
}

/// Returns the identity matrix.
const fn identity() -> [[f32; 4]; 4] {
    [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

impl Nif {
    /// Parses a `bhkCollisionObject`.
    pub fn parse_collision_object(&self, block: Block) -> Result<Option<CollisionObject>> {
        if self.block_type(block) != Some("bhkCollisionObject") {
            return Ok(None);
        }

        let mut cursor = Cursor::new(self.block_body(block), 0);
        let target = cursor.u32()?;
        let flags = cursor.u16()?;
        let body = cursor.u32()?;

        Ok(Some(CollisionObject {
            target,
            flags,
            body,
        }))
    }

    /// Parses the shape reference of a `bhkRigidBody` or `bhkRigidBodyT`.
    pub fn parse_rigid_body(&self, block: Block) -> Result<Option<RigidBody>> {
        if !matches!(
            self.block_type(block),
            Some("bhkRigidBody" | "bhkRigidBodyT")
        ) {
            return Ok(None);
        }

        let mut cursor = Cursor::new(self.block_body(block), 0);

        Ok(Some(RigidBody {
            shape: optional_ref(&mut cursor, self)?,
        }))
    }

    /// Parses a supported collision shape.
    pub fn parse_collision_shape(&self, block: Block) -> Result<Option<CollisionShape>> {
        match self.block_type(block) {
            Some("bhkConvexVerticesShape") => self.convex_vertices(block).map(Some),
            _ => Ok(None),
        }
    }

    /// Returns every active collision object with a supported shape.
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
                collision_object: index as u32,
                body: object.body,
                target: (object.target != u32::MAX).then_some(object.target),
                shape,
                transform,
            });
        }

        Ok(bodies)
    }

    /// Reads a `bhkConvexVerticesShape` hull.
    fn convex_vertices(&self, block: Block) -> Result<CollisionShape> {
        let mut cursor = Cursor::new(self.block_body(block), 0);
        let _surface = cursor.u32()?;
        let _shell = cursor.f32()?;

        // Three world-object property records sit between the shell and the count.
        cursor.take(24)?;

        let vertex_count = cursor.u32()? as usize;
        let mut vertices = Vec::with_capacity(vertex_count);

        for _ in 0..vertex_count {
            let x = cursor.f32()?;
            let y = cursor.f32()?;
            let z = cursor.f32()?;
            let _w = cursor.f32()?;

            vertices.push([x, y, z]);
        }

        let normal_count = cursor.u32()? as usize;
        cursor.take(normal_count * 12)?;

        Ok(CollisionShape::ConvexHull { vertices })
    }
}

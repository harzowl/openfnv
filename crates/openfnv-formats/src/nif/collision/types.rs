//! Public collision data extracted from a NIF file.

use super::super::{BlockId, Transform, Vector3};
use super::filter::CollisionFilter;

/// One triangle with named vertex indices.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Triangle {
    /// First vertex index.
    pub a: u32,

    /// Second vertex index.
    pub b: u32,

    /// Third vertex index.
    pub c: u32,
}

/// A collider shape in the same space as its owning body or part.
#[derive(Debug, Clone, PartialEq)]
pub enum CollisionShape {
    /// Triangle soup with vertex positions and triangle indices.
    Trimesh {
        /// Vertex positions in shape space.
        vertices: Vec<Vector3>,

        /// Triangles indexing the vertex list.
        triangles: Vec<Triangle>,
    },

    /// A convex hull built from a point set.
    ConvexHull {
        /// Hull vertices in shape space.
        vertices: Vec<Vector3>,
    },

    /// An axis-aligned box described by half extents.
    Cuboid {
        /// Half extents along each local axis.
        half_extents: Vector3,
    },

    /// A sphere.
    Sphere {
        /// Sphere radius.
        radius: f32,
    },

    /// A capsule built around a line segment.
    Capsule {
        /// First point on the capsule axis.
        first: Vector3,

        /// Second point on the capsule axis.
        second: Vector3,

        /// Capsule radius.
        radius: f32,
    },

    /// A cylinder built around a line segment.
    Cylinder {
        /// First point on the cylinder axis.
        first: Vector3,

        /// Second point on the cylinder axis.
        second: Vector3,

        /// Cylinder radius.
        radius: f32,
    },

    /// Several shapes with transforms relative to the owning body.
    Compound {
        /// Child parts in file order.
        parts: Vec<CollisionPart>,
    },
}

/// One child shape inside a compound.
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionPart {
    /// Transform relative to the owning body's transform.
    pub transform: Transform,

    /// Child geometry in its own space.
    pub shape: CollisionShape,

    /// Havok filter attached to this child.
    pub filter: CollisionFilter,

    /// Havok material attached to this child.
    pub material: u32,
}

/// The motion mode stored on a rigid body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CollisionMotion {
    /// The stored motion value is outside the known set.
    Invalid,

    /// Fully simulated movable body.
    Dynamic,

    /// Simulated with a sphere inertia tensor.
    SphereInertia,

    /// Simulated with a softened sphere inertia tensor.
    SphereStabilized,

    /// Simulated with a box inertia tensor.
    BoxInertia,

    /// Simulated with a softened box inertia tensor.
    BoxStabilized,

    /// Infinite-mass animated body.
    Keyframed,

    /// Static scene body.
    Fixed,

    /// Box inertia tuned for thin boxes.
    ThinBox,

    /// Character-controller motion.
    Character,
}

impl CollisionMotion {
    /// Decodes the one-byte Havok motion value.
    #[must_use]
    pub(crate) const fn from_raw(raw: u8) -> Self {
        match raw {
            0 => Self::Invalid,
            1 => Self::Dynamic,
            2 => Self::SphereInertia,
            3 => Self::SphereStabilized,
            4 => Self::BoxInertia,
            5 => Self::BoxStabilized,
            6 => Self::Keyframed,
            7 => Self::Fixed,
            8 => Self::ThinBox,
            9 => Self::Character,
            _ => Self::Invalid,
        }
    }

    /// Returns whether the body is fixed for the first playable slice.
    #[must_use]
    pub const fn is_static(self) -> bool {
        matches!(self, Self::Keyframed | Self::Fixed)
    }
}

/// One static collision body attached to a scene object.
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionBody {
    /// The `bhkCollisionObject` block.
    pub collision_object: BlockId,

    /// The `bhkRigidBody` or `bhkRigidBodyT` block.
    pub body: BlockId,

    /// The scene object named by the collision object.
    pub target: Option<BlockId>,

    /// Composed node and body transform in NIF space.
    pub transform: Transform,

    /// Body shape, with compound child transforms relative to this body.
    pub shape: CollisionShape,

    /// World-object filter, which is the runtime authority.
    pub filter: CollisionFilter,

    /// Stored motion mode.
    pub motion: CollisionMotion,

    /// Body mass in the file's unit.
    pub mass: f32,

    /// Body friction.
    pub friction: f32,

    /// Body restitution.
    pub restitution: f32,
}

/// Why a collision block was not exported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SkipReason {
    /// The collision object does not have the active bit set.
    Inactive,

    /// The body is a phantom rather than a rigid body.
    Phantom,

    /// The body is not fixed and has non-zero mass.
    Dynamic,

    /// The Havok layer is not a static world layer.
    NonWorldLayer,

    /// The Havok filter disables collision.
    NoCollision,

    /// The block type has no static collision mapping.
    Unsupported,

    /// A shape reference points back into itself.
    Cycle,

    /// A required block or reference is missing.
    MissingReference,

    /// A transform or scale cannot be represented as a uniform transform.
    InvalidTransform,
}

/// A recoverable problem found while building collision data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CollisionWarning {
    /// A collision object was ignored.
    SkippedObject {
        /// The ignored block.
        block: BlockId,

        /// The block class name.
        type_name: String,

        /// Why it was ignored.
        reason: SkipReason,
    },

    /// A body was ignored.
    SkippedBody {
        /// The ignored body block.
        body: BlockId,

        /// Why it was ignored.
        reason: SkipReason,
    },

    /// A shape was ignored.
    SkippedShape {
        /// The ignored shape block.
        shape: BlockId,

        /// The block class name.
        type_name: String,

        /// Why it was ignored.
        reason: SkipReason,
    },

    /// The world-object and rigid-body filter copies disagree.
    FilterMismatch {
        /// The body block.
        body: BlockId,

        /// The world-object filter that was kept.
        world: CollisionFilter,

        /// The filter copied into the rigid-body info.
        copied: CollisionFilter,
    },
}

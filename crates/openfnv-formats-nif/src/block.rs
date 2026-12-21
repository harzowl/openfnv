//! Canonical NIF block-type taxonomy.

use openfnv_formats_nif_derive::BlockType;

/// Every NIF block type the reader knows by name.
///
/// Serialized type names appear only in these attributes; lookup, listing and
/// classification derive from this enum so parsers never branch on raw type
/// strings. Types outside this enum stay unknown through [`Self::from_name`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, BlockType)]
pub enum BlockKind {
    /// Alpha blend and alpha-test state.
    #[block(name = "NiAlphaProperty")]
    AlphaProperty,

    /// Stencil test draw state.
    #[block(name = "NiStencilProperty")]
    StencilProperty,

    /// Depth-test and depth-write state.
    #[block(name = "NiZBufferProperty")]
    ZBufferProperty,

    /// Shading mode state.
    #[block(name = "NiShadeProperty")]
    ShadeProperty,

    /// Specular response enable state.
    #[block(name = "NiSpecularProperty")]
    SpecularProperty,

    /// Bethesda lighting shader property.
    #[block(name = "BSShaderPPLightingProperty")]
    ShaderLightingProperty,

    /// Bethesda unlit shader property.
    #[block(name = "BSShaderNoLightingProperty")]
    ShaderNoLightingProperty,

    /// Texture path list linked from a shader.
    #[block(name = "BSShaderTextureSet")]
    ShaderTextureSet,

    /// Atmosphere, cloud and star sky shader property.
    #[block(name = "SkyShaderProperty")]
    SkyShaderProperty,

    /// Surface colours, glossiness and opacity.
    #[block(name = "NiMaterialProperty")]
    MaterialProperty,

    /// Legacy source-texture reference block.
    #[block(name = "NiSourceTexture")]
    SourceTexture,

    /// Legacy multi-map texturing property.
    #[block(name = "NiTexturingProperty")]
    TexturingProperty,

    /// General scene-graph node.
    #[block(name = "NiNode")]
    Node,

    /// Bethesda fade node whose root rotation is a marker.
    #[block(name = "BSFadeNode")]
    FadeNode,

    /// Bethesda multi-bound scene node.
    #[block(name = "BSMultiBoundNode")]
    MultiBoundNode,

    /// Bethesda ordered scene node.
    #[block(name = "BSOrderedNode")]
    OrderedNode,

    /// Bethesda tree node.
    #[block(name = "BSTreeNode")]
    TreeNode,

    /// Bethesda leaf-animation node.
    #[block(name = "BSLeafAnimNode")]
    LeafAnimNode,

    /// Billboard scene node carrying a billboard mode word.
    #[block(name = "NiBillboardNode")]
    BillboardNode,

    /// Switch scene node.
    #[block(name = "NiSwitchNode")]
    SwitchNode,

    /// Level-of-detail scene node.
    #[block(name = "NiLODNode")]
    LodNode,

    /// Skeleton bounding box extra data.
    #[block(name = "BSBound")]
    Bound,

    /// Triangle-list geometry shape.
    #[block(name = "NiTriShape")]
    TriShape,

    /// Triangle-strip geometry shape.
    #[block(name = "NiTriStrips")]
    TriStrips,

    /// Bethesda segmented triangle shape.
    #[block(name = "BSSegmentedTriShape")]
    SegmentedTriShape,

    /// Triangle-list geometry data.
    #[block(name = "NiTriShapeData")]
    TriShapeData,

    /// Triangle-strip geometry data.
    #[block(name = "NiTriStripsData")]
    TriStripsData,

    /// Bone bindings attached to a shape.
    #[block(name = "NiSkinInstance")]
    SkinInstance,

    /// Bethesda dismemberment skin instance.
    #[block(name = "BSDismemberSkinInstance")]
    DismemberSkinInstance,

    /// Per-bone inverse binds and per-vertex weights.
    #[block(name = "NiSkinData")]
    SkinData,

    /// Extra per-vertex channel data.
    #[block(name = "NiAdditionalGeometryData")]
    AdditionalGeometryData,

    /// Havok collision object linked from a scene object.
    #[block(name = "bhkCollisionObject")]
    CollisionObject,

    /// Havok rigid body referencing a shape.
    #[block(name = "bhkRigidBody")]
    RigidBody,

    /// Havok rigid body with a local body offset.
    #[block(name = "bhkRigidBodyT")]
    RigidBodyTransformed,

    /// Havok convex hull shape.
    #[block(name = "bhkConvexVerticesShape")]
    ConvexVerticesShape,

    /// Havok box shape.
    #[block(name = "bhkBoxShape")]
    BoxShape,

    /// Havok sphere shape.
    #[block(name = "bhkSphereShape")]
    SphereShape,

    /// Havok capsule shape.
    #[block(name = "bhkCapsuleShape")]
    CapsuleShape,

    /// Havok packed triangle-mesh shape.
    #[block(name = "bhkPackedNiTriStripsShape")]
    PackedTriStripsShape,

    /// Havok wrapper around an inner collision shape.
    #[block(name = "bhkMoppBvTreeShape")]
    MoppBvTreeShape,

    /// Packed triangle mesh data referenced by a shape.
    #[block(name = "hkPackedNiTriStripsData")]
    PackedTriStripsData,

    /// General particle system.
    #[block(name = "NiParticleSystem")]
    ParticleSystem,

    /// Mesh-template particle system.
    #[block(name = "NiMeshParticleSystem")]
    MeshParticleSystem,

    /// Particle emitter with a box volume.
    #[block(name = "NiPSysBoxEmitter")]
    BoxEmitter,

    /// Particle emitter with a sphere volume.
    #[block(name = "NiPSysSphereEmitter")]
    SphereEmitter,

    /// Particle emitter with a cylinder volume.
    #[block(name = "NiPSysCylinderEmitter")]
    CylinderEmitter,

    /// Particle emitter sampling referenced meshes.
    #[block(name = "NiPSysMeshEmitter")]
    MeshEmitter,

    /// Particle rotation modifier.
    #[block(name = "NiPSysRotationModifier")]
    RotationModifier,

    /// Particle gravity modifier.
    #[block(name = "NiPSysGravityModifier")]
    GravityModifier,

    /// Particle grow and fade modifier.
    #[block(name = "NiPSysGrowFadeModifier")]
    GrowFadeModifier,

    /// Particle mesh update modifier.
    #[block(name = "NiPSysMeshUpdateModifier")]
    MeshUpdateModifier,

    /// Emitter controller selecting an emitter and birth-rate curve.
    #[block(name = "NiPSysEmitterCtlr")]
    EmitterController,

    /// Interpolator storing a float curve and its data reference.
    #[block(name = "NiFloatInterpolator")]
    FloatInterpolator,

    /// Float key-list data block.
    #[block(name = "NiFloatData")]
    FloatData,
}

impl BlockKind {
    /// Returns whether the block is one of the scene-node families.
    pub(crate) const fn is_node(self) -> bool {
        matches!(
            self,
            Self::Node
                | Self::FadeNode
                | Self::MultiBoundNode
                | Self::OrderedNode
                | Self::TreeNode
                | Self::LeafAnimNode
                | Self::BillboardNode
                | Self::SwitchNode
                | Self::LodNode
        )
    }

    /// Returns whether the block is one of the geometry-shape families.
    pub(crate) const fn is_shape(self) -> bool {
        matches!(
            self,
            Self::TriShape | Self::TriStrips | Self::SegmentedTriShape
        )
    }

    /// Returns whether the block is a supported particle-system root.
    pub(crate) const fn is_particle_system(self) -> bool {
        matches!(self, Self::ParticleSystem | Self::MeshParticleSystem)
    }

    /// Returns `Some(true)` for strip geometry data and `Some(false)` for
    /// triangle-list geometry data; other blocks return `None`.
    pub(crate) const fn geometry_strips(self) -> Option<bool> {
        match self {
            Self::TriShapeData => Some(false),
            Self::TriStripsData => Some(true),
            _ => None,
        }
    }

    /// Returns whether a root matrix must keep translation and scale without
    /// applying the stored rotation.
    pub(crate) const fn root_ignores_rotation(self) -> bool {
        matches!(self, Self::FadeNode)
    }
}

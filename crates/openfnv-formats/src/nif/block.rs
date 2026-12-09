//! Resolved block types and the type-index skip bit.

/// A block class resolved once from the header's type-name table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlockType {
    /// A scene-graph group node.
    Node {
        /// Which node subclass.
        kind: NodeKind,
    },

    /// A renderable geometry node.
    Shape {
        /// Which shape subclass.
        kind: ShapeKind,
    },

    /// Geometry data referenced by a shape.
    ShapeData {
        /// Which data subclass.
        kind: ShapeDataKind,
    },

    /// A material or shader property.
    Material {
        /// Which material subclass.
        kind: MaterialKind,
    },

    /// A texture or texture-set block.
    Texture {
        /// Which texture subclass.
        kind: TextureKind,
    },

    /// A small render-state property.
    State {
        /// Which state subclass.
        kind: StateKind,
    },

    /// A Havok or collision block, kept raw for the collision reader.
    Collision,

    /// Any other block type, skipped by its size.
    Other,
}

impl BlockType {
    /// Resolves a class name from the header table.
    ///
    /// Names outside the render and state sets become [`BlockType::Other`].
    /// Collision names stay distinguishable so the collision parser can find
    /// their raw bodies without a second name table.
    #[must_use]
    pub fn from_name(name: &str) -> Self {
        if is_collision(name) {
            return Self::Collision;
        }

        match name {
            "NiNode" => Self::Node {
                kind: NodeKind::Node,
            },
            "BSFadeNode" => Self::Node {
                kind: NodeKind::FadeNode,
            },
            "BSMultiBoundNode" => Self::Node {
                kind: NodeKind::MultiBoundNode,
            },
            "BSOrderedNode" => Self::Node {
                kind: NodeKind::OrderedNode,
            },
            "BSTreeNode" => Self::Node {
                kind: NodeKind::TreeNode,
            },
            "BSLeafAnimNode" => Self::Node {
                kind: NodeKind::LeafAnimNode,
            },
            "NiBillboardNode" => Self::Node {
                kind: NodeKind::BillboardNode,
            },
            "NiSwitchNode" => Self::Node {
                kind: NodeKind::SwitchNode,
            },
            "NiLODNode" => Self::Node {
                kind: NodeKind::LodNode,
            },
            "NiTriShape" => Self::Shape {
                kind: ShapeKind::TriShape,
            },
            "NiTriStrips" => Self::Shape {
                kind: ShapeKind::TriStrips,
            },
            "BSSegmentedTriShape" => Self::Shape {
                kind: ShapeKind::SegmentedTriShape,
            },
            "NiTriShapeData" => Self::ShapeData {
                kind: ShapeDataKind::TriShapeData,
            },
            "NiTriStripsData" => Self::ShapeData {
                kind: ShapeDataKind::TriStripsData,
            },
            "NiMaterialProperty" => Self::Material {
                kind: MaterialKind::MaterialProperty,
            },
            "NiTexturingProperty" => Self::Material {
                kind: MaterialKind::TexturingProperty,
            },
            "BSShaderPPLightingProperty" => Self::Material {
                kind: MaterialKind::ShaderPpLighting,
            },
            "BSShaderNoLightingProperty" => Self::Material {
                kind: MaterialKind::ShaderNoLighting,
            },
            "NiSourceTexture" => Self::Texture {
                kind: TextureKind::SourceTexture,
            },
            "BSShaderTextureSet" => Self::Texture {
                kind: TextureKind::ShaderTextureSet,
            },
            "NiAlphaProperty" => Self::State {
                kind: StateKind::Alpha,
            },
            "NiStencilProperty" => Self::State {
                kind: StateKind::Stencil,
            },
            "NiCullingProperty" => Self::State {
                kind: StateKind::Culling,
            },
            "NiSpecularProperty" => Self::State {
                kind: StateKind::Specular,
            },
            "NiShadeProperty" => Self::State {
                kind: StateKind::Shade,
            },
            "NiZBufferProperty" => Self::State {
                kind: StateKind::ZBuffer,
            },
            "NiWireframeProperty" => Self::State {
                kind: StateKind::Wireframe,
            },
            _ => Self::Other,
        }
    }
}

/// Returns whether a class name belongs to the collision block family.
fn is_collision(name: &str) -> bool {
    name.starts_with("bhk") || name.starts_with("hk") || name == "NiCollisionObject"
}

/// A supported group-node subclass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeKind {
    /// `NiNode`.
    Node,

    /// `BSFadeNode`.
    FadeNode,

    /// `BSMultiBoundNode`.
    MultiBoundNode,

    /// `BSOrderedNode`.
    OrderedNode,

    /// `BSTreeNode`.
    TreeNode,

    /// `BSLeafAnimNode`.
    LeafAnimNode,

    /// `NiBillboardNode`.
    BillboardNode,

    /// `NiSwitchNode`.
    SwitchNode,

    /// `NiLODNode`.
    LodNode,
}

/// A supported geometry-node subclass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShapeKind {
    /// `NiTriShape`.
    TriShape,

    /// `NiTriStrips`.
    TriStrips,

    /// `BSSegmentedTriShape`.
    SegmentedTriShape,
}

/// A supported geometry-data subclass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShapeDataKind {
    /// `NiTriShapeData`.
    TriShapeData,

    /// `NiTriStripsData`.
    TriStripsData,
}

/// A supported material or shader property.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MaterialKind {
    /// `NiMaterialProperty`.
    MaterialProperty,

    /// `NiTexturingProperty`.
    TexturingProperty,

    /// `BSShaderPPLightingProperty`.
    ShaderPpLighting,

    /// `BSShaderNoLightingProperty`.
    ShaderNoLighting,
}

/// A supported texture block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TextureKind {
    /// `NiSourceTexture`.
    SourceTexture,

    /// `BSShaderTextureSet`.
    ShaderTextureSet,
}

/// A supported render-state property.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StateKind {
    /// `NiAlphaProperty`.
    Alpha,

    /// `NiStencilProperty`.
    Stencil,

    /// `NiCullingProperty`.
    Culling,

    /// `NiSpecularProperty`.
    Specular,

    /// `NiShadeProperty`.
    Shade,

    /// `NiZBufferProperty`.
    ZBuffer,

    /// `NiWireframeProperty`.
    Wireframe,
}

/// The type-index word, with the high skip bit split from the table index.
///
/// Bit 15 marks a block the engine does not instantiate. The remaining 15 bits
/// are the index into the header's type-name table. The skip bit is not part of
/// the index and must never be passed to a lookup.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct BlockTypeIndex {
    raw: u16,
}

impl BlockTypeIndex {
    /// Bit 15: the block has no loader and is skipped.
    const SKIP_FLAG: u16 = 0x8000;

    /// Bits 0 through 14: the type-name table index.
    const INDEX_MASK: u16 = 0x7FFF;

    /// Wraps a raw type-index word.
    pub(crate) const fn new(raw: u16) -> Self {
        Self { raw }
    }

    /// Returns the table index with the skip bit removed.
    pub(crate) const fn index(self) -> usize {
        (self.raw & Self::INDEX_MASK) as usize
    }

    /// Returns whether the skip bit is set.
    pub(crate) const fn is_skipped(self) -> bool {
        self.raw & Self::SKIP_FLAG != 0
    }
}

//! Backend-neutral pipeline state.

use openfnv_formats_nif::Material;

/// The shader model used for a surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ShaderModel {
    /// Lit surface.
    Lit,

    /// Unlit surface.
    Unlit,
}

/// One blend factor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BlendFactor {
    /// One.
    One,

    /// Zero.
    Zero,

    /// Source colour.
    SourceColor,

    /// Inverse source colour.
    InverseSourceColor,

    /// Destination colour.
    DestinationColor,

    /// Inverse destination colour.
    InverseDestinationColor,

    /// Source alpha.
    SourceAlpha,

    /// Inverse source alpha.
    InverseSourceAlpha,

    /// Destination alpha.
    DestinationAlpha,

    /// Inverse destination alpha.
    InverseDestinationAlpha,

    /// Source alpha saturated.
    SourceAlphaSaturated,

    /// A value outside the documented set.
    Unknown {
        /// The raw mode.
        raw: u16,
    },
}

impl BlendFactor {
    /// Decodes a blend mode.
    #[must_use]
    pub const fn from_raw(raw: u16) -> Self {
        match raw {
            0 => Self::One,
            1 => Self::Zero,
            2 => Self::SourceColor,
            3 => Self::InverseSourceColor,
            4 => Self::DestinationColor,
            5 => Self::InverseDestinationColor,
            6 => Self::SourceAlpha,
            7 => Self::InverseSourceAlpha,
            8 => Self::DestinationAlpha,
            9 => Self::InverseDestinationAlpha,
            10 => Self::SourceAlphaSaturated,
            _ => Self::Unknown { raw },
        }
    }
}

/// Whether a surface blends and with which factors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BlendMode {
    /// Opaque.
    Opaque,

    /// Alpha blending.
    Blend {
        /// Source factor.
        source: BlendFactor,

        /// Destination factor.
        destination: BlendFactor,
    },
}

/// A comparison function.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Compare {
    /// Always passes.
    Always,

    /// Less than.
    Less,

    /// Equal.
    Equal,

    /// Less than or equal.
    LessEqual,

    /// Greater than.
    Greater,

    /// Not equal.
    NotEqual,

    /// Greater than or equal.
    GreaterEqual,

    /// Never passes.
    Never,
}

impl Compare {
    /// Decodes a three-bit compare function.
    #[must_use]
    pub const fn from_raw(raw: u16) -> Self {
        match raw {
            0 => Self::Always,
            1 => Self::Less,
            2 => Self::Equal,
            3 => Self::LessEqual,
            4 => Self::Greater,
            5 => Self::NotEqual,
            6 => Self::GreaterEqual,
            _ => Self::Never,
        }
    }
}

/// Alpha-test state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AlphaTest {
    /// Compare function.
    pub function: Compare,

    /// Threshold.
    pub threshold: u8,
}

/// Depth state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DepthState {
    /// Depth testing.
    pub test: bool,

    /// Depth writing.
    pub write: bool,

    /// Depth compare function.
    pub function: Compare,
}

impl Default for DepthState {
    fn default() -> Self {
        Self {
            test: true,
            write: true,
            function: Compare::LessEqual,
        }
    }
}

/// Face culling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CullMode {
    /// Draw both faces.
    None,

    /// Cull back faces.
    Back,

    /// Cull front faces.
    Front,
}

/// Colour target format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ColorFormat {
    /// Eight-bit sRGB RGBA.
    Rgba8Srgb,

    /// Eight-bit sRGB BGRA, the usual window format.
    Bgra8Srgb,

    /// Half-float linear RGBA, used by HDR targets.
    Rgba16Float,
}

/// Depth target format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DepthFormat {
    /// 32-bit float depth.
    Depth32Float,
}

/// Vertex layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum VertexLayout {
    /// Position, normal and one UV set.
    PositionNormalUv,
}

/// Backend-neutral state shared by a material and a pipeline key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RenderState {
    /// Shader model.
    pub shader: ShaderModel,

    /// Blend mode.
    pub blend: BlendMode,

    /// Alpha test.
    pub alpha_test: Option<AlphaTest>,

    /// Depth state.
    pub depth: DepthState,

    /// Cull mode.
    pub cull: CullMode,
}

/// The key for one cached pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PipelineKey {
    /// Material state.
    pub state: RenderState,

    /// Vertex layout.
    pub vertex_layout: VertexLayout,

    /// Colour format.
    pub color_format: ColorFormat,

    /// Depth format.
    pub depth_format: DepthFormat,
}

impl ColorFormat {
    /// Maps a wgpu colour format used by a host target.
    #[must_use]
    pub const fn from_wgpu(format: wgpu::TextureFormat) -> Option<Self> {
        match format {
            wgpu::TextureFormat::Rgba8UnormSrgb => Some(Self::Rgba8Srgb),
            wgpu::TextureFormat::Bgra8UnormSrgb => Some(Self::Bgra8Srgb),
            wgpu::TextureFormat::Rgba16Float => Some(Self::Rgba16Float),
            _ => None,
        }
    }
}

impl PipelineKey {
    /// Returns this key with another colour target format.
    #[must_use]
    pub const fn with_color_format(mut self, format: ColorFormat) -> Self {
        self.color_format = format;
        self
    }

    /// Builds a default key from one NIF material.
    #[must_use]
    pub fn from_material(material: &Material) -> Self {
        Self::from_render(&crate::RenderMaterial::from_nif(material))
    }

    /// Builds a default key from resolved render state.
    #[must_use]
    pub fn from_render(material: &crate::RenderMaterial) -> Self {
        Self {
            state: material.state,
            vertex_layout: VertexLayout::PositionNormalUv,
            color_format: ColorFormat::Rgba8Srgb,
            depth_format: DepthFormat::Depth32Float,
        }
    }
}

//! Backend-neutral pipeline state.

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

//! Backend-neutral pipeline state.

/// The shader model used for a surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ShaderModel {
    /// Receives scene lighting; the fallback for every shader other than type 33.
    Lit,

    /// Ignores scene lighting; selected by NIF shader type 33.
    Unlit,
}

/// One weight in the source-plus-destination blend equation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BlendFactor {
    /// Multiply by the source value unchanged.
    One,

    /// Contribute nothing; the term is dropped.
    Zero,

    /// Weight by the source colour, per channel.
    SourceColor,

    /// Weight by one minus the source colour.
    InverseSourceColor,

    /// Weight by the colour already in the target.
    DestinationColor,

    /// Weight by one minus the target colour.
    InverseDestinationColor,

    /// Weight by the source alpha.
    ///
    /// The blended term uses the source pixel's alpha channel as its factor.
    SourceAlpha,

    /// Weight by one minus the source alpha.
    InverseSourceAlpha,

    /// Weight by the target's alpha.
    DestinationAlpha,

    /// Weight by one minus the target alpha.
    InverseDestinationAlpha,

    /// Weight by the smaller of source alpha and one minus target alpha.
    SourceAlphaSaturated,

    /// A mode outside the documented set; the raw value keeps pipeline keys separate.
    Unknown {
        /// The original blend-mode value, used to build the pipeline key.
        raw: u16,
    },
}

impl BlendFactor {
    /// Maps a NIF blend-mode value; unknown values survive as [`BlendFactor::Unknown`].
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
    /// No blending; the fragment replaces the target.
    Opaque,

    /// Blend the incoming fragment and the target by two factors.
    Blend {
        /// Weight applied to the incoming fragment.
        source: BlendFactor,

        /// Weight applied to the existing target pixel.
        destination: BlendFactor,
    },
}

/// A depth or stencil comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Compare {
    /// Comparison always passes, regardless of depth.
    Always,

    /// Passes when the incoming value is below the stored value.
    Less,

    /// Passes only on an exact match.
    Equal,

    /// Passes at or below the stored value.
    LessEqual,

    /// Passes when the incoming value is above the stored value.
    Greater,

    /// Passes unless the values match.
    NotEqual,

    /// Passes at or above the stored value.
    GreaterEqual,

    /// Comparison never passes, so the draw is skipped.
    Never,
}

impl Compare {
    /// Maps a NIF compare code; out-of-range codes become [`Compare::Never`].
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

/// Alpha cutoff in the NIF `0..=255` alpha range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AlphaThreshold {
    /// Raw NIF alpha cutoff byte.
    value: u8,
}

impl AlphaThreshold {
    /// Builds an alpha cutoff from its raw NIF byte.
    #[must_use]
    pub const fn new(value: u8) -> Self {
        Self { value }
    }

    /// Returns the raw NIF cutoff byte.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.value
    }

    /// Returns the cutoff normalized to the zero-to-one alpha range.
    #[must_use]
    pub fn normalized(self) -> f32 {
        f32::from(self.value) / 255.0
    }
}

/// Alpha-test state: fragments failing the comparison are discarded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AlphaTest {
    /// How the fragment's alpha is compared with the threshold.
    pub function: Compare,

    /// Threshold in the NIF `0..=255` alpha range.
    pub threshold: AlphaThreshold,
}

/// Whether depth is tested and whether passing fragments write depth.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DepthWrites {
    /// Whether the fragment's depth is compared against the buffer.
    pub test: bool,

    /// Whether a passing fragment updates the buffer.
    pub write: bool,
}

/// Depth test and write state for a surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DepthState {
    /// How the fragment depth is compared.
    pub function: Compare,

    /// Whether depth is tested and written.
    pub writes: DepthWrites,
}

impl Default for DepthState {
    fn default() -> Self {
        Self {
            function: Compare::LessEqual,
            writes: DepthWrites {
                test: true,
                write: true,
            },
        }
    }
}

/// Face culling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CullMode {
    /// Draw both faces.
    None,

    /// Discard faces wound away from the camera; the default when the NIF has no stencil data.
    Back,

    /// Discard faces wound towards the camera.
    Front,
}

/// Backend-neutral state shared by a material and a pipeline key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RenderState {
    /// Lit or unlit shading path.
    pub shader: ShaderModel,

    /// How the fragment is combined with the target.
    pub blend: BlendMode,

    /// Optional cutout test applied after shading.
    pub alpha_test: Option<AlphaTest>,

    /// Depth test and write behaviour.
    pub depth: DepthState,

    /// Which triangle faces are drawn.
    pub cull: CullMode,
}

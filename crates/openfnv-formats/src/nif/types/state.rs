/// Alpha blending and testing flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlphaState {
    /// Whether alpha blending is enabled.
    pub blending: bool,

    /// Source blend factor.
    pub source: AlphaFunction,

    /// Destination blend factor.
    pub destination: AlphaFunction,

    /// Whether alpha testing is enabled.
    pub alpha_test: bool,

    /// Alpha test comparison.
    pub test_function: CompareFunction,

    /// Alpha test threshold from 0 to 255.
    pub threshold: u8,

    /// Whether the shape should skip alpha sorting.
    pub no_sort: bool,
}

impl Default for AlphaState {
    fn default() -> Self {
        Self {
            blending: false,
            source: AlphaFunction::One,
            destination: AlphaFunction::Zero,
            alpha_test: false,
            test_function: CompareFunction::Always,
            threshold: 0,
            no_sort: false,
        }
    }
}

impl AlphaState {
    /// Classifies the state for the renderer.
    ///
    /// Alpha test takes priority when both it and blending are set. Foliage
    /// and cloth (bushes, cacti, tents) carry both flags; drawing them as
    /// blended materials disables depth writes, so their back faces bleed
    /// through the front. The alpha test keeps the depth buffer correct.
    #[must_use]
    pub const fn mode(self) -> AlphaMode {
        if self.alpha_test {
            AlphaMode::Mask {
                threshold: self.threshold,
            }
        } else if self.blending {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
    }
}

/// The render-friendly alpha classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaMode {
    /// Fully opaque.
    Opaque,

    /// Alpha-tested cutout.
    Mask {
        /// Alpha test threshold.
        threshold: u8,
    },

    /// Sorted alpha blending.
    Blend,
}

/// A blend factor from `NiAlphaProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlphaFunction {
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

    /// Source alpha saturate.
    SourceAlphaSaturate,

    /// A value outside the documented set.
    Unknown,
}

impl AlphaFunction {
    /// Decodes the four-bit blend factor.
    #[must_use]
    pub(crate) const fn from_raw(raw: u16) -> Self {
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
            10 => Self::SourceAlphaSaturate,
            _ => Self::Unknown,
        }
    }
}

/// A comparison function shared by alpha and depth testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareFunction {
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

    /// A value outside the documented set.
    Unknown,
}

impl CompareFunction {
    /// Decodes the three-bit test function.
    #[must_use]
    pub(crate) const fn from_raw(raw: u16) -> Self {
        match raw {
            0 => Self::Always,
            1 => Self::Less,
            2 => Self::Equal,
            3 => Self::LessEqual,
            4 => Self::Greater,
            5 => Self::NotEqual,
            6 => Self::GreaterEqual,
            7 => Self::Never,
            _ => Self::Unknown,
        }
    }
}

/// Stencil and two-sided draw state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StencilState {
    /// Whether the stencil test is enabled.
    pub enabled: bool,

    /// Stencil reference value.
    pub reference: u32,

    /// Stencil write mask.
    pub mask: u32,

    /// Which face winding is drawn.
    pub draw_mode: DrawMode,
}

impl Default for StencilState {
    fn default() -> Self {
        Self {
            enabled: false,
            reference: 0,
            mask: u32::MAX,
            draw_mode: DrawMode::CounterClockwise,
        }
    }
}

/// The face winding selected by `NiStencilProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrawMode {
    /// Draw counter-clockwise front faces.
    CounterClockwise,

    /// Draw clockwise front faces.
    Clockwise,

    /// Draw both sides.
    Both,

    /// A value outside the documented set.
    Unknown,
}

impl DrawMode {
    /// Decodes the two-bit draw mode.
    #[must_use]
    pub(crate) const fn from_raw(raw: u16) -> Self {
        match raw {
            1 => Self::CounterClockwise,
            2 => Self::Clockwise,
            3 => Self::Both,
            _ => Self::Unknown,
        }
    }
}

/// Back-face culling mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CullMode {
    /// Cull back faces.
    #[default]
    Back,

    /// Cull front faces.
    Front,

    /// Draw both faces.
    None,
}

impl CullMode {
    /// Maps a stencil draw mode to culling.
    #[must_use]
    pub(crate) const fn from_draw_mode(draw_mode: DrawMode) -> Self {
        match draw_mode {
            DrawMode::Both => Self::None,
            DrawMode::Clockwise => Self::Front,
            DrawMode::CounterClockwise | DrawMode::Unknown => Self::Back,
        }
    }
}

/// Depth test and write state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepthState {
    /// Whether the depth test is enabled.
    pub test: bool,

    /// Whether depth writes are enabled.
    pub write: bool,

    /// Depth comparison function.
    pub test_function: CompareFunction,
}

impl Default for DepthState {
    fn default() -> Self {
        Self {
            test: true,
            write: true,
            test_function: CompareFunction::LessEqual,
        }
    }
}

/// Smooth or hard surface shading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShadeMode {
    /// Flat face normals.
    Hard,

    /// Interpolated vertex normals.
    #[default]
    Smooth,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpha_test_wins_over_blending_for_depth_writes() {
        let both = AlphaState {
            blending: true,
            alpha_test: true,
            threshold: 128,
            ..AlphaState::default()
        };
        let blend_only = AlphaState {
            blending: true,
            ..AlphaState::default()
        };

        assert_eq!(both.mode(), AlphaMode::Mask { threshold: 128 },);
        assert_eq!(blend_only.mode(), AlphaMode::Blend);
    }
}

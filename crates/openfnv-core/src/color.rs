//! Named-channel colour values.

/// An RGB colour with normalized floating-point channels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rgb {
    /// Red channel.
    pub red: f32,

    /// Green channel.
    pub green: f32,

    /// Blue channel.
    pub blue: f32,
}

impl Rgb {
    /// Builds a colour from its named channels.
    #[must_use]
    pub const fn new(red: f32, green: f32, blue: f32) -> Self {
        Self { red, green, blue }
    }
}

/// An RGBA colour with normalized floating-point channels.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Rgba {
    /// Red channel.
    pub red: f32,

    /// Green channel.
    pub green: f32,

    /// Blue channel.
    pub blue: f32,

    /// Alpha channel.
    pub alpha: f32,
}

impl Rgba {
    /// Builds a colour from its named channels.
    #[must_use]
    pub const fn new(red: f32, green: f32, blue: f32, alpha: f32) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }
}

/// An RGBA colour with unsigned byte channels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct ByteRgba {
    /// Red channel.
    pub red: u8,

    /// Green channel.
    pub green: u8,

    /// Blue channel.
    pub blue: u8,

    /// Alpha channel.
    pub alpha: u8,
}

impl ByteRgba {
    /// Builds a colour from its named channels.
    #[must_use]
    pub const fn new(red: u8, green: u8, blue: u8, alpha: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha,
        }
    }
}

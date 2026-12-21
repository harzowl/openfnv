//! Small render-state properties.

use crate::prelude::*;

/// The alpha blend-enable bit.
const ALPHA_BLEND: u16 = 0x0001;

/// Bits 1–4 of the alpha flags hold the source blend factor.
const ALPHA_SOURCE_MASK: u16 = 0x001e;

/// Right shift that moves the source blend factor to bit 0.
const ALPHA_SOURCE_SHIFT: u16 = 1;

/// Bits 5–8 of the alpha flags hold the destination blend factor.
const ALPHA_DESTINATION_MASK: u16 = 0x01e0;

/// Right shift that moves the destination blend factor to bit 0.
const ALPHA_DESTINATION_SHIFT: u16 = 5;

/// The alpha-test enable bit.
const ALPHA_TEST: u16 = 0x0200;

/// Bits 10–12 of the alpha flags hold the alpha-test function.
const ALPHA_TEST_MASK: u16 = 0x1c00;

/// Right shift that moves the alpha-test function to bit 0.
const ALPHA_TEST_SHIFT: u16 = 10;

/// Bit 13 disables alpha sorting when set.
const ALPHA_NO_SORT: u16 = 0x2000;

/// The stencil-enable bit.
const STENCIL_ENABLED: u16 = 0x0001;

/// Bits 10–11 of the stencil flags hold the draw mode.
const STENCIL_DRAW_MASK: u16 = 0x0c00;

/// Right shift that moves the stencil draw mode to bit 0.
const STENCIL_DRAW_SHIFT: u16 = 10;

/// Bit 0 enables the depth test.
const DEPTH_TEST: u16 = 0x0001;

/// Bit 1 enables depth writes.
const DEPTH_WRITE: u16 = 0x0002;

/// Bits 2–5 of the depth flags hold the compare function.
const DEPTH_FUNCTION_MASK: u16 = 0x003c;

/// Right shift that moves the depth function to bit 0.
const DEPTH_FUNCTION_SHIFT: u16 = 2;

/// The smooth-shading bit.
const SHADE_SMOOTH: u16 = 0x0001;

/// The specular-enable bit.
const SPECULAR_ENABLED: u16 = 0x0001;

/// A state property from a NIF block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Property {
    /// Alpha blending and testing.
    Alpha {
        /// Parsed `NiAlphaProperty`.
        alpha: Alpha,
    },

    /// Stencil state decoded from `NiStencilProperty`.
    Stencil {
        /// Parsed `NiStencilProperty`.
        stencil: Stencil,
    },

    /// Depth-test and depth-write state.
    ///
    /// Decoded from `NiZBufferProperty`.
    ZBuffer {
        /// Parsed `NiZBufferProperty`.
        zbuffer: ZBuffer,
    },

    /// Shading mode.
    Shade {
        /// Parsed `NiShadeProperty`.
        shade: Shade,
    },

    /// Specular response decoded from `NiSpecularProperty`.
    Specular {
        /// Parsed `NiSpecularProperty`.
        specular: Specular,
    },
}

/// A `NiAlphaProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alpha {
    /// Raw `NiAlphaProperty` flags; the accessors unpack the documented bits.
    pub flags: u16,

    /// Byte threshold compared against alpha when testing is enabled.
    pub threshold: u8,
}

impl Alpha {
    /// Tests bit 0.
    #[must_use]
    pub const fn blending(self) -> bool {
        self.flags & ALPHA_BLEND != 0
    }

    /// Tests bit 9 (`0x0200`).
    #[must_use]
    pub const fn alpha_test(self) -> bool {
        self.flags & ALPHA_TEST != 0
    }

    /// Tests bit 13 (`0x2000`), which disables depth sorting.
    #[must_use]
    pub const fn no_sort(self) -> bool {
        self.flags & ALPHA_NO_SORT != 0
    }

    /// Bits 1-4, the packed source-blend mode.
    #[must_use]
    pub const fn source_blend(self) -> u16 {
        (self.flags & ALPHA_SOURCE_MASK) >> ALPHA_SOURCE_SHIFT
    }

    /// Bits 5-8, the packed destination-blend mode.
    #[must_use]
    pub const fn destination_blend(self) -> u16 {
        (self.flags & ALPHA_DESTINATION_MASK) >> ALPHA_DESTINATION_SHIFT
    }

    /// Bits 10-12, the alpha-test comparison.
    #[must_use]
    pub const fn test_function(self) -> u16 {
        (self.flags & ALPHA_TEST_MASK) >> ALPHA_TEST_SHIFT
    }
}

/// A `NiStencilProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stencil {
    /// Packed flags from `NiStencilProperty`; masks above decode the fields.
    pub flags: u16,

    /// Stencil reference value.
    pub reference: u32,

    /// Stencil comparison mask.
    pub mask: u32,
}

impl Stencil {
    /// Tests bit 0.
    #[must_use]
    pub const fn enabled(self) -> bool {
        self.flags & STENCIL_ENABLED != 0
    }

    /// Bits 10-11, the packed draw mode.
    #[must_use]
    pub const fn draw_mode(self) -> u16 {
        (self.flags & STENCIL_DRAW_MASK) >> STENCIL_DRAW_SHIFT
    }
}

/// A `NiZBufferProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZBuffer {
    /// Packed flags from `NiZBufferProperty`; masks above decode the fields.
    pub flags: u16,
}

impl ZBuffer {
    /// Tests bit 0.
    #[must_use]
    pub const fn test(self) -> bool {
        self.flags & DEPTH_TEST != 0
    }

    /// Tests bit 1 (`0x0002`).
    #[must_use]
    pub const fn write(self) -> bool {
        self.flags & DEPTH_WRITE != 0
    }

    /// Bits 2-5, the packed depth comparison.
    #[must_use]
    pub const fn test_function(self) -> u16 {
        (self.flags & DEPTH_FUNCTION_MASK) >> DEPTH_FUNCTION_SHIFT
    }
}

/// A `NiShadeProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shade {
    /// Packed flags from `NiShadeProperty`; the shade bit is the only decoded one.
    pub flags: u16,
}

impl Shade {
    /// Tests bit 0.
    #[must_use]
    pub const fn smooth(self) -> bool {
        self.flags & SHADE_SMOOTH != 0
    }
}

/// A `NiSpecularProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Specular {
    /// Packed flags from `NiSpecularProperty`; masks above decode the fields.
    pub flags: u16,
}

impl Specular {
    /// Tests bit 0.
    #[must_use]
    pub const fn enabled(self) -> bool {
        self.flags & SPECULAR_ENABLED != 0
    }
}

/// Parsed NIF small state property family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PropertyKind {
    /// Alpha testing property.
    Alpha,

    /// Stencil testing property.
    Stencil,

    /// Z-buffer testing property.
    ZBuffer,

    /// Shading property.
    Shade,

    /// Specular lighting property.
    Specular,
}

impl PropertyKind {
    /// Maps one block type name to its property family.
    fn from_type_name(type_name: &str) -> Option<Self> {
        match type_name {
            "NiAlphaProperty" => Some(Self::Alpha),
            "NiStencilProperty" => Some(Self::Stencil),
            "NiZBufferProperty" => Some(Self::ZBuffer),
            "NiShadeProperty" => Some(Self::Shade),
            "NiSpecularProperty" => Some(Self::Specular),
            _ => None,
        }
    }
}

impl Nif {
    /// Parses a small state property, or returns `None` for another block.
    pub fn parse_property(&self, block: Block) -> Result<Option<Property>> {
        let Some(type_name) = self.block_type(block) else {
            return Ok(None);
        };
        let Some(kind) = PropertyKind::from_type_name(type_name) else {
            return Ok(None);
        };

        let mut cursor = Cursor::start(self.block_body(block));
        read_object_net(&mut cursor, self)?;

        let property = match kind {
            PropertyKind::Alpha => Property::Alpha {
                alpha: Alpha {
                    flags: cursor.u16()?,
                    threshold: cursor.u8()?,
                },
            },
            PropertyKind::Stencil => Property::Stencil {
                stencil: Stencil {
                    flags: cursor.u16()?,
                    reference: cursor.u32()?,
                    mask: cursor.u32()?,
                },
            },
            PropertyKind::ZBuffer => Property::ZBuffer {
                zbuffer: ZBuffer {
                    flags: cursor.u16()?,
                },
            },
            PropertyKind::Shade => Property::Shade {
                shade: Shade {
                    flags: cursor.u16()?,
                },
            },
            PropertyKind::Specular => Property::Specular {
                specular: Specular {
                    flags: cursor.u16()?,
                },
            },
        };

        Ok(Some(property))
    }
}

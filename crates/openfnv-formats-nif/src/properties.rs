//! Small render-state properties.

use crate::prelude::*;

/// The alpha blend-enable bit.
const ALPHA_BLEND: u16 = 0x0001;

/// The alpha source-blend mask.
const ALPHA_SOURCE_MASK: u16 = 0x001e;

/// The alpha source-blend shift.
const ALPHA_SOURCE_SHIFT: u16 = 1;

/// The alpha destination-blend mask.
const ALPHA_DESTINATION_MASK: u16 = 0x01e0;

/// The alpha destination-blend shift.
const ALPHA_DESTINATION_SHIFT: u16 = 5;

/// The alpha-test enable bit.
const ALPHA_TEST: u16 = 0x0200;

/// The alpha-test function mask.
const ALPHA_TEST_MASK: u16 = 0x1c00;

/// The alpha-test function shift.
const ALPHA_TEST_SHIFT: u16 = 10;

/// The no-sort bit.
const ALPHA_NO_SORT: u16 = 0x2000;

/// The stencil-enable bit.
const STENCIL_ENABLED: u16 = 0x0001;

/// The stencil draw-mode mask.
const STENCIL_DRAW_MASK: u16 = 0x0c00;

/// The stencil draw-mode shift.
const STENCIL_DRAW_SHIFT: u16 = 10;

/// The depth-test bit.
const DEPTH_TEST: u16 = 0x0001;

/// The depth-write bit.
const DEPTH_WRITE: u16 = 0x0002;

/// The depth-function mask.
const DEPTH_FUNCTION_MASK: u16 = 0x003c;

/// The depth-function shift.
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
        /// Alpha state.
        alpha: Alpha,
    },

    /// Stencil state.
    Stencil {
        /// Stencil state.
        stencil: Stencil,
    },

    /// Depth state.
    ZBuffer {
        /// Depth state.
        zbuffer: ZBuffer,
    },

    /// Shading mode.
    Shade {
        /// Shading state.
        shade: Shade,
    },

    /// Specular response.
    Specular {
        /// Specular state.
        specular: Specular,
    },
}

/// A `NiAlphaProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alpha {
    /// Raw flags.
    pub flags: u16,

    /// Alpha-test threshold.
    pub threshold: u8,
}

impl Alpha {
    /// Returns whether blending is enabled.
    #[must_use]
    pub const fn blending(self) -> bool {
        self.flags & ALPHA_BLEND != 0
    }

    /// Returns whether alpha testing is enabled.
    #[must_use]
    pub const fn alpha_test(self) -> bool {
        self.flags & ALPHA_TEST != 0
    }

    /// Returns whether the property opts out of sorting.
    #[must_use]
    pub const fn no_sort(self) -> bool {
        self.flags & ALPHA_NO_SORT != 0
    }

    /// Returns the source blend mode.
    #[must_use]
    pub const fn source_blend(self) -> u16 {
        (self.flags & ALPHA_SOURCE_MASK) >> ALPHA_SOURCE_SHIFT
    }

    /// Returns the destination blend mode.
    #[must_use]
    pub const fn destination_blend(self) -> u16 {
        (self.flags & ALPHA_DESTINATION_MASK) >> ALPHA_DESTINATION_SHIFT
    }

    /// Returns the alpha-test function.
    #[must_use]
    pub const fn test_function(self) -> u16 {
        (self.flags & ALPHA_TEST_MASK) >> ALPHA_TEST_SHIFT
    }
}

/// A `NiStencilProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stencil {
    /// Raw flags.
    pub flags: u16,

    /// Stencil reference.
    pub reference: u32,

    /// Stencil mask.
    pub mask: u32,
}

impl Stencil {
    /// Returns whether stencil is enabled.
    #[must_use]
    pub const fn enabled(self) -> bool {
        self.flags & STENCIL_ENABLED != 0
    }

    /// Returns the draw mode.
    #[must_use]
    pub const fn draw_mode(self) -> u16 {
        (self.flags & STENCIL_DRAW_MASK) >> STENCIL_DRAW_SHIFT
    }
}

/// A `NiZBufferProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZBuffer {
    /// Raw flags.
    pub flags: u16,
}

impl ZBuffer {
    /// Returns whether depth testing is enabled.
    #[must_use]
    pub const fn test(self) -> bool {
        self.flags & DEPTH_TEST != 0
    }

    /// Returns whether depth writing is enabled.
    #[must_use]
    pub const fn write(self) -> bool {
        self.flags & DEPTH_WRITE != 0
    }

    /// Returns the depth-test function.
    #[must_use]
    pub const fn test_function(self) -> u16 {
        (self.flags & DEPTH_FUNCTION_MASK) >> DEPTH_FUNCTION_SHIFT
    }
}

/// A `NiShadeProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shade {
    /// Raw flags.
    pub flags: u16,
}

impl Shade {
    /// Returns whether smooth shading is enabled.
    #[must_use]
    pub const fn smooth(self) -> bool {
        self.flags & SHADE_SMOOTH != 0
    }
}

/// A `NiSpecularProperty`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Specular {
    /// Raw flags.
    pub flags: u16,
}

impl Specular {
    /// Returns whether specular response is enabled.
    #[must_use]
    pub const fn enabled(self) -> bool {
        self.flags & SPECULAR_ENABLED != 0
    }
}

impl Nif {
    /// Parses a small state property, or returns `None` for another block.
    pub fn parse_property(&self, block: Block) -> Result<Option<Property>> {
        let Some(type_name) = self.block_type(block) else {
            return Ok(None);
        };

        if !matches!(
            type_name,
            "NiAlphaProperty"
                | "NiStencilProperty"
                | "NiZBufferProperty"
                | "NiShadeProperty"
                | "NiSpecularProperty"
        ) {
            return Ok(None);
        }

        let mut cursor = Cursor::new(self.block_body(block), 0);
        read_object_net(&mut cursor, self)?;

        let property = match type_name {
            "NiAlphaProperty" => Property::Alpha {
                alpha: Alpha {
                    flags: cursor.u16()?,
                    threshold: cursor.u8()?,
                },
            },
            "NiStencilProperty" => Property::Stencil {
                stencil: Stencil {
                    flags: cursor.u16()?,
                    reference: cursor.u32()?,
                    mask: cursor.u32()?,
                },
            },
            "NiZBufferProperty" => Property::ZBuffer {
                zbuffer: ZBuffer {
                    flags: cursor.u16()?,
                },
            },
            "NiShadeProperty" => Property::Shade {
                shade: Shade {
                    flags: cursor.u16()?,
                },
            },
            "NiSpecularProperty" => Property::Specular {
                specular: Specular {
                    flags: cursor.u16()?,
                },
            },
            _ => return Ok(None),
        };

        Ok(Some(property))
    }
}

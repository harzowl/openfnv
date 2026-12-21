//! Named-field image-space parameter data shared by `IMGS` and weather slots.

/// Declares one named float block and its weather-combine operation.
macro_rules! image_space_block {
    (
        $(#[$struct_doc:meta])*
        pub struct $name:ident {
            $(
                $(#[$field_doc:meta])*
                $field:ident,
            )*
        }
    ) => {
        $(#[$struct_doc])*

        #[derive(Debug, Clone, Copy, Default, PartialEq)]
        pub struct $name {
            $(
                $(#[$field_doc])*
                pub $field: f32,
            )*
        }

        impl $name {
            /// Combines each field as `add + multiply * current`.
            fn combine(&mut self, add: Self, multiply: Self) {
                $(
                    self.$field = add.$field + multiply.$field * self.$field;
                )*
            }
        }
    };
}

image_space_block! {
    /// The first fifteen image-space parameters.
    pub struct ImageSpaceFirst {
        /// Eye adaptation speed exponent.
        eye_adapt_speed,

        /// Bloom bright-pass blur radius.
        blur_radius,

        /// Unassigned second parameter.
        reserved_first,

        /// Multiplier on emissive surfaces.
        emissive_multiplier,

        /// Target luminance for HDR exposure.
        target_luminance,

        /// Upper clamp on the adapted average luminance.
        upper_luminance_clamp,

        /// Bright-pass source scale.
        bright_scale,

        /// Bright-pass source clamp.
        bright_clamp,

        /// Effective sky-shader brightness.
        sky_brightness,

        /// Lower luminance ramp bound.
        luminance_ramp_min,

        /// Upper luminance ramp bound.
        luminance_ramp_max,

        /// Outdoor sunlight multiplier.
        sunlight_dimmer,

        /// Outdoor grass multiplier.
        grass_dimmer,

        /// Outdoor tree multiplier.
        tree_dimmer,

        /// Unassigned fifteenth parameter.
        reserved_last,
    }
}

image_space_block! {
    /// Three named image-space parameters.
    pub struct ImageSpaceTriple {
        /// Little-endian float at byte 60 of the parameter block.
        ///
        /// Position zero in the second three-value group; weather modifiers combine
        /// it entry by entry.
        first,

        /// Little-endian float at byte 64 of the parameter block.
        ///
        /// Position one in the second three-value group; weather modifiers combine
        /// it entry by entry.
        second,

        /// Little-endian float at byte 68 of the parameter block.
        ///
        /// Position two in the second three-value group; weather modifiers combine
        /// it entry by entry.
        third,
    }
}

image_space_block! {
    /// Four named image-space parameters.
    pub struct ImageSpaceQuad {
        /// Little-endian float at byte 84 of the parameter block.
        ///
        /// Position zero in the four-value group; weather modifiers combine it
        /// entry by entry.
        first,

        /// Little-endian float at byte 88 of the parameter block.
        ///
        /// Position one in the four-value group; weather modifiers combine it
        /// entry by entry.
        second,

        /// Little-endian float at byte 92 of the parameter block.
        ///
        /// Position two in the four-value group; weather modifiers combine it
        /// entry by entry.
        third,

        /// Little-endian float at byte 96 of the parameter block.
        ///
        /// Position three in the four-value group; weather modifiers combine it
        /// entry by entry.
        fourth,
    }
}

image_space_block! {
    /// Colour and cinematic parameters.
    pub struct ImageSpaceGrade {
        /// Saturation multiplier applied after HDR combining.
        ///
        /// Decoded at byte 100; one leaves saturation unchanged.
        saturation,

        /// Luminance pivot for the contrast curve.
        ///
        /// Decoded at byte 104; used as the center point when applying the contrast
        /// multiplier.
        contrast_pivot,

        /// Contrast multiplier applied around `contrast_pivot`.
        ///
        /// Decoded at byte 108; one leaves contrast unchanged.
        contrast,

        /// Brightness multiplier applied after contrast.
        ///
        /// Decoded at byte 112; one leaves brightness unchanged.
        brightness,

        /// Tint red channel.
        tint_red,

        /// Tint green channel.
        tint_green,

        /// Tint blue channel.
        tint_blue,

        /// Tint alpha strength.
        tint_alpha,

        /// Fade red channel.
        fade_red,

        /// Fade green channel.
        fade_green,

        /// Fade blue channel.
        fade_blue,

        /// Fade alpha strength.
        fade_alpha,
    }
}

/// The two legacy image-space parameter blocks carried by `INAM`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageSpaceParameters {
    /// First parameter block.
    pub first: ImageSpaceParameterData,

    /// Second parameter block.
    pub second: ImageSpaceParameterData,
}

/// Parameter blocks and shader flags shared by `IMGS` and weather slots.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageSpaceBlocks {
    /// The first fifteen parameters (`First`).
    pub first: ImageSpaceFirst,

    /// The next three parameters (`Second`).
    pub second: ImageSpaceTriple,

    /// The next three parameters (`Third`).
    pub third: ImageSpaceTriple,

    /// The next four parameters (`Fourth`).
    pub fourth: ImageSpaceQuad,

    /// Shader enable bits; bits 0 to 3 enable saturation, contrast, tint and
    /// brightness.
    pub shader_constants: u32,
}

/// The fixed image-space parameter data carried by `IMGS` and weather slots.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageSpaceParameterData {
    /// Named parameter blocks and shader enable bits.
    pub blocks: ImageSpaceBlocks,

    /// The twelve colour and cinematic parameters.
    pub color_and_alpha: ImageSpaceGrade,
}

impl std::ops::Deref for ImageSpaceParameterData {
    type Target = ImageSpaceBlocks;

    fn deref(&self) -> &Self::Target {
        &self.blocks
    }
}

impl std::ops::DerefMut for ImageSpaceParameterData {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.blocks
    }
}

impl ImageSpaceParameterData {
    /// Replaces each parameter with `add + multiply * current`.
    pub fn combine_weather(&mut self, add: &Self, multiply: &Self) {
        self.first.combine(add.first, multiply.first);
        self.second.combine(add.second, multiply.second);
        self.third.combine(add.third, multiply.third);
        self.fourth.combine(add.fourth, multiply.fourth);
        self.color_and_alpha
            .combine(add.color_and_alpha, multiply.color_and_alpha);
    }
}

/// Declares the weather modifier row mapping and default multiplier fields.
macro_rules! image_space_modifier_fields {
    (
        $(
            $slot:ident . $field:ident => $row:literal,
        )*
    ) => {
        impl ImageSpaceParameterData {
            /// Adds one weather modifier row into the named parameter block.
            pub fn add_row(&mut self, row: usize, value: f32) {
                match row {
                    $(
                        $row => self.$slot.$field += value,
                    )*
                    _ => {}
                }
            }

            /// Adds the neutral weather modifier to the multiplier column.
            pub fn add_default_multiplier(&mut self, strength: f32) {
                $(
                    self.$slot.$field += strength;
                )*
            }
        }
    };
}

image_space_modifier_fields! {
    first.eye_adapt_speed => 0,
    first.blur_radius => 1,
    first.reserved_first => 2,
    first.emissive_multiplier => 3,
    first.target_luminance => 4,
    first.upper_luminance_clamp => 5,
    first.bright_scale => 6,
    first.bright_clamp => 7,
    first.sky_brightness => 8,
    first.luminance_ramp_min => 9,
    first.luminance_ramp_max => 10,
    first.sunlight_dimmer => 11,
    first.grass_dimmer => 12,
    first.tree_dimmer => 13,
    second.first => 14,
    second.second => 15,
    second.third => 16,
    color_and_alpha.saturation => 17,
    color_and_alpha.contrast_pivot => 18,
    color_and_alpha.contrast => 19,
    color_and_alpha.brightness => 20,
}

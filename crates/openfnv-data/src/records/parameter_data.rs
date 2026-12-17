//! Named-field image-space parameter data shared by `IMGS` and weather slots.

/// The first fifteen image-space parameters.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageSpaceFirst {
    /// Eye adaptation speed exponent.
    pub eye_adapt_speed: f32,

    /// Bloom bright-pass blur radius.
    pub blur_radius: f32,

    /// Unassigned second parameter.
    pub reserved_first: f32,

    /// Multiplier on emissive surfaces.
    pub emissive_multiplier: f32,

    /// Target luminance for HDR exposure.
    pub target_luminance: f32,

    /// Upper clamp on the adapted average luminance.
    pub upper_luminance_clamp: f32,

    /// Bright-pass source scale.
    pub bright_scale: f32,

    /// Bright-pass source clamp.
    pub bright_clamp: f32,

    /// Effective sky-shader brightness.
    pub sky_brightness: f32,

    /// Lower luminance ramp bound.
    pub luminance_ramp_min: f32,

    /// Upper luminance ramp bound.
    pub luminance_ramp_max: f32,

    /// Outdoor sunlight multiplier.
    pub sunlight_dimmer: f32,

    /// Outdoor grass multiplier.
    pub grass_dimmer: f32,

    /// Outdoor tree multiplier.
    pub tree_dimmer: f32,

    /// Unassigned fifteenth parameter.
    pub reserved_last: f32,
}

/// Three named image-space parameters.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageSpaceTriple {
    /// Little-endian float at byte 60 of the parameter block.
    ///
    /// Position zero in the second three-value group; weather modifiers combine
    /// it entry by entry.
    pub first: f32,

    /// Little-endian float at byte 64 of the parameter block.
    ///
    /// Position one in the second three-value group; weather modifiers combine
    /// it entry by entry.
    pub second: f32,

    /// Little-endian float at byte 68 of the parameter block.
    ///
    /// Position two in the second three-value group; weather modifiers combine
    /// it entry by entry.
    pub third: f32,
}

/// Four named image-space parameters.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageSpaceQuad {
    /// Little-endian float at byte 84 of the parameter block.
    ///
    /// Position zero in the four-value group; weather modifiers combine it
    /// entry by entry.
    pub first: f32,

    /// Little-endian float at byte 88 of the parameter block.
    ///
    /// Position one in the four-value group; weather modifiers combine it
    /// entry by entry.
    pub second: f32,

    /// Little-endian float at byte 92 of the parameter block.
    ///
    /// Position two in the four-value group; weather modifiers combine it
    /// entry by entry.
    pub third: f32,

    /// Little-endian float at byte 96 of the parameter block.
    ///
    /// Position three in the four-value group; weather modifiers combine it
    /// entry by entry.
    pub fourth: f32,
}

/// Colour and cinematic parameters.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageSpaceGrade {
    /// Saturation multiplier applied after HDR combining.
    ///
    /// Decoded at byte 100; one leaves saturation unchanged.
    pub saturation: f32,

    /// Luminance pivot for the contrast curve.
    ///
    /// Decoded at byte 104; used as the center point when applying the contrast
    /// multiplier.
    pub contrast_pivot: f32,

    /// Contrast multiplier applied around `contrast_pivot`.
    ///
    /// Decoded at byte 108; one leaves contrast unchanged.
    pub contrast: f32,

    /// Brightness multiplier applied after contrast.
    ///
    /// Decoded at byte 112; one leaves brightness unchanged.
    pub brightness: f32,

    /// Tint red channel.
    pub tint_red: f32,

    /// Tint green channel.
    pub tint_green: f32,

    /// Tint blue channel.
    pub tint_blue: f32,

    /// Tint alpha strength.
    pub tint_alpha: f32,

    /// Fade red channel.
    pub fade_red: f32,

    /// Fade green channel.
    pub fade_green: f32,

    /// Fade blue channel.
    pub fade_blue: f32,

    /// Fade alpha strength.
    pub fade_alpha: f32,
}

/// The two legacy image-space parameter blocks carried by `INAM`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageSpaceParameters {
    /// First parameter block.
    pub first: ImageSpaceParameterData,

    /// Second parameter block.
    pub second: ImageSpaceParameterData,
}

/// The fixed image-space parameter data carried by `IMGS` and weather slots.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ImageSpaceParameterData {
    /// The first fifteen parameters (`First`).
    pub first: ImageSpaceFirst,

    /// The next three parameters (`Second`).
    pub second: ImageSpaceTriple,

    /// The next three parameters (`Third`).
    pub third: ImageSpaceTriple,

    /// The next four parameters (`Fourth`).
    pub fourth: ImageSpaceQuad,

    /// The twelve colour and cinematic parameters.
    pub color_and_alpha: ImageSpaceGrade,

    /// Shader enable bits; bits 0 to 3 enable saturation, contrast, tint and
    /// brightness.
    pub shader_constants: u32,
}

impl ImageSpaceParameterData {
    /// Adds one weather modifier row into the named parameter block.
    pub fn add_row(&mut self, row: usize, value: f32) {
        match row {
            0 => self.first.eye_adapt_speed += value,
            1 => self.first.blur_radius += value,
            2 => self.first.reserved_first += value,
            3 => self.first.emissive_multiplier += value,
            4 => self.first.target_luminance += value,
            5 => self.first.upper_luminance_clamp += value,
            6 => self.first.bright_scale += value,
            7 => self.first.bright_clamp += value,
            8 => self.first.sky_brightness += value,
            9 => self.first.luminance_ramp_min += value,
            10 => self.first.luminance_ramp_max += value,
            11 => self.first.sunlight_dimmer += value,
            12 => self.first.grass_dimmer += value,
            13 => self.first.tree_dimmer += value,
            14 => self.second.first += value,
            15 => self.second.second += value,
            16 => self.second.third += value,
            17 => self.color_and_alpha.saturation += value,
            18 => self.color_and_alpha.contrast_pivot += value,
            19 => self.color_and_alpha.contrast += value,
            20 => self.color_and_alpha.brightness += value,
            _ => {}
        }
    }

    /// Adds the neutral weather modifier to the multiplier column.
    pub fn add_default_multiplier(&mut self, strength: f32) {
        self.first.eye_adapt_speed += strength;
        self.first.blur_radius += strength;
        self.first.reserved_first += strength;
        self.first.emissive_multiplier += strength;
        self.first.target_luminance += strength;
        self.first.upper_luminance_clamp += strength;
        self.first.bright_scale += strength;
        self.first.bright_clamp += strength;
        self.first.sky_brightness += strength;
        self.first.luminance_ramp_min += strength;
        self.first.luminance_ramp_max += strength;
        self.first.sunlight_dimmer += strength;
        self.first.grass_dimmer += strength;
        self.first.tree_dimmer += strength;
        self.second.first += strength;
        self.second.second += strength;
        self.second.third += strength;
        self.color_and_alpha.saturation += strength;
        self.color_and_alpha.contrast_pivot += strength;
        self.color_and_alpha.contrast += strength;
        self.color_and_alpha.brightness += strength;
    }

    /// Replaces each parameter with `add + multiply * current`.
    pub fn combine_weather(&mut self, add: &Self, multiply: &Self) {
        combine_first(&mut self.first, add.first, multiply.first);
        combine_triple(&mut self.second, add.second, multiply.second);
        combine_triple(&mut self.third, add.third, multiply.third);
        combine_quad(&mut self.fourth, add.fourth, multiply.fourth);
        combine_grade(
            &mut self.color_and_alpha,
            add.color_and_alpha,
            multiply.color_and_alpha,
        );
    }
}

/// Combines the first parameter group.
fn combine_first(target: &mut ImageSpaceFirst, add: ImageSpaceFirst, multiply: ImageSpaceFirst) {
    target.eye_adapt_speed =
        add.eye_adapt_speed + multiply.eye_adapt_speed * target.eye_adapt_speed;
    target.blur_radius = add.blur_radius + multiply.blur_radius * target.blur_radius;
    target.reserved_first = add.reserved_first + multiply.reserved_first * target.reserved_first;
    target.emissive_multiplier =
        add.emissive_multiplier + multiply.emissive_multiplier * target.emissive_multiplier;
    target.target_luminance =
        add.target_luminance + multiply.target_luminance * target.target_luminance;
    target.upper_luminance_clamp =
        add.upper_luminance_clamp + multiply.upper_luminance_clamp * target.upper_luminance_clamp;
    target.bright_scale = add.bright_scale + multiply.bright_scale * target.bright_scale;
    target.bright_clamp = add.bright_clamp + multiply.bright_clamp * target.bright_clamp;
    target.sky_brightness = add.sky_brightness + multiply.sky_brightness * target.sky_brightness;
    target.luminance_ramp_min =
        add.luminance_ramp_min + multiply.luminance_ramp_min * target.luminance_ramp_min;
    target.luminance_ramp_max =
        add.luminance_ramp_max + multiply.luminance_ramp_max * target.luminance_ramp_max;
    target.sunlight_dimmer =
        add.sunlight_dimmer + multiply.sunlight_dimmer * target.sunlight_dimmer;
    target.grass_dimmer = add.grass_dimmer + multiply.grass_dimmer * target.grass_dimmer;
    target.tree_dimmer = add.tree_dimmer + multiply.tree_dimmer * target.tree_dimmer;
    target.reserved_last = add.reserved_last + multiply.reserved_last * target.reserved_last;
}

/// Combines one three-value parameter group.
fn combine_triple(
    target: &mut ImageSpaceTriple,
    add: ImageSpaceTriple,
    multiply: ImageSpaceTriple,
) {
    target.first = add.first + multiply.first * target.first;
    target.second = add.second + multiply.second * target.second;
    target.third = add.third + multiply.third * target.third;
}

/// Combines one four-value parameter group.
fn combine_quad(target: &mut ImageSpaceQuad, add: ImageSpaceQuad, multiply: ImageSpaceQuad) {
    target.fourth = add.fourth + multiply.fourth * target.fourth;
    target.third = add.third + multiply.third * target.third;
    target.second = add.second + multiply.second * target.second;
    target.first = add.first + multiply.first * target.first;
}

/// Combines the colour and cinematic parameter group.
fn combine_grade(target: &mut ImageSpaceGrade, add: ImageSpaceGrade, multiply: ImageSpaceGrade) {
    target.saturation = add.saturation + multiply.saturation * target.saturation;
    target.contrast_pivot = add.contrast_pivot + multiply.contrast_pivot * target.contrast_pivot;
    target.contrast = add.contrast + multiply.contrast * target.contrast;
    target.brightness = add.brightness + multiply.brightness * target.brightness;
    target.tint_red = add.tint_red + multiply.tint_red * target.tint_red;
    target.tint_green = add.tint_green + multiply.tint_green * target.tint_green;
    target.tint_blue = add.tint_blue + multiply.tint_blue * target.tint_blue;
    target.tint_alpha = add.tint_alpha + multiply.tint_alpha * target.tint_alpha;
    target.fade_red = add.fade_red + multiply.fade_red * target.fade_red;
    target.fade_green = add.fade_green + multiply.fade_green * target.fade_green;
    target.fade_blue = add.fade_blue + multiply.fade_blue * target.fade_blue;
    target.fade_alpha = add.fade_alpha + multiply.fade_alpha * target.fade_alpha;
}

use crate::dds::format::{BC1_BLOCK_BYTES, BC23_BLOCK_BYTES, BLOCK_EDGE};

/// Pixels in one 4x4 block.
pub(crate) const BLOCK_PIXELS: usize = BLOCK_EDGE * BLOCK_EDGE;

/// Entries in a BC1 colour palette.
const BC1_PALETTE_LEN: usize = 4;

/// Entries in a BC3 alpha palette.
const BC3_PALETTE_LEN: usize = 8;

/// Bits used by one BC1 selector.
const BC1_INDEX_BITS: u32 = 2;

/// Mask for one BC1 selector.
const BC1_INDEX_MASK: u32 = 0x3;

/// Weight of the nearest endpoint in the BC1 two-thirds mix.
const BC1_NEAR_WEIGHT: u16 = 2;

/// Weight of the farthest endpoint in the BC1 two-thirds mix.
const BC1_FAR_WEIGHT: u16 = 1;

/// Divisor for the BC1 two-thirds mix.
const BC1_THIRD_DIVISOR: u16 = 3;

/// Weight of each endpoint in the BC1 half mix.
const BC1_HALF_WEIGHT: u16 = 1;

/// Divisor for the BC1 half mix.
const BC1_HALF_DIVISOR: u16 = 2;

/// Red field shift in RGB565.
const RED_SHIFT: u32 = 11;

/// Green field shift in RGB565.
const GREEN_SHIFT: u32 = 5;

/// Red field mask in RGB565.
const RED_MASK: u16 = 0x1F;

/// Green field mask in RGB565.
const GREEN_MASK: u16 = 0x3F;

/// Blue field mask in RGB565.
const BLUE_MASK: u16 = 0x1F;

/// Left shift that places five bits at the top of a byte.
const FIVE_BIT_SHIFT: u16 = 3;

/// Right shift that repeats the top bits of a five-bit value.
const FIVE_BIT_REPLICATE: u16 = 2;

/// Left shift that places six bits at the top of a byte.
const SIX_BIT_SHIFT: u16 = 2;

/// Right shift that repeats the top bits of a six-bit value.
const SIX_BIT_REPLICATE: u16 = 4;

/// Nibbles packed per byte in a BC2 alpha plane.
const BC2_NIBBLES_PER_BYTE: usize = 2;

/// Bits in one BC2 alpha nibble.
const BC2_NIBBLE_BITS: u32 = 4;

/// Mask for one BC2 alpha nibble.
const BC2_ALPHA_MASK: u8 = 0xF;

/// Scale that expands a nibble to a byte by repeating it.
const BC2_ALPHA_SCALE: u8 = 17;

/// First interpolated slot in a BC3 alpha palette.
const BC3_ALPHA_INTERPOLATED_START: usize = 2;

/// Slot that is zero in the four-step BC3 alpha mode.
const BC3_ALPHA_TRANSPARENT_INDEX: usize = 6;

/// Slot that is opaque in the four-step BC3 alpha mode.
const BC3_ALPHA_OPAQUE_INDEX: usize = 7;

/// Bits used by one BC3 alpha selector.
const BC3_ALPHA_INDEX_BITS: u32 = 3;

/// Mask for one BC3 alpha selector.
const BC3_ALPHA_INDEX_MASK: u64 = 0x7;

/// Bytes holding the two BC3 alpha endpoints.
const BC3_ALPHA_ENDPOINT_BYTES: usize = 2;

/// Width of the packed BC3 alpha index word.
const U64_BYTES: usize = 8;

/// Divisor for the six-step BC3 alpha mix.
const BC3_SIX_STEP_DIVISOR: u16 = 7;

/// Divisor for the four-step BC3 alpha mix.
const BC3_FOUR_STEP_DIVISOR: u16 = 5;

/// One pair of endpoint weights in a BC3 alpha palette.
struct AlphaWeight {
    /// Weight of the first endpoint.
    first: u16,

    /// Weight of the second endpoint.
    second: u16,
}

impl AlphaWeight {
    /// Builds one weight pair.
    const fn new(first: u16, second: u16) -> Self {
        Self { first, second }
    }
}

/// Weights for the six interpolated slots when the first endpoint is larger.
const BC3_SIX_STEP_WEIGHTS: [AlphaWeight; 6] = [
    AlphaWeight::new(6, 1),
    AlphaWeight::new(5, 2),
    AlphaWeight::new(4, 3),
    AlphaWeight::new(3, 4),
    AlphaWeight::new(2, 5),
    AlphaWeight::new(1, 6),
];

/// Weights for the four interpolated slots when the first endpoint is smaller.
const BC3_FOUR_STEP_WEIGHTS: [AlphaWeight; 4] = [
    AlphaWeight::new(4, 1),
    AlphaWeight::new(3, 2),
    AlphaWeight::new(2, 3),
    AlphaWeight::new(1, 4),
];

/// One decoded pixel.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Rgba {
    /// Red channel.
    pub(crate) red: u8,

    /// Green channel.
    pub(crate) green: u8,

    /// Blue channel.
    pub(crate) blue: u8,

    /// Alpha channel.
    pub(crate) alpha: u8,
}

impl Rgba {
    /// Transparent black, used for BC1's transparent selector.
    pub(crate) const BLACK: Self = Self {
        red: 0,
        green: 0,
        blue: 0,
        alpha: 0,
    };

    /// Builds an opaque colour.
    const fn rgb(red: u8, green: u8, blue: u8) -> Self {
        Self {
            red,
            green,
            blue,
            alpha: u8::MAX,
        }
    }

    /// Mixes two colours with explicit endpoint weights.
    const fn blend(self, other: Self, self_weight: u16, other_weight: u16, divisor: u16) -> Self {
        Self {
            red: blend_channel(self.red, other.red, self_weight, other_weight, divisor),
            green: blend_channel(self.green, other.green, self_weight, other_weight, divisor),
            blue: blend_channel(self.blue, other.blue, self_weight, other_weight, divisor),
            alpha: blend_channel(self.alpha, other.alpha, self_weight, other_weight, divisor),
        }
    }
}

/// The two 8-byte halves of a BC2 or BC3 block.
struct Bc23Block {
    /// Explicit or interpolated alpha bytes.
    alpha: [u8; BC1_BLOCK_BYTES],

    /// BC1 colour bytes.
    color: [u8; BC1_BLOCK_BYTES],
}

/// Splits a BC2 or BC3 block into its alpha and colour halves.
fn split_bc23_block(block: &[u8]) -> Option<Bc23Block> {
    let bytes = block_bytes::<BC23_BLOCK_BYTES>(block)?;
    let mut alpha = [0u8; BC1_BLOCK_BYTES];
    let mut color = [0u8; BC1_BLOCK_BYTES];
    alpha.copy_from_slice(&bytes[..BC1_BLOCK_BYTES]);
    color.copy_from_slice(&bytes[BC1_BLOCK_BYTES..BC23_BLOCK_BYTES]);

    Some(Bc23Block { alpha, color })
}

/// Decodes one BC1 block, including the three-colour transparent mode.
pub(crate) fn decode_bc1_block(block: &[u8]) -> [Rgba; BLOCK_PIXELS] {
    let Some(bytes) = block_bytes::<BC1_BLOCK_BYTES>(block) else {
        return [Rgba::BLACK; BLOCK_PIXELS];
    };

    decode_color_block(&bytes, false)
}

/// Which alpha plane a BC2 or BC3 block carries.
enum AlphaMode {
    /// BC2's explicit four-bit nibbles.
    Explicit,

    /// BC3's interpolated eight-bit ramp.
    Interpolated,
}

/// Decodes one BC2 block: explicit nibble alpha plus forced four-colour RGB.
pub(crate) fn decode_bc2_block(block: &[u8]) -> [Rgba; BLOCK_PIXELS] {
    decode_bc23_block(block, AlphaMode::Explicit)
}

/// Decodes one BC3 block: interpolated alpha plus forced four-colour RGB.
pub(crate) fn decode_bc3_block(block: &[u8]) -> [Rgba; BLOCK_PIXELS] {
    decode_bc23_block(block, AlphaMode::Interpolated)
}

/// Decodes a shared 16-byte block with the requested alpha plane.
fn decode_bc23_block(block: &[u8], mode: AlphaMode) -> [Rgba; BLOCK_PIXELS] {
    let Some(parts) = split_bc23_block(block) else {
        return [Rgba::BLACK; BLOCK_PIXELS];
    };
    let alphas = match mode {
        AlphaMode::Explicit => explicit_alphas(&parts.alpha),
        AlphaMode::Interpolated => decode_bc3_alpha(&parts.alpha),
    };

    decode_bc23_pixels(&parts, alphas)
}

/// Decodes the shared colour half and applies per-pixel alpha.
fn decode_bc23_pixels(parts: &Bc23Block, alphas: [u8; BLOCK_PIXELS]) -> [Rgba; BLOCK_PIXELS] {
    let mut pixels = decode_color_block(&parts.color, true);

    for (index, pixel) in pixels.iter_mut().enumerate() {
        pixel.alpha = alphas[index];
    }

    pixels
}

/// Decodes the shared BC1 colour block.
fn decode_color_block(
    block: &[u8; BC1_BLOCK_BYTES],
    force_four_color: bool,
) -> [Rgba; BLOCK_PIXELS] {
    let color0 = u16::from_le_bytes([block[0], block[1]]);
    let color1 = u16::from_le_bytes([block[2], block[3]]);
    let indices = u32::from_le_bytes([block[4], block[5], block[6], block[7]]);
    let first = decode_rgb565(color0);
    let second = decode_rgb565(color1);
    let palette = if force_four_color || color0 > color1 {
        four_color_palette(first, second)
    } else {
        three_color_palette(first, second)
    };
    let mut pixels = [Rgba::BLACK; BLOCK_PIXELS];

    for (index, pixel) in pixels.iter_mut().enumerate() {
        let shift = BC1_INDEX_BITS * index as u32;
        let selector = (indices >> shift) & BC1_INDEX_MASK;
        *pixel = palette[selector as usize];
    }

    pixels
}

/// Expands a BC1 16-bit endpoint to RGBA.
fn decode_rgb565(value: u16) -> Rgba {
    let red = expand_five((value >> RED_SHIFT) & RED_MASK);
    let green = expand_six((value >> GREEN_SHIFT) & GREEN_MASK);
    let blue = expand_five(value & BLUE_MASK);

    Rgba::rgb(red, green, blue)
}

/// Expands a five-bit channel to eight bits by repeating the top bits.
fn expand_five(value: u16) -> u8 {
    ((value << FIVE_BIT_SHIFT) | (value >> FIVE_BIT_REPLICATE)) as u8
}

/// Expands a six-bit channel to eight bits by repeating the top bits.
fn expand_six(value: u16) -> u8 {
    ((value << SIX_BIT_SHIFT) | (value >> SIX_BIT_REPLICATE)) as u8
}

/// Builds the four-colour BC1 palette.
fn four_color_palette(first: Rgba, second: Rgba) -> [Rgba; BC1_PALETTE_LEN] {
    [
        first,
        second,
        first.blend(second, BC1_NEAR_WEIGHT, BC1_FAR_WEIGHT, BC1_THIRD_DIVISOR),
        first.blend(second, BC1_FAR_WEIGHT, BC1_NEAR_WEIGHT, BC1_THIRD_DIVISOR),
    ]
}

/// Builds the three-colour BC1 palette with a transparent fourth slot.
fn three_color_palette(first: Rgba, second: Rgba) -> [Rgba; BC1_PALETTE_LEN] {
    [
        first,
        second,
        first.blend(second, BC1_HALF_WEIGHT, BC1_HALF_WEIGHT, BC1_HALF_DIVISOR),
        Rgba::BLACK,
    ]
}

/// Decodes the BC3 alpha plane.
fn decode_bc3_alpha(block: &[u8]) -> [u8; BLOCK_PIXELS] {
    let Some(bytes) = block_bytes::<BC1_BLOCK_BYTES>(block) else {
        return [u8::MAX; BLOCK_PIXELS];
    };

    let palette = alpha_palette(bytes[0], bytes[1]);
    let mut packed_bytes = [0u8; U64_BYTES];
    packed_bytes[..BC1_BLOCK_BYTES - BC3_ALPHA_ENDPOINT_BYTES]
        .copy_from_slice(&bytes[BC3_ALPHA_ENDPOINT_BYTES..]);

    let packed = u64::from_le_bytes(packed_bytes);
    let mut alphas = [u8::MAX; BLOCK_PIXELS];

    for (index, alpha) in alphas.iter_mut().enumerate() {
        let shift = BC3_ALPHA_INDEX_BITS * index as u32;
        let selector = ((packed >> shift) & BC3_ALPHA_INDEX_MASK) as usize;
        *alpha = palette[selector];
    }

    alphas
}

/// Builds the eight-entry BC3 alpha palette.
fn alpha_palette(first: u8, second: u8) -> [u8; BC3_PALETTE_LEN] {
    let mut palette = [0u8; BC3_PALETTE_LEN];
    palette[0] = first;
    palette[1] = second;

    if first > second {
        fill_six_step_alpha(&mut palette, first, second);
    } else {
        fill_four_step_alpha(&mut palette, first, second);
    }

    palette
}

/// Fills the six interpolated slots of the eight-bit alpha mode.
fn fill_six_step_alpha(palette: &mut [u8; BC3_PALETTE_LEN], first: u8, second: u8) {
    for (index, weight) in BC3_SIX_STEP_WEIGHTS.iter().enumerate() {
        let slot = BC3_ALPHA_INTERPOLATED_START + index;
        palette[slot] = blend_channel(
            first,
            second,
            weight.first,
            weight.second,
            BC3_SIX_STEP_DIVISOR,
        );
    }
}

/// Fills the four interpolated slots plus transparent and opaque entries.
fn fill_four_step_alpha(palette: &mut [u8; BC3_PALETTE_LEN], first: u8, second: u8) {
    for (index, weight) in BC3_FOUR_STEP_WEIGHTS.iter().enumerate() {
        let slot = BC3_ALPHA_INTERPOLATED_START + index;
        palette[slot] = blend_channel(
            first,
            second,
            weight.first,
            weight.second,
            BC3_FOUR_STEP_DIVISOR,
        );
    }

    palette[BC3_ALPHA_TRANSPARENT_INDEX] = 0;
    palette[BC3_ALPHA_OPAQUE_INDEX] = u8::MAX;
}

/// Expands one explicit BC2 alpha nibble.
fn explicit_alpha(bytes: &[u8], pixel: usize) -> u8 {
    let index = pixel / BC2_NIBBLES_PER_BYTE;
    let shift = (pixel % BC2_NIBBLES_PER_BYTE) as u32 * BC2_NIBBLE_BITS;
    let Some(byte) = bytes.get(index) else {
        return u8::MAX;
    };

    ((*byte >> shift) & BC2_ALPHA_MASK) * BC2_ALPHA_SCALE
}

/// Expands the sixteen explicit BC2 alpha nibbles.
fn explicit_alphas(bytes: &[u8]) -> [u8; BLOCK_PIXELS] {
    let mut alphas = [u8::MAX; BLOCK_PIXELS];

    for (index, alpha) in alphas.iter_mut().enumerate() {
        *alpha = explicit_alpha(bytes, index);
    }

    alphas
}

/// Mixes two 8-bit channels with explicit endpoint weights.
const fn blend_channel(
    first: u8,
    second: u8,
    first_weight: u16,
    second_weight: u16,
    divisor: u16,
) -> u8 {
    ((first as u16 * first_weight + second as u16 * second_weight) / divisor) as u8
}

/// Copies the first `N` bytes of a block, or returns `None` when short.
fn block_bytes<const N: usize>(data: &[u8]) -> Option<[u8; N]> {
    data.get(..N)?.try_into().ok()
}

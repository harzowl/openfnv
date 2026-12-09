//! Builder for synthetic DDS headers and payloads.

/// `DDS ` magic in little-endian file order.
const MAGIC: [u8; 4] = *b"DDS ";

/// Magic after a byte swap.
const SWAPPED_MAGIC: [u8; 4] = *b" SDD";

/// Fixed header size, excluding the magic.
const HEADER_SIZE: u32 = 124;

/// Pixel-format block size.
const PIXEL_FORMAT_SIZE: u32 = 32;

/// Flags every valid header carries.
const REQUIRED_FLAGS: u32 = 0x1007;

/// Mip-count flag.
const FLAG_MIPMAP_COUNT: u32 = 0x2_0000;

/// Pixel format declares alpha bits.
const DDPF_ALPHA_PIXELS: u32 = 0x1;

/// Pixel format carries a FourCC.
const DDPF_FOUR_CC: u32 = 0x4;

/// Pixel format carries RGB channel masks.
const DDPF_RGB: u32 = 0x40;

/// Caps advertises a complex resource.
const CAPS_COMPLEX: u32 = 0x8;

/// Caps advertises a texture.
const CAPS_TEXTURE: u32 = 0x1000;

/// Caps advertises mip levels.
const CAPS_MIPMAP: u32 = 0x40_0000;

/// Caps2 marks a cube map.
const CAPS2_CUBEMAP: u32 = 0x200;

/// Caps2 marks a volume texture.
const CAPS2_VOLUME: u32 = 0x20_0000;

/// Reserved `dwReserved1` words.
const RESERVED_WORDS: usize = 11;

/// Channel masks for an uncompressed layout.
pub struct Masks {
    /// Red channel mask.
    pub red: u32,

    /// Green channel mask.
    pub green: u32,

    /// Blue channel mask.
    pub blue: u32,

    /// Alpha channel mask; zero for layouts without alpha.
    pub alpha: u32,
}

/// R8G8B8A8 masks.
pub const RGBA_MASKS: Masks = Masks {
    red: 0x0000_00FF,
    green: 0x0000_FF00,
    blue: 0x00FF_0000,
    alpha: 0xFF00_0000,
};

/// B8G8R8A8 masks.
pub const BGRA_MASKS: Masks = Masks {
    red: 0x00FF_0000,
    green: 0x0000_FF00,
    blue: 0x0000_00FF,
    alpha: 0xFF00_0000,
};

/// B8G8R8 masks.
pub const BGR_MASKS: Masks = Masks {
    red: 0x00FF_0000,
    green: 0x0000_FF00,
    blue: 0x0000_00FF,
    alpha: 0,
};

/// R8G8B8 masks.
pub const RGB_MASKS: Masks = Masks {
    red: 0x0000_00FF,
    green: 0x0000_FF00,
    blue: 0x00FF_0000,
    alpha: 0,
};

/// Builder for a synthetic DDS file.
pub struct DdsBuilder {
    magic: [u8; 4],
    header_size: u32,
    flags: u32,
    width: u32,
    height: u32,
    mip_count: u32,
    pixel_format_size: u32,
    pixel_flags: u32,
    four_cc: [u8; 4],
    bits_per_pixel: u32,
    red_mask: u32,
    green_mask: u32,
    blue_mask: u32,
    alpha_mask: u32,
    caps: u32,
    caps2: u32,
    payload: Vec<u8>,
    big_endian: bool,
}

impl DdsBuilder {
    /// Starts a 4x4 DXT1 texture with no payload.
    pub fn new() -> Self {
        Self {
            magic: MAGIC,
            header_size: HEADER_SIZE,
            flags: REQUIRED_FLAGS,
            width: 4,
            height: 4,
            mip_count: 1,
            pixel_format_size: PIXEL_FORMAT_SIZE,
            pixel_flags: DDPF_FOUR_CC,
            four_cc: *b"DXT1",
            bits_per_pixel: 0,
            red_mask: 0,
            green_mask: 0,
            blue_mask: 0,
            alpha_mask: 0,
            caps: CAPS_TEXTURE | CAPS_MIPMAP,
            caps2: 0,
            payload: Vec::new(),
            big_endian: false,
        }
    }

    /// Sets the base dimensions.
    pub fn size(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self
    }

    /// Sets the mip count and advertises a complex mip chain.
    pub fn mips(mut self, count: u32) -> Self {
        self.mip_count = count;
        self.flags |= FLAG_MIPMAP_COUNT;
        self.caps |= CAPS_COMPLEX | CAPS_MIPMAP;
        self
    }

    /// Uses DXT1.
    pub fn bc1(mut self) -> Self {
        self.four_cc = *b"DXT1";
        self.pixel_flags = DDPF_FOUR_CC;
        self.clear_masks()
    }

    /// Uses DXT3.
    pub fn bc2(mut self) -> Self {
        self.four_cc = *b"DXT3";
        self.pixel_flags = DDPF_FOUR_CC;
        self.clear_masks()
    }

    /// Uses DXT5.
    pub fn bc3(mut self) -> Self {
        self.four_cc = *b"DXT5";
        self.pixel_flags = DDPF_FOUR_CC;
        self.clear_masks()
    }

    /// Uses an arbitrary FourCC.
    pub fn four_cc(mut self, four_cc: [u8; 4]) -> Self {
        self.four_cc = four_cc;
        self.pixel_flags = DDPF_FOUR_CC;
        self.clear_masks()
    }

    /// Uses an uncompressed layout.
    pub fn rgb(mut self, bits: u32, masks: Masks) -> Self {
        self.pixel_flags = DDPF_RGB
            | if masks.alpha == 0 {
                0
            } else {
                DDPF_ALPHA_PIXELS
            };
        self.four_cc = [0; 4];
        self.bits_per_pixel = bits;
        self.red_mask = masks.red;
        self.green_mask = masks.green;
        self.blue_mask = masks.blue;
        self.alpha_mask = masks.alpha;
        self
    }

    /// Sets the payload after the header.
    pub fn payload(mut self, payload: &[u8]) -> Self {
        self.payload = payload.to_vec();
        self
    }

    /// Writes a magic the reader must reject.
    pub fn bad_magic(mut self) -> Self {
        self.magic = *b"XXXX";
        self
    }

    /// Overrides the header size.
    pub fn header_size(mut self, size: u32) -> Self {
        self.header_size = size;
        self
    }

    /// Overrides the pixel-format size.
    pub fn pixel_format_size(mut self, size: u32) -> Self {
        self.pixel_format_size = size;
        self
    }

    /// Overrides the pixel-format flags.
    pub fn pixel_flags(mut self, flags: u32) -> Self {
        self.pixel_flags = flags;
        self
    }

    /// Overrides the flags.
    pub fn flags(mut self, flags: u32) -> Self {
        self.flags = flags;
        self
    }

    /// Overrides the caps.
    pub fn caps(mut self, caps: u32) -> Self {
        self.caps = caps;
        self
    }

    /// Marks the texture as a volume.
    pub fn volume(mut self) -> Self {
        self.caps2 |= CAPS2_VOLUME;
        self
    }

    /// Marks the texture as a cube map with the given face bits.
    pub fn cube_faces(mut self, faces: u32) -> Self {
        self.caps2 |= CAPS2_CUBEMAP | faces;
        self
    }

    /// Writes numeric fields in big-endian order and swaps the magic.
    pub fn big_endian(mut self) -> Self {
        self.big_endian = true;
        self.magic = SWAPPED_MAGIC;
        self
    }

    /// Produces the file bytes.
    pub fn build(self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER_SIZE as usize + 4 + self.payload.len());
        bytes.extend_from_slice(&self.magic);
        self.push_u32(&mut bytes, self.header_size);
        self.push_u32(&mut bytes, self.flags);
        self.push_u32(&mut bytes, self.height);
        self.push_u32(&mut bytes, self.width);
        self.push_u32(&mut bytes, 0);
        self.push_u32(&mut bytes, 0);
        self.push_u32(&mut bytes, self.mip_count);
        bytes.resize(bytes.len() + RESERVED_WORDS * 4, 0);
        self.push_u32(&mut bytes, self.pixel_format_size);
        self.push_u32(&mut bytes, self.pixel_flags);
        self.push_u32(&mut bytes, u32::from_le_bytes(self.four_cc));
        self.push_u32(&mut bytes, self.bits_per_pixel);
        self.push_u32(&mut bytes, self.red_mask);
        self.push_u32(&mut bytes, self.green_mask);
        self.push_u32(&mut bytes, self.blue_mask);
        self.push_u32(&mut bytes, self.alpha_mask);
        self.push_u32(&mut bytes, self.caps);
        self.push_u32(&mut bytes, self.caps2);
        self.push_u32(&mut bytes, 0);
        self.push_u32(&mut bytes, 0);
        self.push_u32(&mut bytes, 0);
        bytes.extend_from_slice(&self.payload);
        bytes
    }

    /// Returns all reserved bits to zero when changing to a FourCC layout.
    fn clear_masks(mut self) -> Self {
        self.bits_per_pixel = 0;
        self.red_mask = 0;
        self.green_mask = 0;
        self.blue_mask = 0;
        self.alpha_mask = 0;
        self
    }

    /// Writes one 32-bit field in the selected byte order.
    fn push_u32(&self, bytes: &mut Vec<u8>, value: u32) {
        if self.big_endian {
            bytes.extend_from_slice(&value.to_be_bytes());
        } else {
            bytes.extend_from_slice(&value.to_le_bytes());
        }
    }
}

impl Default for DdsBuilder {
    fn default() -> Self {
        Self::new()
    }
}

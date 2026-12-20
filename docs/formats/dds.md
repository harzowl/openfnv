# DDS textures

Fallout: New Vegas stores textures as DirectDraw Surface files, usually inside BSA archives. The reader in [`openfnv-formats-dds`](../../crates/openfnv-formats-dds/) parses the header, recognises the shipped pixel formats and computes mip offsets. The renderer uploads block data directly for ordinary textures; base mip levels also decode to RGBA8 for CPU composition such as FaceGen skin modulation.

## Header

The header is 128 bytes, little-endian.

| Offset | Size | Field                    |
| ------ | ---: | ------------------------ |
| 0x00   |    4 | signature `DDS `         |
| 0x04   |    4 | header size, 124         |
| 0x08   |    4 | flags                    |
| 0x0c   |    4 | height                   |
| 0x10   |    4 | width                    |
| 0x14   |    4 | pitch or linear size     |
| 0x18   |    4 | depth                    |
| 0x1c   |    4 | mip count                |
| 0x20   |   44 | reserved                 |
| 0x4c   |   32 | pixel format             |
| 0x6c   |    4 | caps                     |
| 0x70   |   16 | caps 2 to 4 and reserved |

The pixel format block starts at 0x4c: a 32-byte size, flags, a four-character code, the RGB bit count and four channel masks.

## Pixel formats

| Code   | Format                   |       Bytes per 4x4 block |
| ------ | ------------------------ | ------------------------: |
| `DXT1` | BC1                      |                         8 |
| `DXT3` | BC2                      |                        16 |
| `DXT5` | BC3                      |                        16 |
| `ATI1` | BC4                      |                         8 |
| `ATI2` | BC5                      |                        16 |
| 0      | Uncompressed true colour | `bit count / 8` per pixel |

The reader rejects an unknown four-character code. A zero code with a positive bit count that is a multiple of eight is treated as uncompressed.

## Mip levels

The payload follows the header. Each level is one block row after another. Width, height and depth halve per level and stop at one. A level's size is its block count times the block size, or width times height times bytes per pixel for uncompressed data. Offsets are cumulative from the start of the payload.

The declared mip count cannot exceed the number of levels the largest dimension allows, which is at most 32 because a `u32` dimension halves to one in at most 32 steps. A payload shorter than the computed total is rejected.

Level sizes and offsets use checked arithmetic. A width, height or depth whose size overflows or requires more bytes than the payload is rejected as truncated before the level table or payload copy is kept.

Cubemap `caps 2` bits do not add faces to the computed layout; the reader treats the payload as one mip chain and preserves any extra face bytes in `data()`. A `DX10` four-character code, which carries extended array and cubemap counts after the fixed header, is rejected as an unsupported format before the extension is read.

## Base pixel decoding

`Dds::decode_base_rgba8` decodes the base mip level to tightly packed RGBA8 without colour-space conversion. BC1 uses four-colour endpoints when the first endpoint is larger and the three-colour transparent mode otherwise; BC2 and BC3 force four-colour blocks and combine explicit or interpolated alpha with the colour block. BC3 alpha uses the eight-value and six-value modes from the endpoint ordering. Uncompressed 24-bit pixels expand to opaque RGBA and 32-bit pixels copy through. BC4, BC5 and other byte widths reject decoding as unsupported. Blocks past an odd edge dimension are not written outside the image.

## Reader

```rust
use openfnv::formats::dds::Dds;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let texture = Dds::open("texture.dds")?;

    for level in texture.levels() {
        let _pixels = &texture.data()[level.offset..level.offset + level.size];
    }

    let _size = (texture.width(), texture.height(), texture.mipmap_count());
    Ok(())
}
```

## Tests

Synthetic textures cover DXT1, DXT3, DXT5, ATI1, ATI2 and uncompressed data, mip offsets, base RGBA8 decoding for the supported colour formats and every rejection. Hardening tests cover absurd dimensions and depth, the 32-level mip boundary, cubemap trailing bytes, rejected `DX10` array headers, truncation at header and mip boundaries, mip-layout round-trips and seeded byte mutations. The env-gated real test takes the first DDS from a locally owned `Fallout - Textures.bsa` and parses it. No game data is committed.

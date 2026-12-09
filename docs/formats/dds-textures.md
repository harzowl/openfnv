# DDS textures and material references

## Overview

Base-game art is stored as DDS. The bulk of it is DXT1 (BC1) for opaque colour
and normal maps without gloss, and DXT5 (BC3) for colour with smooth alpha and
normal maps whose alpha carries gloss. DXT3 (BC2) appears in some UI and older
alpha art. Uncompressed 16/24/32-bit RGB(A) exists for UI and special cases, and
the reader also accepts six floating-point formats, but those are not the normal
world-art path.

The DDS container carries no colour-space flag and no material semantics. The
material decides what a texture means: which slot it occupies, whether it is
sampled as sRGB or linear, and whether its alpha is opacity or gloss. A loader
cannot infer that from the file alone.

The original engine's shader texture lookup also refuses textures that have no
mip chain. A world-art texture without mips is discarded and replaced with a
default. Mipmaps are therefore part of the data contract, not an optimisation we
may skip.

### Accepted DDS formats

The reader accepts compressed data through the pixel-format FourCC, and
uncompressed data through channel masks.

| File format | Equivalent | Block / pixel size | Typical use in the base game |
| --- | --- | --- | --- |
| `DXT1` | BC1 | 8 bytes per 4x4 block | Opaque colour, normal maps without gloss, glow maps |
| `DXT3` | BC2 | 16 bytes per 4x4 block | UI art and colour with hard / explicit alpha; occasional normal maps |
| `DXT5` | BC3 | 16 bytes per 4x4 block | Colour with smooth alpha, normal maps with gloss in alpha |
| Uncompressed 32-bit | A8R8G8B8 / X8R8G8B8 | 4 bytes per pixel | UI, generated and special textures |
| Uncompressed 24-bit | B8G8R8 | 3 bytes per pixel | Rare; accepted by the reader |
| Uncompressed 16-bit | A4R4G4B4, A1R5G5B5, R5G6B5 | 2 bytes per pixel | Rare; UI and legacy data |
| `R16F`, `G16R16F`, `A16B16G16R16F`, `R32F`, `G32R32F`, `A32B32G32R32F` | D3D9 float formats 111-116 | 2 or 4 bytes per channel | Render-target and special data, not world art |

`DXT2` and `DXT4` are not accepted. `DXT2` and `DXT4` are pre-multiplied-alpha
variants of BC2/BC3 and the original reader rejects them. A `DX10` extended
header is also not accepted: the reader only understands the D3D9-era header and
FourCC set above.

The base game's world art is overwhelmingly DXT1 and DXT5. DXT3 should be
supported because it exists, but the loader does not need to prefer it. Float
formats can be rejected with a clear "unsupported texture" path for the slice.

### Header rules the reader enforces

The reader is stricter than a general DDS loader. It requires:

- the `DDS ` magic, little-endian or byte-swapped;
- `dwSize == 124`;
- `dwFlags` containing `CAPS | HEIGHT | WIDTH | PIXELFORMAT` (`0x1007`);
- a pixel format that is either a known FourCC or uncompressed RGB(A) with
  16, 24 or 32 bits per pixel;
- `dwCaps` with either the complex bit or both the texture and mipmap bits;
- no volume texture (`dwCaps2` volume bit), and a cube map with all six faces
  present if the cube-map bit is set.

It ignores `dwPitchOrLinearSize` and derives the level sizes from the format and
the dimensions. It reads the mip count but only uses it when the caps say the
file is complex and mipmapped and the count is not one. A file that claims mips
but declares `dwMipMapCount == 1` is treated as a single level.

Uncompressed files are normalised to a canonical RGB or RGBA layout from the
channel masks. When the source has no alpha channel, the decoder expands the
pixels to RGBA anyway and forces alpha to 255.

Cube maps are relevant to the environment slot. The reader stores six faces,
each with its own mip chain. All six face bits must be present or the header is
rejected.

### How materials reference textures

There are two material paths in the base game.

**NIF statics and most world objects.** The lighting shader property owns a
linked texture-set block. The set stores an array of texture path strings, and
the engine binds six of them to the shader. The strings are data-relative paths
using backslashes; they are resolved through the normal asset source (loose file
first, then archive) and are case-insensitive. `.dds` is the base-game format.

The texture-set block stores a count followed by that many strings. The shipped
game uses six; the reader tolerates other counts, but the material contract is
the first six slots. The lighting property also has a per-material array of six
bound textures, so a texture set can be shared and a material can override or
drop individual slots.

**Landscape.** The landscape texture record (`LTEX`) points at a texture-set
record (`TXST`). That record has six texture fields, `TX00` through `TX05`. The
engine prepends `Data\Textures\` to those paths before resolving them. Landscape
materials expect a diffuse and a normal texture (the loader warns when either is
missing) and explicitly disable specular, so the normal map's alpha is not used
for gloss on terrain.

The two paths use different slot orders because the ESM fields predate the
shader slot enum. The mapping is:

| Shader use | NIF texture-set index | `TXST` field | Colour space | Alpha meaning |
| --- | --- | --- | --- | --- |
| Base / diffuse colour | 0 | `TX00` | sRGB | Opacity |
| Normal / gloss | 1 | `TX01` | Linear | Gloss / specular strength |
| Glow / emissive | 2 | `TX03` | sRGB | Per-material; usually unused |
| Height / parallax | 3 | `TX04` | Linear | Unused |
| Environment cube map | 4 | `TX05` | sRGB | Unused |
| Environment mask | 5 | `TX02` | Linear | Unused |
| Specular | 6 | none | Rare; treat as linear data unless a colour map is confirmed | Unused in the base-game world path |

Slot 2 is overloaded for characters: skin and hair layers use the same index as
glow. For the slice's terrain and statics it is the glow/emissive map. Slot 6
does not exist in `TXST`; the base game puts specular strength in the normal
map's alpha, so a separate specular map is rare. If one appears, treat it as
optional.

There is no dedicated opacity texture slot. Per-pixel opacity comes from the
base colour map's alpha channel, gated by the material's alpha flags (opaque,
alpha test, or alpha blend). The normal map's alpha is gloss, not opacity. A
shader that needs both uses DXT5: colour alpha for opacity, normal alpha for
gloss.

Some materials do not use the lighting shader at all. The no-lighting shader
has a single base texture and is used for self-illuminated and effect meshes.
Older or special geometry can still carry a legacy texturing property with
separate Base, Dark, Detail, Gloss, Glow, Bump, Normal, Parallax, Decal and
Shader maps. The slice can treat the lighting shader with its six-slot set as
the main path and fall back to a neutral material for anything else.

### Alpha conventions

- **DXT1 colour**: one-bit alpha is possible in the three-colour block mode, but
  most opaque art uses the four-colour mode and treats the texture as opaque.
  Do not infer opacity from DXT1 unless the material's alpha flags ask for it.
- **DXT3 colour**: explicit four-bit alpha, good for hard-edged masks and UI.
  It is not the preferred format for smooth gradients.
- **DXT5 colour**: eight-bit interpolated alpha, used for foliage, fences,
  decals, cloth, and anything with a soft edge.
- **DXT5 normal**: RGB is the tangent-space normal, alpha is gloss. The engine
  detects a gloss-capable normal map by the texture format (DXT3, DXT5, or
  uncompressed RGBA); DXT1 normal maps are treated as having no gloss.
- **DXT3 normal**: possible and detected as gloss-capable, but DXT5 is the norm
  because the alpha gradient is smoother.
- **Uncompressed colour**: alpha is whatever the file provides; 24-bit and
  X8R8G8B8 have no usable alpha.

The alpha value is always linear, even when the RGB channels are sRGB. Hardware
sRGB decode does not touch alpha, so an opacity mask in a colour map is usable
without a gamma conversion.

### sRGB handling

DDS itself has no sRGB flag. The original engine's D3D9 pipeline samples the
stored bytes directly; the shader and render-state code does not set an sRGB
sampler or an sRGB write enable. In other words, the original is a gamma-space
renderer: colour art is authored in sRGB and consumed as-is, while normal,
gloss, height, and mask data are authored as linear values.

That gives a simple classification for our loader:

- **sRGB**: base/diffuse colour, glow/emissive, environment cube maps.
- **Linear**: normal, gloss (in normal alpha), height, environment mask, and any
  scalar specular mask.
- **Always linear**: alpha, regardless of the RGB colour space.

For Bevy, tag the sRGB group with an sRGB texture format and the linear group
with an UNORM format. Do not tag normal maps as sRGB; doing so bends the normals
and produces visibly wrong lighting. Do not gamma-correct alpha.

### Sampler addressing

NIF UVs routinely leave `[0, 1]` and expect the texture to tile. Use repeat
addressing on every axis; the engine default clamps, which smears the edge texel
rows and columns across the surface. The slice sets repeat for U, V, and W.

This is the correct modern interpretation of the data, but it is not a
byte-for-byte reproduction of the original gamma-space lighting. If exact
parity of the original's contrast and highlight response matters later, add a
global gamma-space toggle that samples colour maps as linear and writes without
sRGB encoding. That is a rendering decision, not a texture-format decision.

### Mipmaps

The original engine reads the chain from the file and does not generate one for
world art. Its shader texture lookup checks the number of mip levels and rejects
a texture with one level or fewer, logging that the texture has no mipmaps and
will not be used. The material then falls back to a default texture.

Consequences for the loader:

- Preserve the full chain from the DDS. Do not discard or regenerate it when it
  is present.
- Treat `dwMipMapCount == 1` as no mips, even if the caps advertise mipmapping.
- Base-game world art typically has a complete chain down to 1x1. UI textures
  are the exception and can legitimately omit mips.
- For robustness with modded data, generate a chain when it is missing and log a
  warning. Do not silently sample a mip-less texture, because that is where the
  original engine's behaviour diverges most visibly (shimmer and aliasing).

## Required data

The DDS parser and decoder need to retain:

- width and height;
- mip count and, per level, the byte range and dimensions;
- face count (1 or 6) and the face order;
- the source format: BC1, BC2, BC3, or an uncompressed layout with masks and
  bits per pixel;
- whether the source has alpha;
- for cube maps, whether all six faces were present.

The material loader needs to retain:

- the texture-set path strings, in slot order;
- the slot mapping for the material path (NIF order or `TXST` order);
- the material's alpha mode (opaque, test, blend) so the colour alpha is used
  correctly;
- the normal map's gloss capability, derived from its format;
- a "use" tag per texture so sRGB and linear sampling are chosen at upload, not
  guessed by the file name;
- the environment slot's cube-map requirement.

The engine should cache decoded textures by normalised asset path plus use. The
same file can legitimately be requested as both colour and data in different
materials, and those need different GPU formats. The cache key must include the
use, or the upload must happen twice with the correct formats.

## Minimal decode path for the slice

1. Resolve the path through the asset source (loose file first, then archive) and
   read the whole file or a bounded range.
2. Parse the 128-byte header: magic, size, flags, dimensions, mip count, pixel
   format, caps.
3. Reject anything the original reader rejects, with a clear error: bad magic or
   size, missing required flags, unknown FourCC, unsupported bit depth, volume
   texture, or an incomplete cube map.
4. Build the level table. For BC1 use 8 bytes per 4x4 block; for BC2 and BC3 use
   16. The block count is `max(1, ceil(width / 4)) * max(1, ceil(height / 4))`.
   Each subsequent level halves the dimensions with a floor of one. For
   uncompressed formats use the row pitch derived from the bit depth.
5. Decode to RGBA8:
   - **BC1**: two RGB565 endpoints, four interpolated colours, 2-bit indices per
     pixel. Implement the three-colour plus transparent mode for the case where
     the first endpoint is not greater than the second.
   - **BC2**: eight bytes of explicit 4-bit alpha followed by a BC1 colour
     block. The colour block always uses the four-colour mode.
   - **BC3**: eight bytes of interpolated alpha (two endpoints and 3-bit
     indices) followed by a BC1 colour block, again in four-colour mode.
   - **Uncompressed**: extract each channel through its mask and shift, expand
     to eight bits, and force alpha to 255 when there is no alpha mask.
6. Keep every decoded mip level. Do not regenerate the chain.
7. Hand the result to the engine with a use tag. The engine chooses an sRGB
   format for colour/glow/environment and a linear format for normal/gloss,
   height, and environment mask. Alpha stays linear.
8. Cache by `(normalised path, use)`.

On PC the original renderer could hand the compressed blocks straight to D3D9,
so the GPU did the block decode. Decoding to RGBA8 on the CPU is our portability
choice and is the simplest path for the slice. If memory or upload cost becomes a
problem, the formats crate can return the original BC1/BC3 blocks and the engine
can upload them as compressed GPU textures; the material contract does not
change.

A neutral shape for the formats crate, which must stay Bevy-free:

```rust
pub enum DdsFormat {
    Bc1,
    Bc2,
    Bc3,
    Rgba8,
    Bgra8,
    Bgr8,
    Rgb8,
    // 16-bit and float layouts only if the slice needs them
}

pub struct DdsImage {
    pub width: u32,
    pub height: u32,
    pub faces: u8,
    pub format: DdsFormat,
    pub levels: Vec<DdsLevel>,
}

pub struct DdsLevel {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>, // packed source bytes
}

impl DdsImage {
    pub fn decode_rgba8(&self) -> Vec<DecodedLevel>;
}
```

The engine owns the use enum and the colour-space decision:

```rust
pub enum TextureUse {
    Colour,
    NormalGloss,
    Glow,
    Height,
    Environment,
    EnvironmentMask,
    Specular,
}
```

## Edge cases

- **Mip count of one**: treat as no mips even if the caps claim otherwise. This
  is the classic "header says one mip, data has none" failure.
- **Missing mips on a world-art texture**: the original rejects it. Log and fall
  back, or generate a chain as a robustness measure; never silently accept it.
- **DXT1 three-colour mode**: some colour maps and cutouts use one-bit alpha.
  Implement the transparent index correctly.
- **Normal map alpha**: never use it as opacity. On terrain it is ignored
  because specular is disabled; on statics it is gloss.
- **Colour map alpha in an sRGB texture**: alpha is linear; do not gamma-correct
  it.
- **DXT2 / DXT4**: reject. They are pre-multiplied variants the original cannot
  read.
- **DX10 header**: reject. The original only understands the D3D9 header.
- **Volume textures**: reject.
- **Incomplete cube map**: reject. Environment maps require six faces.
- **Non-multiple-of-four dimensions**: valid. Clamp the partial block at the
  right and bottom edges. Do not assume power-of-two sizes.
- **Non-power-of-two textures**: valid for D3D9 and for the slice. Keep them.
- **Case and separator variants in texture paths**: normalise once through the
  asset layer. A NIF may store `Textures\...`, `textures\...`, or a path without
  the prefix; `TXST` paths are relative to `Data\Textures\`. Do not create
  duplicate cache entries for the same file.
- **Missing texture**: use the engine's default error colour, neutral normal,
  and black glow. Missing textures are routine in modded data.
- **Shared texture set with a per-material override**: the material's bound
  texture array is authoritative for what is actually sampled.
- **Legacy texturing property**: handle it as a fallback material rather than
  failing the mesh.
- **Float formats**: not world-art colour. Reject or route to a debug path.
- **Slot 2 on characters**: skin/hair, not glow. Do not assume every mesh is a
  static.
- **Slot 6**: rare. `TXST` has no field for it. Do not fail if it is absent.

## Open questions

- Exact format counts per archive were not gathered in this pass because the
  game data directory was not available. The accepted set comes from the
  original reader; the DXT1/DXT5 dominance comes from the art conventions and
  public modding documentation. A later archive scan can publish exact numbers.
- The original is a gamma-space renderer, but the exact lighting response is
  shader-dependent. Tagging colour maps as sRGB in Bevy is the right data
  interpretation, not necessarily a pixel-perfect parity choice. Treat parity of
  the gamma-space look as a separate rendering decision.
- Whether any shipped world art uses DXT3 normal maps rather than DXT5. The
  engine accepts both; the art convention is DXT5 for smooth gloss.
- The non-PC block decoder in the original does not visibly implement BC1's
  three-colour transparent mode, but the PC D3D9 path does. Our decoder should
  implement the full BC1 specification.
- The precise semantics of slot 6 in Fallout: New Vegas. It is rare and absent
  from `TXST`; the normal-map alpha is the normal gloss path.
- Environment maps are loaded as cube maps by the material lookup, but a modded
  set could point the slot at a 2D texture. The slice can require a cube map and
  log a fallback for anything else.

## Sources

- Microsoft, *DDS_HEADER structure* — header fields, flags, caps, cube-map and
  volume bits.
  <https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-header>
- Microsoft, *DDS_PIXELFORMAT structure* — FourCC, RGB masks, alpha flag, and
  the non-standard D3DFORMAT-as-FourCC convention.
  <https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-pixelformat>
- Microsoft, *DDS Texture Example* — per-level size formula for compressed
  textures.
  <https://learn.microsoft.com/en-us/windows/win32/direct3ddds/dds-file-layout-for-textures>
- Microsoft, *Texture Block Compression in Direct3D 11* — BC1/BC2/BC3 block
  sizes and their D3D9 DXT equivalents.
  <https://learn.microsoft.com/en-us/windows/win32/direct3d11/texture-block-compression-in-direct3d-11>
- GECK Wiki, *DDS* — compression choices and mipmap guidance for the Gamebryo
  Fallout tools.
  <https://geckwiki.com/index.php?title=DDS>
- Shrine of Kynareth, *DDS files and alpha channels* — colour alpha as
  transparency, normal alpha as gloss, DXT1 versus DXT5 usage.
  <https://www.shrine-of-kynareth.de/dds-files-and-alpha-channels>
- Behaviour cross-checked against the original engine.

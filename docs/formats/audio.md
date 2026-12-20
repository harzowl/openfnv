# Audio and dialogue voice

Fallout: New Vegas ships Ogg Vorbis, WAV and MP3 audio in its BSA archives and loose
data folders. [`openfnv-formats-audio`](../../crates/openfnv-formats-audio/) decodes
those containers into interleaved floating-point PCM, and
[`openfnv-audio`](../../crates/openfnv-audio/) owns mixing and output. `cpal` is the
device adapter; a null sink provides the same contract for headless runs.

## Containers

`decode` inspects the container magic before choosing a decoder:

- `OggS` decodes Ogg Vorbis through `lewton`.
- `RIFF` with a `WAVE` form type decodes PCM integer or IEEE float WAV through
  `hound`. Integer samples are normalized by their full-scale bit depth.
- `ID3` or an MPEG frame sync decodes MP3 through `nanomp3`, the safe pure-Rust
  minimp3-compatible decoder. `minimp3` itself pulls the unpatched
  `slice-ring-buffer` advisory, so the safe port keeps the same output inside the
  decoder seam.

A decoded buffer carries a non-zero sample rate and channel count, with complete
interleaved frames only. Unknown or malformed containers return an error rather than
panicking.

## Dialogue response records

`INFO` responses store per-line response data in a 24-byte `TRDT` subrecord followed by
`NAM1` text. The public record layout places:

| Offset | Size | Field                     |
| ------ | ---: | ------------------------- |
| 0x00   |    4 | emotion type (`u32`)      |
| 0x04   |    4 | emotion value (`i32`)     |
| 0x08   |    4 | unused                    |
| 0x0c   |    1 | response number           |
| 0x0d   |    3 | unused                    |
| 0x10   |    4 | voice sound form, or zero |
| 0x14   |    1 | response flags            |
| 0x15   |    3 | unused                    |

`SNAM` and `LNAM` in the response collection name the speaker and listener idle
animations; they are not voice sound forms. `NAM1` lines without a `TRDT` payload default
to neutral response data.

## Voice file naming

Voice clips live under `sound\voice\<plugin>\<voice type>\` in the voice archive. The
file name is built from:

- the owning quest's lowercase editor ID;
- an underscore and the first 20 characters of the topic's lowercase editor ID;
- an underscore, the response `INFO` object ID as eight lowercase hexadecimal digits;
- an underscore, the one-based response number, and `.ogg`.

The companion `.lip` file has the same path with the extension changed. The folder name
is the lowercase editor ID of the speaker's `VTYP` record; the player uses the race's
male or female default voice. For example, Doc Mitchell's first VCG01 line resolves to
`vcg01_vcg01docmitchelltopi_00105562_1.ogg` in his unique voice type folder.

## Lip-sync files

A `.lip` file starts with a 12-byte little-endian header: a version word (retail uses
version 1), the declared uncompressed size and a flags word. Bit 0 of the flags means
the remaining payload uses zero-run compression: a non-zero byte is a literal value, a
zero byte is followed by a little-endian `u16` count of zero bytes to append.

The decompressed payload starts with a `u32` frame count and a signed `i32` timing value
used by the voice-completion fade, followed by 30 Hz frames. Each frame is 16
little-endian `f32` phoneme weights (Aah, BigAah, BMP, ChJSh, Dst, EEE, Eh, FV, I, K, N,
Oh, OohQ, R, Th, W) followed by 17 modifier weights. Sampling interpolates adjacent
frames and returns silence past the final frame. The game's three dialogue head
exaggeration settings scale modifier entries 14, 15 and 16; the decoder keeps raw
weights, and applying those settings is tracked by `TODO(#529)`.

The opening host advances multi-response response records one line at a time when
each voice clip drains, updating subtitle text and resolving that response number's
voice and lip asset. It publishes every sampled phoneme weight on the rendered speaker
face. The renderer matches those channels against the companion FaceGen `.tri`
differential morph labels (including the `Eee` to `Ee` and `Bmp` to `BMP` aliases) and
applies the scaled per-vertex deltas to head and mouth meshes before skinning and
recomputes the morphed vertex normals from the mesh triangle indices. The
jaw-open scalar remains a fallback for meshes without a `.tri` sidecar.

## Mixer and playback

The mixer keeps category gains for master, footsteps, voice, effects, music and radio,
applies primary and secondary gains, resamples voice buffers linearly on the output
clock and mixes into the output channel layout. Native output requests a callback
period of at least 2048 frames and scales with the sample rate to cover roughly 40 ms,
clamped to the device's supported buffer range, so scheduler jitter does not produce
underruns; devices that reject a fixed buffer fall back to their default buffer. Native
output failure falls back to the null sink. Dialogue playback starts the active line's
voice clip when the line changes and stops it when the line or conversation ends.

`TODO(#418)`: the full retail category defaults, internal 7.1 bus, attenuation,
virtualisation, reverb sends, cache policy and non-linear resampler remain open. The
opening slice uses voice-category playback and the null-sink fallback.

## Tests

Synthetic WAV fixtures cover integer and float decoding and partial-frame trimming.
Rejection tests cover unknown magic and truncated containers. Env-gated retail tests
decode a shipped voice Ogg and MP3 track when the game data directory is available.
Mixer tests cover category gains, voice start/stop, linear resampling and loops; host
tests cover null-sink playback and replacement. Lip-sync tests cover uncompressed and
zero-run compressed streams, interpolation, truncation, size bounds and non-finite
weights; an env-gated retail test decodes Doc Mitchell's first VCG01 lip clip and checks
its frame count and peak phoneme and modifier weights.

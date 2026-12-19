# 0017 Choose the audio and video implementation

- **Status:** Accepted
- **Date:** 2026-12-19

## Context

The PC build's audio path is DirectSound 8 plus the game's own mixer, and its
movie path is Bink 1. Neither is FMOD. The research in
[#10](https://github.com/harzowl/openfnv/issues/10) inventories the mixer
behaviour, the sound and music records, dialogue voice and lip-sync paths,
acoustic spaces, radio, and the Bink movie path. This decision fixes the
implementation boundary those behaviours will use.

The project is GPL-3.0-or-later and the dependency allowlist is in
`deny.toml`. The target graph already reserves `openfnv-formats-audio` for
decoding and `openfnv-audio` for the cpal-backed mixer and playback host.

## Decision

### Audio mixer and output

- `openfnv-audio` owns the mixer and the output adapter. It mixes in project
  code and renders into a channel layout of up to 7.1; a stereo device is a
  downmix destination, not a reduced mixer model.
- `cpal` is the only device-output dependency. Linux uses cpal's default host
  for the available ALSA, PulseAudio or PipeWire backend; Windows uses WASAPI.
  A null sink implements the same sink contract for headless and CI runs.
- The mixer owns the six voice categories with their secondary gains, dialogue
  ducking and fade controls, distance attenuation and virtualisation, acoustic
  space reverb sends, media scheduling, and the bounded sound cache. Decoders
  and the device sink do not own those rules.
- A voice, music track, radio track or UI sound enters through the same mixer
  contract. Movie audio uses its own stream path because the original bypasses
  `BSAudioManager`; whether the master volume controls that stream is determined
  by the retail capture described below.

### Decoders

- `openfnv-formats-audio` exposes decode seams for the shipped formats:
  - Ogg Vorbis through `lewton` (MIT/Apache-2.0).
  - WAV/PCM through `hound` (Apache-2.0).
  - MP3 through `nanomp3` (MIT OR Apache-2.0), a safe pure-Rust port of
    `minimp3` with matching output. `minimp3` pulls the unpatched
    `slice-ring-buffer` double-free advisory, so the decoder seam uses the
    compatible safe port while keeping the same allowlisted licence terms.
- These choices stay within the existing licence allowlist. `symphonia` is not
  selected: its MPL-2.0 licence would require a separate allowlist decision.
  If `lewton`'s maintenance state blocks a necessary fix, replacing it is a
  decoder-level change behind the same seam.
- Bink 1 video and DCT Bink Audio use `infinitier_bik_decoder`
  (GPL-3.0-or-later, crates.io). The installed base-game intro has the Bink 1
  `BIKi` signature; its audio coding variant and every shipped movie still
  need a private header capture before #530 relies on the decoder. FFmpeg is a
  development oracle only and is not shipped.
- `.lip` files are not audio decoder input. They stay in the dialogue and face
  animation path, alongside the voice sound they accompany.

### Movie player

- The movie path is a separate player seam behind the renderer and host. It
  decodes Bink frames and audio, presents frames through the renderer with
  letterbox or stretch behaviour, and exposes the script-facing playback state
  of `PlayBink` under #530.
- Playback controls the game clock and audio categories according to the
  scripted flags and the retail captures. The movie does not run through the
  ordinary sound scheduler.

### Capture and tolerance

- Private oracle captures route retail audio into a virtual sink and record
  that sink alongside script and state traces. They never play to the desktop
  and are not committed. Raw captures stay outside the repository.
- Committed tests use synthetic PCM and generated decoder fixtures to check
  mixer arithmetic, category gains, attenuation, virtualisation, loop points,
  fades, scheduling, cache eviction and resampling deterministically. They do
  not require game assets.
- Audio comparison is against envelope, spectrum and timing, not sample-exact
  waveform equality. The initial acceptance tolerances are:
  - event start and stop within one 20 ms analysis frame;
  - steady-state RMS gain within 1 dB;
  - octave-band energy within 1.5 dB;
  - fade and ducking envelope timing within 20 ms;
  - channel balance within 1.5 dB.
    Tolerances may be tightened when a capture supports it; they are not widened
    silently.
- Device and driver sample-rate conversion, buffer latency, output-device
  quantisation and floating-point noise below -90 dBFS are permitted platform
  differences, with latency compensated before comparison. Asset choice, loop
  and cutoff points, category routing and gains, attenuation and virtualisation
  transitions, reverb tail structure, voice completion timing and game-clock
  effects are parity claims and are not waived.
- Movie captures use a fixed output mode and known aspect ratio. The capture
  matrix is the one in #10: voice/music ducking, each category slider, acoustic
  spaces, distance/panning/channel layout, radio and media transitions,
  missing-asset behaviour and each scripted movie flag combination.

## Alternatives

- **`kira`, `rodio`, `oddio` or `bevy_audio` as the mixer.** They are useful
  stereo playback libraries but do not provide the retail mixer's categories,
  7.1 layout, EAX-style environments, distance quantisation or cache and
  virtualisation rules.
- **`symphonia` for all compressed formats.** It is maintained and broad, but
  adds MPL-2.0 to the allowlist and duplicates the cpal output seam's decoding
  needs. The per-format crates defer that licence choice until a concrete gap
  requires it.
- **Bink SDK.** Proprietary, per-product licensing is incompatible with the
  project's distribution.
- **FFmpeg wrappers at runtime.** WTFPL wrappers are outside the allowlist and
  would add a system library dependency; FFmpeg stays an oracle.

## Consequences

- The audio implementation creates `openfnv-formats-audio` and `openfnv-audio`
  when their first code lands; no crate is added by this decision alone.
- The current dependency allowlist stays unchanged. Adding a git-only Bink
  decoder, MPL-2.0 decoder or FFmpeg runtime dependency later requires a new
  decision and allowlist change.
- #418 implements the mixer, records, playback state and commands; #530
  implements the movie player and opening movie; #37 remains the owner of the
  decoder and tolerance decisions above.
- Until those implementations land, the opening uses subtitles without voice
  playback, lip sync or movie playback, with the tracked deferrals already
  recorded in #529 and #530.

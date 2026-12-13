# Audio and video middleware replacement

OpenFNV must reproduce the retail game's audio and video behaviour without linking its middleware. The PC 1.4.0.525 build does not link FMOD. Its audio path is DirectSound 8 plus the game's own `BSAudio` mixer; its video path is Bink 1. This page inventories both paths, evaluates replacement crates and licences, and fixes the capture points that decide parity.

The reference readings below are hypotheses until the retail oracle or public documentation confirms them, as required by the [reference policy](../parity/reference.md). Raw captures, saves and game assets stay outside the repository, per the [oracle rules](../parity/oracle-runs.md).

## Decision this unblocks

Replace the backend, keep the behaviour:

- OpenFNV owns an audio mixer and a movie player behind stable seams. Output, decoding and file lookup are adapters, not the design.
- Do not adopt FMOD or the Bink SDK. Neither is present in the PC build or compatible with the project's distribution model.
- Use `cpal` for device output, a project-owned mixer for the `BSAudioManager` behaviour, per-format decoders for assets, and a pure-Rust Bink 1 decoder for movies. FFmpeg is an oracle and validation tool, not the shipping decoder.
- `kira`, `rodio`, `oddio` and `bevy_audio` are useful components, but none is a drop-in replacement for `BSAudioManager`. They mix in stereo, and they lack the game's 7.1 output, EAX-style environment reverb, distance-quantised attenuation and cache/priority rules.
- Any MPL-2.0 or WTFPL dependency needs an explicit licence decision before it enters the graph. The current allowlist does not include either.

This unblocks the audio crate interface, the movie-player crate, the decoder boundary, and the licence ADR needed before a decoder is chosen.

### The FMOD premise

The ticket names FMOD, but the PC build does not use it. The reference's Windows audio object creates `IDirectSound8` with `DirectSoundCreate8`, creates a primary buffer, and runs the game's own software mixer above it (reference: `BSWin32Audio` and `BSAudioManager`; [reference policy](../parity/reference.md)). The retail credits list Bink Video, Gamebryo, FaceGen, FaceFX, Havok and SpeedTree, but not FMOD ([credits](https://fallout.wiki/wiki/Fallout:_New_Vegas_Credits)). PCGamingWiki lists DirectSound as the audio middleware ([PCGamingWiki](https://www.pcgamingwiki.com/wiki/Fallout:_New_Vegas)). I found no FMOD API, FMOD result type or FSB bank path in the reference.

So the replacement target is not an FMOD API. It is the observable behaviour of the DirectSound-backed mixer. If another SKU uses FMOD, that SKU is outside this ticket.

## Method and sources

- Reference readings establish what the original does; they are named by subsystem, not by address or file layout. They remain hypotheses until the oracle or public documentation confirms them ([parity rules](../parity/README.md)).
- Format facts come from the Fallout New Vegas record documentation ([fopdoc](https://tes5edit.github.io/fopdoc/FalloutNV/Records.html)) and the Creation Kit reference ([Sound](https://fallout.wiki/wiki/Resource:Creation_Kit/Sound), [Music Type](https://fallout.wiki/wiki/Resource:Creation_Kit/Music_Type)).
- Crate versions and licences were read from crates.io and docs.rs on 2026-12-13. The project allowlist is in [`deny.toml`](../../deny.toml).

## Audio surface inventory

### Backend and ownership

The PC backend is DirectSound 8. `BSWin32Audio` creates the device, sets cooperative level, reads device capabilities, creates a primary buffer, and creates a listener object. `BSAudioManager` owns the sound list, the cache, the message queues, the update threads and the mix state (reference: `BSWin32Audio`, `BSAudioManager`). The game supplies its own mixer, attenuation, reverb send and virtualisation; DirectSound supplies the device and buffers.

The reference exposes a fixed update thread and a multi-thread mode. Movie playback toggles that mode and pauses world sounds while a movie runs (reference: `BGSMoviePlayer`). This is observable as a change in when sounds start, pause and resume, not only as a change in loudness.

### Sound banks and assets

There are no FMOD-style FSB sound banks in the PC build. A "bank" here is three things:

- the BSA archive that holds the assets, such as `Fallout - Sound.BSA` ([PCGamingWiki](https://www.pcgamingwiki.com/wiki/Fallout:_New_Vegas));
- the plugin records that name the assets: `SOUN` for sounds, `MUSC` for music, `ASPC` for acoustic spaces and `MSET` for media sets ([fopdoc records](https://tes5edit.github.io/fopdoc/FalloutNV/Records.html));
- the runtime cache, which holds decoded or loaded sounds and evicts by size and priority (reference: `BSAudioManager`).

The loader handles `.ogg`, `.mp3` and `.wav`. Music file lists are built from `.mp3`; the Ogg stream path accepts `.ogg`, `.mp3` and `.wav` names; the radio has explicit missing-asset fallbacks to `.wav` (reference: `BGSMusicType`, `BSWin32GameSound`, `FalloutAudioMedia`). The Creation Kit notes that `PlaySound` does not work on ambient sounds made of `.ogg` or `.mp3` files, which is a script-facing quirk rather than a decoder rule ([PlaySound](https://geckwiki.com/index.php/PlaySound)). The exact asset-to-codec mapping per category is an open question.

The cache is bounded. `iAudioCacheSize` sets its size, `iMaxSizeForCachedSound` excludes large sounds, and `bEnableAudioCache` turns it off. UI sounds and a small set of weapon/impact sounds are precached during initialisation (reference: `BSAudioManager`). The cache is the closest thing the original has to a sound bank: it is a priority-ordered working set, not an authored container.

### Sound record model

A `SOUN` record carries the sound's file name and playback data ([fopdoc SOUN](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SOUN.html)):

| Subrecord | Meaning |
| --- | --- |
| `EDID` | Editor ID |
| `OBND` | Object bounds |
| `FNAM` | Sound file name |
| `RNAM` | Random chance percentage |
| `SNDD` or `SNDX` | Sound data |
| `ANAM` | Five attenuation points |
| `GNAM` | Reverb attenuation control |
| `HNAM` | Priority |

`SNDD` carries minimum attenuation distance (a byte multiplied by 5), maximum attenuation distance (a byte multiplied by 100), frequency adjustment percentage, flags, static attenuation in centibels, stop and start time, five attenuation points, reverb attenuation control and priority. `SNDX` is the shorter variant without the curve, reverb and priority fields. The flags are ([fopdoc](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SOUN.html)):

- random frequency shift, random play, environment ignored, random location;
- loop, menu sound, 2D, 360 LFE, dialogue sound;
- envelope fast, envelope slow, 2D radius, mute when submerged, start at random position.

The Creation Kit reference explains the intended behaviour ([Sound](https://fallout.wiki/wiki/Resource:Creation_Kit/Sound)): minimum distance is the inner radius at full static attenuation; maximum distance is the outer radius at minimum volume before cutoff; static attenuation is the maximum volume relative to the file; the five-point curve defaults to logarithmic falloff; reverb attenuation controls the send; priority decides which sound is cancelled when memory is short. Menu sounds bypass reverb and force 2D; environment-ignored sounds bypass the reverb send; 2D radius keeps 3D positioning and radii but forces 2D playback, for stereo files; mute-when-submerged mutes the sound when the listener is underwater.

### Playback voice model

A sound instance is a `BSGameSound` controlled by a `BSSoundHandle`. The handle holds an ID, an assumed state and a success flag. The sound holds (reference: `BSGameSound`):

- playback and modifier flags, duration, loop start and end, start and stop times;
- static, reverb, system, distance and fader attenuation components;
- current volume, frequency, frequency variance and sample rate;
- minimum and maximum distance, distance to listener, environment type;
- position, beam end and the object it follows;
- priority, synchronisation start time and cleanup delay;
- completion and played callbacks.

The public handle API exposes play, pause, stop, fade in, fade out, release, seek, set volume, set frequency, set frequency variance, set balance, set position, set orientation, set beam end, set min/max distance, set attenuation curve, set reverb attenuation, follow an object, follow the listener, set priority and set callbacks ([reference: `BSAudio`/`BSSoundHandle`](../parity/reference.md)). These are the behaviours the replacement must expose to game code, even if the Rust API groups them differently.

A sound beyond its maximum distance is made virtual rather than mixed: the update checks distance against maximum distance and toggles the virtual flag. It becomes audible again when the listener comes back inside the radius (reference: `BSGameSound::UpdateDistance`). The default minimum distance is 50 game units; the maximum is seeded from a global default and then set by the record or caller (reference: `BSGameSound`). The exact default maximum is not established by public documentation.

### 3D attenuation and spatialisation

The original attenuates in stages: static attenuation from the record, distance attenuation from the min/max radii and the five-point curve, system attenuation, fader attenuation and reverb attenuation. The mixer combines them per voice. The public record format fixes the input values, but not the interpolation or the distance metric. That is a parity gap, not an implementation detail to guess.

The listener has a position and an orientation. Sounds can follow an object, follow the listener, or be placed at a fixed point. The game exposes a 2D radius mode, a 360 LFE flag and a dialogue min/max distance pair (reference: `BSAudioManager`, `BSGameSound`; [Sound](https://fallout.wiki/wiki/Resource:Creation_Kit/Sound)). PCGamingWiki documents up to 7.1 output ([PCGamingWiki](https://www.pcgamingwiki.com/wiki/Fallout:_New_Vegas)). How the original maps a 3D source to seven channels, and how it downmixes on stereo devices, is not documented.

### Mixes and categories

The mixer has six user-facing categories and a secondary gain for each: master, footsteps, voice, effects, music and radio. `GetVolumeValue` multiplies the base volume by master and master-secondary, then by the category and its secondary gain. The category is chosen by type flags: footsteps, voice, music, radio, otherwise effects; a music override flag takes a separate path. There is also a mute mask, a dialogue fade flag, dialogue fade decibels and fade-in/out times, and an effective-silence attenuation setting (reference: `BSAudioManager`).

The audio media layer adds a second category system, `MEDIATYPE`, with standby, object, location, dungeon, battle, location-battle, special, radio, main menu and none (reference: `MEDIATYPE`). Music, radio, menu music and special music are scheduled through this layer, not through the ordinary sound queue.

### Music

A `MUSC` record has an editor ID, a file name and a dB value; a positive dB value causes the track to loop ([fopdoc MUSC](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MUSC.html)). The reference implements that as "positive attenuation means loop" and returns the magnitude as attenuation (reference: `BGSMusicType`). `PlayMedia` chooses a random entry, fades in over one second, and applies the record's loop and attenuation (reference: `FalloutAudioMedia`).

Location music is layered through media sets. A media set is a battle, location, dungeon or incidental set. A location set has day and night layers for outer, middle and inner boundaries, each with a dB value; it also has boundary percentages, crossfade times, minimum on-time, recovery time and battle intro/outro sounds ([fopdoc MSET](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MSET.html)). The reference chooses a set from the current acoustic space or media location controller, switches to a combat set when combat music is requested, and fades layers in and out over one or five seconds (reference: `FalloutAudioMedia`, `MediaSet`).

Main-menu music, loading-menu music, special music and radio all use the same media layer with different `MEDIATYPE` values. The loading menu hardcodes `Data\Music\Special\MainTitle.mp3` and `EndCredits.mp3` (reference: `LoadingMenu`, `StartMenu`).

### Dialogue

A dialogue response owns a voice sound. The actor creates a sound handle by form ID with a dialogue flag, sets a completion callback, and clears the "sound file done" state. The callback advances the dialogue. The reference also tracks a "waiting for lip file" state and a "lip file failed" state; while waiting, the dialogue update returns early (reference: `HighProcess::UpdateDialogue`). Dialogue uses the voice volume category and the dialogue min/max distance settings; the mixer can duck other categories while dialogue is active (reference: `BSAudioManager`).

The reference schedules subtitles, voice playback and facial animation on separate paths; the voice completion callback advances the dialogue. That separation is a likely source of observable timing differences when a voice file is missing or a lip file is slow to load.

### Lip sync

Voice lines have a companion `.lip` file. The reference builds the path by replacing the voice file's extension with `.lip`, loads it on a background lip task, and drives phoneme morph weights from the resulting animation (reference: `LipSynchAnim`, `LipSyncBackgroundManager`, `MobileObject`). The animation exposes a "puppet value" per frame; the actor applies it as an animation amount (reference: `Actor`, `HighProcess`). The reference also has dialogue head pitch, roll and yaw exaggeration settings (reference: generated settings).

The retail credits list FaceFX for facial animation ([credits](https://fallout.wiki/wiki/Fallout:_New_Vegas_Credits)). Whether the retail runtime calls a FaceFX runtime or only plays baked `.lip` animation is not established. The `.lip` data is the observable input either way; the morph output is the observable result.

### Reverb and acoustic spaces

An acoustic space record (`ASPC`) carries dawn/default, noon, dusk, night and walla sound links, a walla trigger count, an optional sound region, an interior flag and an environment type ([fopdoc ASPC](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ASPC.html)). The environment enum has 31 values: none, default, generic, padded cell, room, bathroom, living room, stone room, auditorium, concert hall, cave, arena, hangar, carpeted hallway, hallway, stone corridor, alley, forest, city, mountains, quarry, plain, parking lot, sewer pipe, underwater, small room, medium room, large room, medium hall, large hall and plate. These are the EAX preset names ([fopdoc ASPC](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ASPC.html)).

`BSAudio::SetEnvironment` forwards the environment type to the listener; a sound also carries its own environment type and a reverb attenuation value (reference: `BSAudio`, `BSGameSound`). A `BGSAcousticSpaceListener` tracks which acoustic space the listener is in and updates the environment. The underwater environment and the mute-when-submerged flag are separate mechanisms. PCGamingWiki documents EAX support and notes that third-party DirectSound3D restoration can change or break the original filtering ([PCGamingWiki](https://www.pcgamingwiki.com/wiki/Fallout:_New_Vegas)).

### Radio

Radio is a media type with its own volume category. A station owns tracks, a signal strength and a pip-boy/world mode. The reference plays radio tracks through `FalloutAudioMedia` with type 7, uses the radio volume, and falls back to `TEMP_radioassetmissing.wav` when the asset is missing (reference: `FalloutRadio`, `FalloutAudioMedia`). The track order, fades, signal strength and pip-boy versus world output are all observable.

### Impact and footstep mixing

`ImpactMixer` chooses a sound from a material type and two physical values, usually mass and velocity. Each material has static, small, medium and large variants, with separate low/high variants for some materials. Footsteps are built from a material name and a footstep type, looked up through a fallback chain and a default `FSTConcSolidWalkR` (reference: `ImpactMixer`). The chosen handle can follow the actor's 3D object. This is a behavioural surface: the same collision or footstep must choose the same sound at the same mass and velocity.

### Cache, priority and virtualisation

The cache is a bounded working set with a maximum sound size, an enable switch and a debug-print path. Sounds above the maximum distance become virtual; low-priority sounds are cancelled when memory is short ([Sound](https://fallout.wiki/wiki/Resource:Creation_Kit/Sound); reference: `BSAudioManager`). The reference also exposes `bUseAudioDebugInformation`, `fAudioDebugDelay` and a per-sound debug print of attenuation, volume, frequency and time (reference: `BSAudioManager`). If the retail build honours those settings, that print is a high-value trace. Whether it does is an open question.

## Video surface inventory

### Bink usage

The game ships `.bik` files, the Bink 1 extension, and opens them from `Data\Video` (reference: `NiPlaybackFile`, `MoviePlayer`; [Bink resource](https://fallout.wiki/wiki/Resource:Bink_Video)). Bink 2 uses `.bk2` in later Bethesda titles ([Bink resource](https://fallout.wiki/wiki/Resource:Bink_Video); [Bink SDK](https://radgametools.com/binksdk.htm)).

The reference reaches Bink through its import table: `BinkOpen`, `BinkDoFrame`, `BinkCopyToBufferRect`, `BinkWait`, `BinkNextFrame`, `BinkClose` and `BinkSetSoundSystem` (reference: `MoviePlayer`). `BinkSetSoundSystem` is given `BinkOpenDirectSound`, so Bink's audio goes to DirectSound directly, not through `BSAudioManager` (reference: `MoviePlayer`). That means movie audio is a separate path from the game mixer. Whether the game applies any volume to it is an open question.

### Movie player

The movie player loads on a background thread, decodes a frame when `BinkWait` says the frame is due, copies the decoded frame into the renderer's texture or surface, advances with `BinkNextFrame`, and sleeps for a millisecond when it is early. It loops until the frame count is reached unless looping is requested. It draws black bars and a viewport when letterboxing, and it locks and finishes the renderer scene around the blit (reference: `MoviePlayer`).

`StartSequence` takes a file name, a letterbox flag, a sequence priority, a mute-game-audio flag, a pause-game-audio flag and a time before the movie becomes skippable. It creates a named `MoviePlayer` thread, sets its priority and waits for the load semaphore (reference: `MoviePlayer`). The player also exposes pause, resume, interruption and a "check continue" path that pumps Windows messages and checks the interrupt flag (reference: `BGSMoviePlayer`).

### Script and content entry points

`PlayBink` opens a `.bik` file. Its documented signature is `PlayBink filename [interruptable=0] [muteAudio=1] [pauseMusic=1] [letterboxed=1]`. The path is relative to `Data\Video\`, the file must be loose rather than in a BSA, Escape ends an interruptable movie, mute-audio silences the game's world sounds, pause-music pauses game music, and playing a movie "appears to stop game time" even when the flags keep some sounds going ([PlayBink](https://geck.uesp.net/wiki/PlayBink)).

The intro and main-menu movies are configured separately. PCGamingWiki documents `SIntroSequence` and `SMainMenuMovieIntro` as the two settings that select them ([PCGamingWiki](https://www.pcgamingwiki.com/wiki/Fallout:_New_Vegas)). The reference exposes `sIntroSequence`, `sMainMenuMovieIntro` and `sIntroMovie` on the movie player (reference: `BGSMoviePlayer`). Scripts can also call `PlayBink` directly for a scripted movie ([PlayBink](https://geck.uesp.net/wiki/PlayBink)).

### Format and decoding

A Bink 1 file is a `BIK` container with a revision letter, a frame index, and per-frame video and audio packets. The video is YUV 4:2:0; the audio is Bink Audio, either the DCT variant or the RDFT variant (reference: [FFmpeg Bink demuxer](https://github.com/FFmpeg/FFmpeg/blob/master/libavformat/bink.c), [FFmpeg Bink video decoder](https://github.com/FFmpeg/FFmpeg/blob/master/libavcodec/bink.c), [FFmpeg Bink Audio decoder](https://github.com/FFmpeg/FFmpeg/blob/master/libavcodec/binkaudio.c)). FFmpeg's in-tree Bink video decoder covers Bink 1; Bink 2 support is a separate, non-upstream patch set ([FFmpeg-bink2](https://github.com/mrtnmtth/FFmpeg-bink2)). That is sufficient for FNV, which is Bink 1.

The Bink SDK is proprietary and licensed per product or per site ([Bink FAQ](https://radgametools.com/binkfaq.htm)). RAD also states that Bink DLLs are not interchangeable between applications ([Bink FAQ](https://radgametools.com/binkfaq.htm)). The SDK is therefore not a replacement option for a GPLv3 project.

### Observable video behaviour

- Which movie plays, in what order: logo films, opening movie, main menu background, DLC intros and scripted movies.
- Duration, frame count and frame pacing; whether a late frame is dropped or waited for.
- Resolution, aspect handling, letterbox bars and scaling filter.
- Whether game audio is muted or paused, and whether music continues.
- Whether the movie is interruptable, when it becomes skippable, and what input ends it.
- Whether game time stops while the movie runs.
- Whether a missing or archived movie is skipped or blocks progress.

## Candidate crates and licences

The project allowlist is Apache-2.0, BSD-2-Clause, BSD-3-Clause, CC0-1.0, GPL-3.0-or-later, ISC, MIT, MIT-0, NCSA, Unicode-3.0, Unlicense and Zlib ([`deny.toml`](../../deny.toml)). GPLv3 compatibility is necessary but not sufficient: a crate must also be on the allowlist or the allowlist must be changed by a reviewed decision.

| Candidate | Version | Licence | On allowlist | Fit | Limits |
| --- | --- | --- | --- | --- | --- |
| `cpal` | 0.18.2 | Apache-2.0 | Yes | Device enumeration and output | No mixer, no spatialisation, no decoding |
| `kira` | 0.12.6 | MIT OR Apache-2.0 | Yes | Mixer, tracks, sends, effects, spatial tracks, reverb | Stereo `Frame` only; panning-based spatialisation; no 7.1, EAX zones or occlusion; default features pull `symphonia` |
| `rodio` | 0.23.0 | MIT OR Apache-2.0 | Yes | Playback, queueing, simple mixing | No 3D; default features pull `symphonia`; optional `lewton`, `hound`, `minimp3` avoid it |
| `oddio` | 0.7.4 | MIT OR Apache-2.0 | Yes | Lightweight mixer with a spatial scene | Stereo scene; no documented EAX-style reverb zones; last release 2023 |
| `bevy_audio` | 0.20.1 | MIT OR Apache-2.0 | Yes | Bevy integration, spatial listener, playback settings | Spatial audio is simple left-right panning, explicitly not HRTF; no per-cell reverb; built on `rodio`; default format features pull `symphonia` |
| `bevy_kira_audio` | 0.27.1 | MIT OR Apache-2.0 | Yes | Bevy integration for `kira` | Inherits `kira`'s stereo limits |
| `symphonia` | 0.6.1 | MPL-2.0 | No | Ogg/Vorbis, MP3, WAV/PCM, FLAC, AAC and more | MPL-2.0 is GPLv3-compatible under its secondary-licence clause, but the allowlist does not include it; requires a licence decision |
| `lewton` | 0.10.2 | MIT OR Apache-2.0 | Yes | Pure-Rust Ogg Vorbis decoding | Unmaintained since 2021; Vorbis only |
| `ogg` | 0.9.2 | BSD-3-Clause | Yes | Ogg container | Container only; no Vorbis decode |
| `hound` | 3.5.1 | Apache-2.0 | Yes | WAV read/write | WAV only |
| `claxon` | 0.4.3 | Apache-2.0 | Yes | FLAC decoding | FNV does not use FLAC |
| `minimp3` | 0.6.1 | MIT | Yes | MP3 decoding through minimp3 | C dependency; wrapper crate |
| `puremp3` | 0.1.0 | MIT OR CC0-1.0 | Yes | Pure-Rust MP3 decoding | Very early version |
| `infinitier_bik_decoder` | 0.1.0 | GPL-3.0-or-later | Yes | Pure-Rust Bink 1 video and Bink Audio DCT | Young crate; targets `BIKi`; FNV revision coverage unproven; DCT audio only |
| `bink-decoder` (git) | unreleased | GPL-3.0 | Yes | Safe-Rust Bink 1 video and Bink Audio DCT | No crates.io release; git dependency; single maintainer; DCT audio only |
| `ffmpeg-next` | 9.1.0 | WTFPL | No | Safe wrapper over FFmpeg | WTFPL not on allowlist; requires system FFmpeg; FFmpeg is LGPL-2.1-or-later |
| `ffmpeg-sys-next` | 9.1.1 | WTFPL | No | FFmpeg FFI | Same limits |
| Bink SDK | proprietary | Per-product/per-site | No | Complete Bink 1/2 playback | Not GPLv3-compatible; DLLs are not replaceable |

### What the candidates do not cover

`kira` is the closest audio-engine candidate. It has a mixer, sub-tracks, send tracks, effects, reverb, filters, EQ, compression, a listener and spatial tracks with min/max distance and an attenuation function ([kira tracks](https://docs.rs/kira/0.12.6/kira/track/index.html), [spatial builder](https://docs.rs/kira/0.12.6/kira/track/struct.SpatialTrackBuilder.html)). But its frame type is stereo ([kira `Frame`](https://docs.rs/kira/0.12.6/kira/struct.Frame.html)), and its spatialisation is left-right panning, not a seven-channel renderer. It has no EAX environment presets, no per-cell reverb zone tracking, no occlusion and no cache-priority model. It cannot be the whole `BSAudioManager` replacement.

`rodio` is a playback library, not a 3D mixer. `oddio` has a spatial scene but remains stereo. `bevy_audio` is convenient inside Bevy but explicitly uses simple left-right panning and does not support HRTF or high-quality 3D rendering ([`PlaybackSettings`](https://docs.rs/bevy/0.20.1/bevy/audio/struct.PlaybackSettings.html)). These are reasonable choices for 2D UI, music and dialogue, not for world audio.

`cpal` is the right output seam. It gives device enumeration, stream configuration and callbacks; the mixer, channel layout, resampling, attenuation and reverb remain project code.

For decoding, `symphonia` is the broadest option, but its MPL-2.0 licence is not on the allowlist. MPL-2.0 is GPLv3-compatible: section 3.3 permits distributing the larger work under a secondary GNU licence, provided the MPL files remain available under MPL terms ([MPL 2.0](https://www.mozilla.org/en-US/MPL/2.0/); [GNU licence list](https://www.gnu.org/licenses/license-list.html#MPL-2.0)). Adopting it is a policy decision, not a technical blocker. The per-format path avoids that decision: `lewton` for Vorbis, `hound` for WAV, `minimp3` or `puremp3` for MP3. `lewton`'s last release was 2021, so a maintained fork or `symphonia` may be preferable despite the licence work.

For Bink, the pure-Rust options are both GPL-3.0 and both ports of FFmpeg's decoders. `infinitier_bik_decoder` is on crates.io and decodes Bink 1 video and Bink Audio DCT ([docs.rs](https://docs.rs/infinitier_bik_decoder/latest/infinitier_bik_decoder/); [crates.io](https://crates.io/crates/infinitier_bik_decoder)). `bink-decoder` is git-only, supports Bink 1 revisions f, g, h, i and k, and has been checked against real revision-i files ([bink-decoder](https://github.com/centrevilletech/bink-decoder)). Neither claims FNV coverage; the first parity step is to read the `.bik` header revision from a private capture and confirm the decoder handles it.

FFmpeg is the mature reference decoder: its Bink demuxer, video decoder and audio decoder are LGPL-2.1-or-later ([Bink video](https://github.com/FFmpeg/FFmpeg/blob/master/libavcodec/bink.c), [Bink Audio](https://github.com/FFmpeg/FFmpeg/blob/master/libavcodec/binkaudio.c)). LGPL-2.1-or-later is GPLv3-compatible ([GNU licence list](https://www.gnu.org/licenses/license-list.html#LGPLv2.1)). The Rust wrappers are WTFPL, which is GPL-compatible but not on the allowlist and not recommended ([GNU licence list](https://www.gnu.org/licenses/license-list.html#WTFPL)). FFmpeg is best kept as a development oracle: decode the same private capture with FFmpeg and the chosen Rust decoder in CI on a machine that has both.

## Parity capture points

The oracle currently runs muted and records values, transforms, saves, frames, logs and errors ([parity rules](../parity/README.md)). Audio needs a private capture path that is still silent to the user: route the game to a virtual sink, record that sink, and never send it to the desktop. A capture is evidence, not a fixture; committed tests use synthetic audio or expectations expressed as project data.

| # | Scenario | Observable | Capture method | Tier |
| --- | --- | --- | --- | --- |
| 1 | Play a known `SOUN` by Editor ID | File chosen, loop flag, 2D/3D, static attenuation, priority | Private audio capture plus a script trace | Retail oracle |
| 2 | Place a fixed 3D sound at 0, min, mid, max and beyond max distance | Gain curve, virtualisation, restart on return | Loopback RMS envelope per distance | Retail oracle |
| 3 | Place the same sound left, right, front and back of the listener | Channel levels and panning | 7.1 loopback, per-channel RMS | Retail oracle |
| 4 | Switch the listener underwater | Low-pass, mute, environment change | Spectrum and envelope before/after | Retail oracle |
| 5 | Play an impulse in each acoustic-space environment | Reverb decay, early reflections, tail level | Loopback impulse response, RT60 and spectrum | Retail oracle |
| 6 | Set each volume slider: master, foot, voice, effects, music, radio | Category gain and secondary gain | Loopback gain per category | Retail oracle |
| 7 | Play a voice line over music | Dialogue fade and ducking depth/timing | Music stem envelope under voice | Retail oracle |
| 8 | Enter combat, leave combat, cross a location boundary, open the main menu | Track choice, fade time, crossfade, stop/restart | Audio capture plus script state trace | Retail oracle |
| 9 | Tune a radio station, switch pip-boy/world radio, lose signal | Track order, fades, signal, missing-asset fallback | Audio capture plus radio state trace | Retail oracle |
| 10 | Walk on each material and hit it at known mass/velocity | Selected impact/footstep sound, pitch, volume | Audio capture plus collision trace | Retail oracle |
| 11 | Trigger a known dialogue line with a `.lip` | Voice start/end, subtitle timing, mouth morphs | Audio plus visual frames of the face | Visual frame + oracle |
| 12 | Delete or rename a voice, `.lip`, or sound asset | Missing-asset fallback, waiting state, completion callback | Log and audio capture | Retail oracle |
| 13 | Fill or disable the sound cache; play low- and high-priority sounds | Which sounds are evicted or cancelled | Debug log and audio capture | Retail oracle |
| 14 | `PlayBink` each shipped movie with each flag combination | Order, pacing, audio, mute/pause, letterbox, skip | Frame capture, audio capture, input script | Visual frame + oracle |
| 15 | Launch the game through the intro and main menu | Movie order, menu background loop, transitions | Frame capture and log | Visual frame + oracle |
| 16 | Move a movie out of a BSA and into `Data\Video`; remove it | Loose-file rule, missing-file behaviour | Log and frame capture | Retail oracle |

Practical notes:

- Synchronise the audio capture with the game trace by starting both from one scripted marker, such as a known UI sound or a script call.
- Compare envelopes, spectra and timing, not sample-exact waveforms. The original and the replacement will differ in arithmetic and the device resamples; sample equality is not a meaningful target.
- The reference's audio debug print, if the retail build honours it, gives attenuation, volume, frequency and time per sound (reference: `BSAudioManager`). Use it as a trace, not as a substitute for listening.
- Movie captures need a fixed output mode and a known aspect ratio, or letterbox and scaling results are not comparable.
- Never commit audio, video, saves, screenshots or decompiled output. Keep raw captures in the private store described by the [oracle rules](../parity/oracle-runs.md).

## Open questions

1. Which Bink revision do the base game and each DLC use, and do the pure-Rust decoders cover every shipped `.bik`? The first step is a private header check, not a code change.
2. Does FNV's Bink audio use the DCT or RDFT variant, and does it carry more than two channels? `infinitier_bik_decoder` and `bink-decoder` currently cover DCT only.
3. Does movie audio bypass the game's volume categories entirely, and is it affected by the master volume? The reference installs a separate DirectSound path; the retail answer needs a capture.
4. What is the exact 3D attenuation formula: distance metric, curve interpolation, and how static, distance, system, fader and reverb attenuations combine?
5. How does the original map a 3D source to 7.1, and what does it do on stereo and 5.1 devices?
6. What are the exact EAX preset parameters for the 31 acoustic-space environments, and does the retail build use hardware EAX or a software reverb?
7. Do occlusion planes affect sound occlusion, or only rendering and AI visibility? The reference has `BSOcclusionPlane` and acoustic-space listeners, but the audio use is not proven.
8. Is the retail runtime using a FaceFX runtime, or only baked `.lip` animation? Which morph targets and phoneme set does the `.lip` data drive?
9. What is the asset-to-codec mapping per category: which sounds are `.wav`, which are `.ogg`, and which music/radio tracks are `.mp3`? The loader accepts all three but the content rules are not documented.
10. What are the MediaSet and MediaLocationController transition rules at boundaries, in combat, in dungeons and in interiors? The record format gives the inputs, not the scheduler.
11. What are the cache eviction rules, the maximum cache size and the priority comparison? The reference exposes the settings but not the retail values.
12. Does the retail build honour `bUseAudioDebugInformation` and the audio debug print? If not, the trace has to be built from loopback audio and script state.
13. Should OpenFNV adopt MPL-2.0 for `symphonia`, or keep the decoder graph on permissive per-format crates? This needs a licence ADR either way.
14. Is a GPL-3.0 Bink decoder acceptable for the shipped binary, and does it carry the required FFmpeg-derived notices? The crate licences are compatible with the project, but the provenance needs review.
15. Does the first milestone need 7.1 output, or can it ship stereo with a channel-layout seam that is widened before parity is declared?

## Primary sources

- Project: [parity rules](../parity/README.md), [oracle rules](../parity/oracle-runs.md), [reference policy](../parity/reference.md), [`deny.toml`](../../deny.toml).
- Retail credits: [Fallout: New Vegas credits](https://fallout.wiki/wiki/Fallout:_New_Vegas_Credits).
- Record formats: [fopdoc FNV records](https://tes5edit.github.io/fopdoc/FalloutNV/Records.html), [SOUN](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SOUN.html), [MUSC](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MUSC.html), [ASPC](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ASPC.html), [MSET](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MSET.html).
- Creation Kit behaviour: [Sound](https://fallout.wiki/wiki/Resource:Creation_Kit/Sound), [Music Type](https://fallout.wiki/wiki/Resource:Creation_Kit/Music_Type), [PlayBink](https://geck.uesp.net/wiki/PlayBink), [PlaySound](https://geckwiki.com/index.php/PlaySound).
- Retail middleware: [PCGamingWiki](https://www.pcgamingwiki.com/wiki/Fallout:_New_Vegas), [Bink resource](https://fallout.wiki/wiki/Resource:Bink_Video), [Bink SDK](https://radgametools.com/binksdk.htm), [Bink FAQ](https://radgametools.com/binkfaq.htm).
- Bink decoding: [FFmpeg Bink video](https://github.com/FFmpeg/FFmpeg/blob/master/libavcodec/bink.c), [FFmpeg Bink Audio](https://github.com/FFmpeg/FFmpeg/blob/master/libavcodec/binkaudio.c), [FFmpeg Bink demuxer](https://github.com/FFmpeg/FFmpeg/blob/master/libavformat/bink.c), [infinitier_bik_decoder](https://docs.rs/infinitier_bik_decoder/latest/infinitier_bik_decoder/), [bink-decoder](https://github.com/centrevilletech/bink-decoder).
- Crates and licences: [kira](https://crates.io/crates/kira), [rodio](https://crates.io/crates/rodio), [cpal](https://crates.io/crates/cpal), [oddio](https://crates.io/crates/oddio), [bevy_audio](https://crates.io/crates/bevy_audio), [symphonia](https://crates.io/crates/symphonia), [lewton](https://crates.io/crates/lewton), [hound](https://crates.io/crates/hound), [minimp3](https://crates.io/crates/minimp3), [ffmpeg-next](https://crates.io/crates/ffmpeg-next), [MPL 2.0](https://www.mozilla.org/en-US/MPL/2.0/), [GNU licence list](https://www.gnu.org/licenses/license-list.html).

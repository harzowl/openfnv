# Audio, voice, lip sync and radio

Research ticket #184. A hypothesis map of Fallout: New Vegas audio: the audio manager, mix buses, priority, attenuation, loops, sound records, impacts, region and world sounds, media sets, voice and lip files, conversation timing, radio stations, and the tolerances that make audio parity testable.

The local decompilation is an information aid for finding how something was done, not authority. Its codebase cleanliness and structure can be inaccurate or assumed. This page uses it only to get close to a behaviour; every lead must be confirmed against the retail oracle and public documentation. Its code, identifiers, comments, structure and assets are never copied. Nothing here is established original behaviour unless tagged `[documented]` or `[observed]`.

No retail runtime trace or audio capture was made for this page. Ordering, thresholds, constants and formulas that came from the decompilation are `[decomp lead]` hypotheses with a named probe. Where a public default is available it is cited, but a documented default is not an observation of what the running game does with it.

Record inventories, archive coverage and codec facts live in [Formats and DLC](formats-dlc.md#voice-sound-and-music). FaceGen morphs, head tracking and the animation stack live in [Actors and animation](actors-animation.md#face-morphs). Region geometry, weather selection and cell streaming live in [World](world.md#regions). The oracle, state schema and audio tolerances live in [Acceptance](acceptance.md#audio). This page links to those homes instead of restating them.

## Sources and tags

- `[documented]` — owned by GECK, fopdoc, the Fallout Wiki or a public format note.
- `[observed]` — read from the shipped retail data or reproduced in the retail game. This page made no new oracle capture.
- `[decomp lead]` — a **hypothesis** from the local decompilation. The cited unit and function locate a lead. Never authority, evidence, copied code or a design requirement.
- `[hypothesis]` — unconfirmed and not tied to a decompilation lead.

Decompilation-lead shorthand used below:

| Key | Unit |
| --- | --- |
| `AM` | `bsaudio/bsaudiomanager.cpp` |
| `GS` | `bsaudio/bsgamesound.cpp` |
| `SH` | `bsaudio/bssoundhandle.cpp` |
| `TS` | `fallout_shared/tessound.cpp` |
| `FA` | `fallout/audio/falloutaudio.cpp` |
| `FM` | `fallout/audio/falloutaudiomedia.cpp` |
| `FR` | `fallout/audio/falloutradio.cpp` |
| `IM` | `fallout/audio/impactmixer.cpp` |
| `RGN` | `fallout_shared/tesregiondatasound.cpp` |
| `AMD` | `fallout_shared/audiomarkerdata.cpp` |
| `LIP` | `fallout_shared/lipsynchanim.cpp`, `staging/blk_004c0000_od.cpp` |
| `MO` | `fallout/ai/mobileobject.cpp` |
| `HP` | `fallout/ai/highprocess.cpp` |
| `DP` | `fallout/ai/dialoguepackage.cpp` |
| `FG` | `fallout_shared/facegen/bsfacegenanimationdata.cpp` |
| `REFR` | `fallout_shared/tesobjectrefr.cpp` |

## Answer

Audio is not one subsystem. Five layers have to stay separate:

1. **Record data** — `SOUN`, `MUSC`, `MSET`, `IPCT`, `IPDS`, `ASPC`, `TACT`, `VTYP`, `DIAL`, `INFO`, `WTHR`, `REGN`, `CELL` and `REFR` decide what can play, where, at what gain and with what fallback.
2. **Asset identity** — a sound is a file or a folder of files plus a loop region, sample rate, channel count and codec. Voice is an explicit `Sound\Voice\<plugin>\<voicetype>\` pair of `.ogg` and `.lip`; lip is not in the `SOUN` record.
3. **Runtime scheduling** — the audio manager owns a listener, a set of playback handles, a cache, a message queue, pause and underwater state, and the six user-facing mix buses. Public docs own the buses; the decompilation only suggests the internal shape.
4. **Spatialisation** — inner and outer radii, a five-point attenuation curve, static attenuation, reverb send, 2D or 3D routing, dialogue distance and radio range all change gain without changing cue identity.
5. **Content logic** — region sound data, acoustic spaces, weather sounds, media sets, impacts, radio conversations and the dialogue state machine decide which cue is requested at all.

Parity therefore has two distinct claims: the same cue schedule (identity, order, multiplicity, loop points, position) and the same envelope (onset, duration, gain, loudness, spectrum). [Acceptance](acceptance.md#audio) already declares that split. This page maps the content and the engine behaviour behind it.

## Record map

| Record | Owns | Public source |
| --- | --- | --- |
| `SOUN` | Sound file or folder, random chance, attenuation, loop and routing flags, priority | [fopdoc SOUN](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SOUN.html), [GECK Sound](https://geckwiki.com/index.php/Sound) |
| `MUSC` | One music file or folder and its attenuation/loop value | [fopdoc MUSC](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MUSC.html), [GECK Music Type](https://geckwiki.com/index.php?title=Music_Type) |
| `MSET` | Battle, dungeon, incidental or location media set | [fopdoc MSET](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MSET.html), [GECK Media Set](https://geckwiki.com/index.php?title=Media_Set) |
| `IPCT` | Impact decal, effect, two sounds, detection sound level | [fopdoc IPCT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IPCT.html), [GECK ImpactData](https://geckwiki.com/index.php?title=ImpactData) |
| `IPDS` | Twelve material slots mapping to `IPCT` | [fopdoc IPDS](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IPDS.html) |
| `ASPC` | Reverb preset, time-of-day loops, walla, region inheritance | [fopdoc ASPC](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ASPC.html), [GECK Acoustic Space](https://geckwiki.com/index.php?title=Acoustic_Space) |
| `REGN` | Region sound list, incidental and battle media sets | [fopdoc REGN](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REGN.html), [GECK Regions](https://geckwiki.com/index.php?title=Regions) |
| `WTHR` | Default, precipitation, wind and thunder sounds | [fopdoc WTHR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WTHR.html) |
| `TACT` | Radio station flag, looping sound, voice type, radio template | [fopdoc TACT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/TACT.html), [GECK TalkingActivator](https://geckwiki.com/index.php?title=TalkingActivator) |
| `VTYP` | Voice type, female flag, default-dialogue permission | [fopdoc VTYP](https://tes5edit.github.io/fopdoc/FalloutNV/Records/VTYP.html), [GECK VoiceType](https://geckwiki.com/index.php?title=VoiceType) |
| `DIAL` | Topic type, priority, flags, quest links | [fopdoc DIAL](https://tes5edit.github.io/fopdoc/FalloutNV/Records/DIAL.html), [GECK Conversation Tab](https://geckwiki.com/index.php?title=Conversation_Tab) |
| `INFO` | Response text, conditions, links, emotion, optional sound override | [fopdoc INFO](https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html) |
| `CELL` | Acoustic space and legacy music type | [fopdoc CELL](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html) |
| `REFR` | Radio data, audio marker, audio location | [fopdoc REFR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html) |

FNV has no separate sound-category form in the public record list. The nearest public concept is the game's audio menu, which exposes master, footsteps, voice, effects, music and radio buses. [GECK INI Settings](https://geckwiki.com/index.php?title=INI_Settings) owns their defaults.

## The audio manager

The ticket’s “BSAudio manager” is the engine’s central audio subsystem. Public documentation does not name it. The decompilation lead calls it `BSAudio`/`BSAudioManager`; those are locators, not public API names. `[decomp lead: AM, GS, SH]` **Hypothesis.** The names correspond to one manager singleton with a listener, a bounded cache of decoded sounds, a message queue and a worker thread.

### Playback identity

`[decomp lead: AM, GS, SH]` **Hypothesis.** A sound can be requested by FormID, editor ID or file path. The manager returns a handle that carries the playback id, position, attenuation, frequency, priority, loop points and completion callback. Public documentation describes the record fields, not the handle.

`SOUN` `FNAM` may name a single file or a folder. When it is a folder, the engine chooses a file per play; `RNAM` is the random chance percentage. `[documented: fopdoc SOUN]` The GECK also documents random frequency shift, random location, “play at random” and “start at random position” flags. [GECK Sound](https://geckwiki.com/index.php/Sound) The same page states that OGG and MP3 work for music but not for general sound effects; world effects should be WAV. [GECK Sound](https://geckwiki.com/index.php/Sound) Codec and archive facts stay in [Formats and DLC](formats-dlc.md#voice-sound-and-music).

### Sound categories and mix buses

The public audio menu has six buses: master, footsteps, voice, effects, music and radio. The shipped default config sets master 1.0, footsteps 0.5, music 0.6, radio 0.5, effects 1.0 and voice 0.6. `[observed]` [GECK INI Settings](https://geckwiki.com/index.php?title=INI_Settings) documents the same bus names and defaults.

The decompilation suggests a master gain multiplied by one bus gain, with a second multiplier per bus for transient ducking or Pip-Boy/world separation. `[decomp lead: AM/GetVolumeValue, InitAudioVolumes]` **Hypothesis.** The second multiplier is how the Pip-Boy radio can be attenuated without changing the world radio bus, and how dialogue can duck music and radio. A probe that moves one menu slider and measures several cue classes would confirm the routing.

The same lead assigns a sound to footsteps, voice, music, radio or effects by a runtime type flag, not by a field in `SOUN`. `[decomp lead: AM/GetVolumeValue]` **Hypothesis.** Bus membership is a property of the request site: a dialogue line is requested on the voice bus even though its asset is a plain file, and a radio song is requested on the radio bus even though it is a `SOUN`. Confirm by playing the same `SOUN` through `PlaySound`, dialogue and a radio station and comparing which slider changes it.

### Cache, priority and eviction

`HNAM` is the sound priority. The GECK states that when audio memory runs out, the lowest-priority sounds are cancelled first. [GECK Sound](https://geckwiki.com/index.php/Sound) The shipped defaults set the audio cache to 2048 KB, the largest cached sound to 256 KB, caching on, and multithreaded audio off. `[observed]` [GECK INI Settings](https://geckwiki.com/index.php?title=INI_Settings)

`[decomp lead: AM, GS/IsSameSound]` **Hypothesis.** Priority is compared as an integer and lower values are evicted first. The cache is keyed by sound identity and bounded by both total kilobytes and per-sound size. Impact and region one-shots are given the maximum priority so they survive a full cache, while ambient loops can be evicted. Probe: fill the cache with low-priority loops, then play a high-priority impact and record which handles stop.

Priority is not the mix bus. Bus decides gain; priority decides survival. A cue can be loud and low priority, or quiet and high priority.

### Update, pause and underwater

The manager is updated by the main loop and by an audio thread; the cache and message queue are guarded. `[decomp lead: AM/Process, BSAudioManagerThread]` **Hypothesis.** Play, stop, pause, seek, fade, attenuation, frequency, position and priority are messages applied on the audio update, not immediate changes. Probe: issue a stop and a start in the same frame and record the audible order.

The GECK documents `Mute When Submerged`, menu sounds bypassing reverb and forced 2D playback, and `Environment Ignored` bypassing reverb sends. [GECK Sound](https://geckwiki.com/index.php/Sound) The audio manager also carries a listener-underwater flag and a dialogue-fade flag. `[decomp lead: AM]` **Hypothesis.** Underwater is a listener state that mutes flagged loops and may filter others; dialogue fade is a global duck applied when a conversation starts, with the `fDialogueFade*` settings. Probe both with a rain loop and a voice line.

## Sound records and attenuation

### Distance and volume

`SNDD` or the legacy `SNDX` carries the playback data. Minimum attenuation distance is a byte multiplied by 5; maximum attenuation distance is a byte multiplied by 100. [fopdoc SOUN](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SOUN.html) The GECK describes the inner radius as full volume, the outer radius as the minimum before cutoff, and static attenuation as an attenuation-only trim relative to the source file. [GECK Sound](https://geckwiki.com/index.php/Sound)

The five attenuation points are percentages along the curve, and the GECK says the default curve is logarithmic. [GECK Sound](https://geckwiki.com/index.php/Sound) `[decomp lead: TS/ResetFormData]` **Hypothesis.** The default points are 100, 50, 20, 5 and 0. They are sampled at fixed fractions between the inner and outer radius and interpolated; a legacy 100/75/50/25/0 curve is translated to the modern default on load. Probe: author a straight-line curve and a logarithmic curve and measure gain at the same five distances.

`GNAM` is reverb attenuation control: 100 sends nothing to the reverb, 0 sends everything. [GECK Sound](https://geckwiki.com/index.php/Sound) `HNAM` is priority. [fopdoc SOUN](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SOUN.html)

### 2D, 3D and dialogue

`2D` forces playback without position or radii. `2D radius` keeps 3D position and distance but plays a stereo file in 2D; the GECK recommends it only for stereo assets. `Menu Sound` forces 2D and bypasses reverb. [GECK Sound](https://geckwiki.com/index.php/Sound) The same page warns that a stereo file used as a normal 3D sound can play at full volume regardless of distance; world sounds should be mono unless `2D radius` is set.

Spoken lines use a separate distance pair: `fDialogMinDistance` defaults to 600 and `fDialogMaxDistance` to 2000. `[observed]` [GECK INI Settings](https://geckwiki.com/index.php?title=INI_Settings) The decompilation applies those distances to the voice handle and positions it at the speaker. `[decomp lead: MO/DoSpeechLoadLipFiles, DP]` **Hypothesis.** Dialogue distance is independent of the `SOUN` record’s own attenuation, because the voice asset is requested by filename rather than through a `SOUN`. Probe: change the two INI values and measure a voice line at 500, 800 and 1800 units.

### Loops and time windows

`SNDD` flags include `Loop`, `Envelope Fast`, `Envelope Slow`, `Random Frequency Shift`, `Play At Random`, `Environment Ignored`, `Random Location`, `2D`, `Menu Sound`, `360 LFE`, `Dialogue Sound`, `2D Radius`, `Mute When Submerged` and `Start At Random Position`. [fopdoc SOUN](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SOUN.html) The GECK marks `Dialogue Sound` and `Random Location` as not currently supported, so the flag can exist without changing playback. [GECK Sound](https://geckwiki.com/index.php/Sound)

The GECK states that `Envelope Fast` and `Envelope Slow` need loop-region metadata inside the sound file. Fast jumps to the release on stop; slow continues from the loop point through the release. [GECK Sound](https://geckwiki.com/index.php/Sound) That makes the loop region an asset property, not a `SOUN` field. A reader that only parses `SOUN` cannot reproduce the loop.

The legacy `SNDX` and current `SNDD` also carry start and stop time bytes. `[documented: fopdoc SOUN]` The GECK displays them as a 24-hour window and states that equal start and end means 24 hours. [GECK Sound](https://geckwiki.com/index.php/Sound) `[decomp lead: GS/Set28, Set2c; FA]` **Hypothesis.** The byte is a 1/256 day step, so the conversion is `hour = byte * 0.09375`. Otherwise the window wraps midnight when start is later than end. Probe: set a loop to 21:00–06:00 and record when it fades in and out.

Region and acoustic-space loops use their own fade settings: `fRegionLoopFadeInTime` and `fRegionLoopFadeOutTime` default to 5 seconds; `fASFadeInTime` and `fASFadeOutTime` default to 2 and 10 seconds. `[observed]` [GECK INI Settings](https://geckwiki.com/index.php?title=INI_Settings)

## Impacts

An impact is selected by material. `IPDS` has twelve slots: stone, dirt, grass, glass, metal, wood, organic, cloth, water, hollow metal, organic bug and organic glow. Each slot points to an `IPCT`, or is null. [fopdoc IPDS](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IPDS.html)

`IPCT` supplies the decal texture set, optional decal data, an effect model and orientation, duration and placement radius, two `SOUN` forms, a sound level and a no-decal flag. [fopdoc IPCT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IPCT.html) [GECK ImpactData](https://geckwiki.com/index.php?title=ImpactData) The sound level is the AI-detectable loudness; the fopdoc enum in the related records is loud 0, normal 1, silent 2. [fopdoc Sound Levels](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Values/Sound%20Levels.html)

Weapons, projectiles and explosions carry an impact data set; the GECK weapon page names it directly. [GECK Weapons](https://geckwiki.com/index.php?title=Weapons) Footsteps use the same material family through the cell’s footstep material and the Havok material on the surface. [fopdoc CELL](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html)

`iMaxImpactSoundCount` defaults to 32 and `iCollisionSoundTimeDelta` to 150 ms. `[observed]` [GECK INI Settings](https://geckwiki.com/index.php?title=INI_Settings) `[decomp lead: IM/PlayCollisionSound]` **Hypothesis.** A collision computes one impact per participating material from mass and impulse, picks the `IPCT` slot, applies a frequency and volume curve from impulse, gives the handles maximum priority, and suppresses repeats of the same collision key inside the 150 ms window. Probe: drop the same object twice within 100 ms and once after 300 ms, and record how many impact cues play.

The mass thresholds (`fWoodMediumMassMin`, `fStoneLargeMassMin`, `fMetalMediumMassMin`, and the rest) are documented defaults. `[observed]` [GECK INI Settings](https://geckwiki.com/index.php?title=INI_Settings) `[decomp lead: IM/GetSoundForType]` **Hypothesis.** The thresholds choose a small, medium or large impact variant by material and mass through a per-material table with a fallback chain, not one global threshold.

## Regions, acoustic spaces and world sound

### Region sound data

`REGN` sound data has four parts: a list of `SOUN` forms with a chance and pleasant/cloudy/rainy/snowy flags, an incidental media set, one or more battle media sets, and legacy music type/music fields. [fopdoc REGN](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REGN.html) [GECK Regions](https://geckwiki.com/index.php?title=Regions) The region’s sound tab can override another region’s sound tab by priority; the comparison is per tab and the higher number wins outright. [GECK Regions](https://geckwiki.com/index.php?title=Regions)

The region sound list is evaluated while the player is inside the region. Looping sounds are started, faded in and keyed by sound; one-shots roll against the chance value; weather flags compare against the current weather classification. `[decomp lead: FA]` **Hypothesis.** The one-shot probability is `chance / 20,000,000` per update, the sound is placed at a random offset around the listener, and the offset is roughly 100–750 units on each horizontal axis plus 256 units up. The exact scaling and update cadence need a probe; a region with one sound at 100 percent chance is the cleanest test.

The region fade settings are public defaults, so the fade shape is testable even before the probability is confirmed. `[observed]` [GECK INI Settings](https://geckwiki.com/index.php?title=INI_Settings) Region geometry, weight sampling and weather ownership stay in [World](world.md#regions).

### Acoustic spaces

`ASPC` carries a DirectSound reverb preset, four time-of-day loops plus a walla loop, a walla trigger count, an optional region to inherit sounds from, and an interior flag. [fopdoc ASPC](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ASPC.html) The GECK describes the loops as dawn/default, afternoon, dusk and night, with walla for crowd chatter. [GECK Acoustic Space](https://geckwiki.com/index.php?title=Acoustic_Space)

Two documented parity hazards:

- `Environment Type` only has an effect when `bEnableEnviroEffectsOnPC` is on; it defaults off in the shipped config. `[documented: GECK Acoustic Space]` `[observed]`
- In New Vegas, acoustic spaces placed in cells do not function because of an engine bug. A later community plugin fixes it. `[documented: GECK Acoustic Space]` Parity means reproducing the vanilla behaviour unless a known difference is declared.

A cell selects its acoustic space with `XCAS`. [fopdoc CELL](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html) `[decomp lead: fallout_shared/tesobjectcell.cpp/Detach; FA]` **Hypothesis.** Cell detach frees sounds, so a region or acoustic loop is rebuilt on cell attach. Loops are not saved with the cell; they restart from the current region and time of day when the cell attaches. Probe: save inside a region with a loop, reload, and record whether the loop restarts from the beginning or resumes.

### Weather and placed emitters

`WTHR` carries four sound slots by type: default, precipitation, wind and thunder. [fopdoc WTHR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WTHR.html) Weather selection and time-of-day blending stay in [World](world.md#weather-sky-and-image-space). The audio side only consumes the selected weather and its classification. [World](world.md#weather-content) records the documented conflict: the GECK says weather classification is inert, while the decompilation reads it for audio. `[decomp lead: SKY]` **Hypothesis.** Classification is consumed only by the audio path, not by rendering. A probe that forces two weathers with different classifications and identical visuals would settle it.

A `SOUN` can be placed directly as a reference in the world to make an emitter. [GECK Sound](https://geckwiki.com/index.php/Sound) The reference’s base form is the sound, so position, enable state and cell ownership come from normal reference rules. [fopdoc REFR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html)

## Media sets and music

The documented New Vegas music path is a media location controller placed by an audio marker. [GECK Media Location Controller](https://geckwiki.com/index.php?title=Media_Location_Controller) `MSET` has four types: battle, location, dungeon and incidental. [fopdoc MSET](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MSET.html) The same subrecord codes change meaning by type:

| Type | Loop/explore | Middle | Inner | Intro/outro |
| --- | --- | --- | --- | --- |
| Battle | Loop, dB | — | — | Intro and outro `SOUN`, wait, loop fade, recovery |
| Dungeon | Explore | Suspense | Battle | Intro and outro `SOUN`, crossfades |
| Location | Day/night outer | Day/night middle | Day/night inner | Boundary percentages, enable flags |
| Incidental | Daytime `SOUN` | — | — | Nighttime `SOUN`, min/max frequency |

[fopdoc MSET](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MSET.html) [GECK Media Set](https://geckwiki.com/index.php?title=Media_Set)

A media location controller selects battle, location, enemy, neutral, friend or ally sets, optionally by faction, and sets the loop mode and day/night boundaries. [GECK Media Location Controller](https://geckwiki.com/index.php?title=Media_Location_Controller) An audio marker reference points at the controller; its `CNAM`, `MNAM` and `NNAM` fields carry the location and layer triggers. [fopdoc REFR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html) The GECK documents the sets, not the marker’s three rings. `[hypothesis]` The outer, middle and inner rings are selected by the marker’s layer trigger percentages; a marker with all triggers at zero uses the outer layer only. Probe: one controller with distinct outer/middle/inner tracks and a walked radius. The [community music guide](https://wiki.nexusmods.com/index.php/Fallout_New_Vegas_Music) describes the rings; treat it as a lead, not authority.

`MUSC` is the Fallout 3-era music type. It holds one file or folder and an attenuation value. [fopdoc MUSC](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MUSC.html) The GECK page describes a Loop flag plus a dB field; fopdoc says a positive dB value causes looping. [GECK Music Type](https://geckwiki.com/index.php?title=Music_Type) `[decomp lead: FM/BGSMusicType::GetLooping, GetAttenuation]` **Hypothesis.** The engine treats a positive `ANAM` as both loop and attenuation, and negates it for playback. The GECK’s separate Loop checkbox is a UI mapping, not a second stored field. Probe: author one `MUSC` with a positive dB and one with a negative dB and record which loops.

`MUSC` still exists in FNV and can be forced by script, but the normal New Vegas path is the media set and audio marker. [GECK Music Type](https://geckwiki.com/index.php?title=Music_Type) [GECK Media Set](https://geckwiki.com/index.php?title=Media_Set) The old cell and worldspace music fields remain in the records; treat them as compatibility data, not the primary path. `[hypothesis]`

## Voice files

### Path and name

Actor dialogue is not a `SOUN` by default. [GECK Sound](https://geckwiki.com/index.php/Sound) Voice assets live under `Sound\Voice\<plugin>\<voicetype>\`, with an `.ogg` and a same-named `.lip`. Fallout: New Vegas voice OGG is 24 kHz, mono, variable bit rate, average about 64 kbps. [GECK Facial Animation](https://geckwiki.com/index.php/Facial_Animation) [Formats and DLC](formats-dlc.md#voice-sound-and-music)

The GECK displays the exact voice filename in the response editor; the name is tied to the dialogue record. [GECK Facial Animation](https://geckwiki.com/index.php/Facial_Animation) [fopdoc INFO](https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html) Community observation gives the practical shape:

```text
<quest>_<topic>_<info-formid>_<response-number>.ogg
```

`[hypothesis]` The quest and topic parts share 25 characters, with the quest part capped at 10; radio quests may use the untruncated names. The FormID uses the plugin-local object id, top byte zero, even for DLC records. This is not published by Bethesda; it comes from matching retail archive names to `INFO` records. Probe: join every voice file in the shipped archives to its `INFO` by FormID and response number, and measure the truncation and DLC byte rules before implementing a resolver. Do not assume the community shape is complete.

`INFO` `TRDT` can name a `SOUN` in its Sound field. That sound plays instead of the voice file; radio songs use this. [fopdoc INFO](https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html) [GECK Radio Stations](https://geckwiki.com/index.php?title=Radio_Stations)

### Voice types and selection

`VTYP` has two flags: allow default dialogue and female. [fopdoc VTYP](https://tes5edit.github.io/fopdoc/FalloutNV/Records/VTYP.html) An NPC’s voice type is set on the actor; a talking activator has its own voice type. [GECK VoiceType](https://geckwiki.com/index.php?title=VoiceType) [fopdoc TACT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/TACT.html)

If a voice type does not allow default dialogue, a line needs a condition that identifies the speaker by voice type, base form, faction, class or race. [GECK VoiceType](https://geckwiki.com/index.php?title=VoiceType) `[hypothesis]` This is a filter on candidate `INFO` selection, not a fallback at playback time. Probe: give two NPCs the same voice type, one with default dialogue off, and record which lines appear.

### Missing voice

`[decomp lead: MO/DoSpeechLoadLipFiles, HP/UpdateDialogue]` **Hypothesis.** A line without a voice file still runs; subtitles and a text-length timer take over. The line’s elapsed time is the LIP or audio duration plus a speech delay; without a LIP, the engine estimates from text length using `fSubtitleSpeechDelay` and falls back to `fDialogSpeechDelaySeconds` when the LIP load fails. Probe: force a missing OGG and a missing LIP separately and record the subtitle linger and the next-line time.

## Lip files

### Documented generation

The GECK generates `.lip` from the source WAV and the response text. It needs the voice tree, a matching OGG and the lip-generation data in `Sound\Voice\Processing`. The shipped GECK does not include that data; it has to be copied from a later Creation Kit. [GECK Facial Animation](https://geckwiki.com/index.php/Facial_Animation)

The GECK page does not publish the container layout. The Fallout 2 `.LIP` format is a different, older format and must not be used as the FNV layout. [Fallout Wiki: LIP File Format](https://fallout.wiki/wiki/LIP_File_Format) FNV lip is generated data; exact byte compatibility matters only if the project writes lip files or accepts generated ones.

### Container shape

No public Bethesda specification was found. The decompilation gives a lead only. `[decomp lead: LIP/ReadAnimationFromStream, LipSynchAnim_Decompress, ReadBufFromMemory]` **Hypothesis.** A retail `.lip` starts with a 12-byte header: version, uncompressed size and flags. If `flags & 1`, the payload is zero-run compressed: a non-zero byte is a literal, a zero byte is followed by a 16-bit run length of zero bytes. The decompressed payload starts with a frame count and a type word, then each frame holds 16 phoneme floats and 17 modifier floats. Playback inserts one keyframe per 1/30 second and gives the whole line a transition of at most 0.2 seconds. Three modifier channels are scaled by the dialogue head pitch, roll and yaw exaggeration settings. Probe: decode one retail LIP, compare the frame count with the OGG duration at 30 Hz, and compare a missing versus present LIP on the same line.

The 16 phoneme channels and the modifier channel names are documented on the FaceGen side; [Actors and animation](actors-animation.md#animated-morphs) owns the morph names and the expression/modifier split. This page only owns the file-to-animation handoff.

### Playback

The LIP is applied to the speaker’s FaceGen animation data as phoneme and modifier keyframes. `[decomp lead: LIP/ApplyToAnimationData; FG]` **Hypothesis.** The LIP clock starts when the voice starts, not when the `INFO` is selected; a background lip task can delay the line until the file is ready. If the LIP is absent or fails, the engine still speaks and animates no visemes. Probe: queue two lines on one actor and record whether the second waits for the first LIP task.

## Conversation timing

### Topics and flow

A conversation is a chain of `INFO` responses under `DIAL` topics. `HELLO` starts a random conversation, `GOODBYE` ends it, `IdleChatter` is the ambient branch, and `INFO` links use `TCLT`/`TCLF`. A conversation info can have only one response. [GECK Conversation Tab](https://geckwiki.com/index.php?title=Conversation_Tab) [fopdoc INFO](https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html)

`INFO` flags that change timing and order: Goodbye, Random, Say Once, Run Immediately, Random End, Say Once A Day, Always Darken. [fopdoc INFO](https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html) `[hypothesis]` Run Immediately bypasses the normal queued conversation step; Random stacks candidates until a non-random or Random End info closes the pool, then picks one. Probe: one topic with three Random infos and one Random End, repeated 100 times.

### Starting a conversation

`StartConversation` makes the source actor seek the target and optionally start on a topic. If the source is in combat with the player, it uses the greeting topic instead. [GECK StartConversation](https://geckwiki.com/index.php?title=StartConversation) `Say` and `SayTo` speak a single line without the full conversation state. [GECK Say](https://geckwiki.com/index.php?title=Say)

A dialogue package uses `iActivatePickLength` (default 150) as the activation distance and a dialogue FOV default of 75 degrees for the player. [GECK Dialogue Package](https://geckwiki.com/index.php?title=Dialogue_Package) `StartConversation` can force head tracking and movement. [GECK StartConversation](https://geckwiki.com/index.php?title=StartConversation) Head tracking itself stays in [Actors and animation](actors-animation.md#head-tracking).

### Line timing and subtitles

Public defaults:

| Setting | Default | Role |
| --- | --- | --- |
| `fDialogSpeechDelaySeconds` | 2.0 | Speech delay |
| `fSubtitleSpeechDelay` | 0.15 | Subtitle delay |
| `fDialogZoomInSeconds` | 1.5 | Dialogue camera zoom in |
| `fDialogMinDistance` | 600 | Inner voice radius |
| `fDialogMaxDistance` | 2000 | Outer voice radius |
| `fDialogueFadeDecibels` | 6 | Duck depth during dialogue |
| `fDialogueFadeSecondsIn` | 2 | Duck fade in |
| `fDialogueFadeSecondsOut` | 1 | Duck fade out |
| `fRadioDialogMute` | 0.5 | Radio attenuation during dialogue |
| `fDialogueHeadPitchExaggeration` | 2.0 | LIP head-pitch scale |
| `fDialogueHeadRollExaggeration` | 2.0 | LIP head-roll scale |
| `fDialogueHeadYawExaggeration` | 2.0 | LIP head-yaw scale |

`[documented: GECK Complete List of GameSettings]` `[observed]` [GECK INI Settings](https://geckwiki.com/index.php?title=INI_Settings)

`[decomp lead: MO/DoSpeechLoadLipFiles, HP/UpdateDialogue, FG/GetSpeechDelay]` **Hypothesis.** A line’s playback length is the LIP duration plus a speech delay, or the sound duration when the sound is longer; without a LIP it is the text length times the subtitle delay plus the fallback delay. The subtitle appears with the line and is cleared after the line plus its linger. The next response starts only after the current sound handle stops and the lip wait clears. Probe: one voiced line with a LIP, one voiced line without a LIP, and one unvoiced line, all with the same text; record start, subtitle clear and next-line time.

### Radio conversations

A radio station uses the Radio tab of a quest and the `RadioHello` topic instead of `HELLO`. With continuous broadcast on, the station generates a new conversation as soon as the previous one ends. With broadcast off it plays static unless a conversation is started manually. [GECK Radio Stations](https://geckwiki.com/index.php?title=Radio_Stations)

Songs are `INFO` responses whose Sound field names a `SOUN`; the sound plays instead of the voice file. [GECK Radio Stations](https://geckwiki.com/index.php?title=Radio_Stations) [fopdoc INFO](https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html) The station update interval defaults to 250 ms. `[observed]` [GECK INI Settings](https://geckwiki.com/index.php?title=INI_Settings) `[decomp lead: FR/UpdateStation]` **Hypothesis.** The station polls on that interval, advances when the current line duration has elapsed, inserts a short guard after an advance, and stops the previous line before starting the next. Probe: one station, two songs of known length, and a timestamped capture of the gap.

## Radio stations

### Station records

A radio station is a `TACT` with the Radio Station flag set. It has a looping sound, a voice type and a radio template. [fopdoc TACT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/TACT.html) [GECK TalkingActivator](https://geckwiki.com/index.php?title=TalkingActivator) Continuous Broadcast sets the default on/off state; Non-Pipboy hides the station from the Pip-Boy; the radio template is a `SOUN` that controls station attenuation. [GECK TalkingActivator](https://geckwiki.com/index.php?title=TalkingActivator)

The station reference’s `XRDO` supplies range radius, broadcast range type, static percentage and an exterior position reference. [fopdoc REFR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html) Range types are radius, everywhere, worldspace and linked interiors, linked interiors, and current cell only. [fopdoc REFR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html) The GECK reference page names the playable choices as Worldspace, Connected interior cells, Everywhere and Radius. [GECK Reference](https://geckwiki.com/index.php?title=Reference) fopdoc adds current cell only.

Documented engine bugs matter for parity:

- A scripted talking activator has no distance attenuation in New Vegas. [GECK TalkingActivator](https://geckwiki.com/index.php?title=TalkingActivator)
- Radius broadcast does not work in child worldspaces, but does work in interiors of child worldspaces. [GECK Reference](https://geckwiki.com/index.php?title=Reference)
- `SetTalkingActivatorActor` does not make `IsTalkingActivatorActor` return true. [GECK TalkingActivator](https://geckwiki.com/index.php?title=TalkingActivator)

### Signal strength and static

`XRDO` static percentage is the fraction of the radius that plays static. [fopdoc REFR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html) [GECK Reference](https://geckwiki.com/index.php?title=Reference) `[decomp lead: FR/Update]` **Hypothesis.** For a radius station, signal starts at 100 and falls linearly from the static boundary to zero at the outer radius:

```text
staticBoundary = 1 - staticPercent / 100
ratio = distance / radius
if ratio > staticBoundary:
    signal = 100 - (ratio - staticBoundary) / (1 - staticBoundary) * 100
```

`[decomp lead: FR/UpdateStation]` **Hypothesis.** The static loop is mixed under the station at a volume raised to a power, and the station is silent outside the radius for that range type. Probe: one station at radius 5000 and static 25 percent, sampled at 0, 2500, 3750, 5000 and 6000 units.

### Pip-Boy and world receivers

The Pip-Boy radio and a world radio are separate receivers of the same station. The GECK guide for custom stations says world radios need a `_mono` copy of the song next to the normal file; without it the world radio can be silent or stutter when the Pip-Boy plays the same station. [GECK Creating Radio Stations](https://geckwiki.com/index.php?title=Creating_Radio_Stations) This is a content convention, not a record field.

`fRadioDialogMute` defaults to 0.5. `[observed]` [GECK INI Settings](https://geckwiki.com/index.php?title=INI_Settings) `[decomp lead: AM, FM]` **Hypothesis.** Dialogue attenuates radio rather than stopping it. The radio has its own bus and its own secondary multiplier; the dialogue duck applies to that multiplier, while the music bus is ducked separately. Probe: play a station and a music media set, start a conversation, and measure both buses.

## Save-visible audio state

| State | Evidence |
| --- | --- |
| Radio enabled, tuned station, station broadcast state, receiver list | `[decomp lead: FR]` **Hypothesis.** The radio subsystem saves the tuned station and broadcast flags; a reload resumes the station, not the exact sample. Probe: save mid-song and reload. |
| Current radio conversation, line and elapsed time | `[decomp lead: FR/UpdateStation]` **Hypothesis.** The conversation pointer and elapsed line time are saved with the station; a reload continues or restarts the line. Probe: save 10 s into a 30 s song and compare. |
| Media set, current track and crossfade | `[decomp lead: FM]` **Hypothesis.** Music state is rebuilt from the current location on load; the exact track and fade position do not persist. Probe: save during a battle-to-explore crossfade. |
| Region and acoustic loops | `[decomp lead: FA]` **Hypothesis.** Loops are rebuilt on cell attach from the region, acoustic space and time of day; they are not saved as active handles. Probe: save inside a region with a loop. |
| Voice line and lip animation | `[decomp lead: MO, HP, LIP]` **Hypothesis.** A load interrupts the current line; the LIP animation is transient FaceGen state. Probe: save during a line and reload. |
| Mixer volumes and device | `[observed]` Stored in preferences/INI, not the save. |

## Acceptance tolerances

[Acceptance](acceptance.md#audio) owns the protocol. The audio claim is a cue schedule plus an envelope, not sample-accurate output. The canonical comparison:

- Cue identity, order and multiplicity are exact.
- Onset within 20 ms.
- Duration within 2 percent.
- Gain within 0.5 dB.
- Envelope correlation at least 0.98 over 100 ms windows.
- Spectral centroid within 5 percent.
- Repeated cues compare as loudness distributions.

[Acceptance](acceptance.md#tolerances) already carries the channel table. Audio is an `L4` presentation channel; cue identity and record resolution are `L0`; region, radio, impact and conversation rules are `L2` or `L3`.

Audio-specific additions this page proposes:

| Check | Lane | Proposed tolerance |
| --- | --- | --- |
| Six bus gains | `bounded` | 0.5 dB per bus; identity of the bus exact |
| Attenuation at five curve points | `bounded` | 0.5 dB at each sampled distance; inner/outer distance exact |
| Loop point and seam | `bounded` | Loop start/end exact in decoded samples; no seam above the noise floor |
| Priority eviction | `exact` | The set of stopped cues and their order exact |
| Region one-shot chance | `statistical` | Pre-registered sample size; total variation at most 0.05 |
| Radio signal curve | `bounded` | Signal at sampled distances within 1 percentage point; static onset within 2 percent of radius |
| Impact material choice | `exact` | `IPCT` identity exact; onset and gain bounded |
| Impact throttle | `bounded` | Repeat inside 150 ms suppressed; after the window played |
| Voice file pairing | `exact` | Path, file stem, response number and LIP presence exact |
| Lip viseme timing | `bounded` | One 30 Hz frame (33 ms); morph weight within 0.05 |
| Dialogue duck | `bounded` | 0.5 dB gain; fade duration within 2 percent |
| Subtitle and next-line timing | `bounded` | Onset 20 ms; subtitle clear and next line within 50 ms |

The lip and radio rows are proposals, not existing tolerances. Calibrate them on the oracle before they gate a release.

Negative controls:

- Mute one cue. The schedule check must fail.
- Delay one cue by 50 ms. The onset check must fail.
- Send the same cue to the wrong bus. The gain check must fail.
- Swap two loop points. The seam check must fail.
- Move the radio static boundary by 10 percent. The signal check must fail.
- Remove one LIP. The viseme check must fail while the audio schedule still passes.

## Candidate checks before design

Each probe is small and produces one expected value.

1. **Bus routing.** Play one `SOUN` through `PlaySound`, one dialogue line and one radio song; move each menu slider and record which cue changes.
2. **Attenuation curve.** Place an emitter with a known 0/50/100 curve and record gain at the inner radius, three midpoints and the outer radius.
3. **Priority eviction.** Fill the cache with low-priority loops, then play a high-priority impact; record which handles stop.
4. **Loop envelope.** Play a `Loop`, an `Envelope Fast` and an `Envelope Slow` sound; stop each and record the release.
5. **Time window.** Set a loop to 21:00–06:00 and record the fade at dusk and dawn.
6. **2D versus 3D.** Play the same stereo file with `2D`, `2D radius` and normal 3D; record position and gain.
7. **Region sound.** Stand in a one-sound region at 100 percent chance and record start, fade, position and stop; then repeat at 10 percent.
8. **Acoustic space bug.** Put an `ASPC` in an interior cell in vanilla and with the community fix; record whether the loop and reverb appear.
9. **Impact material.** Hit all twelve `IPDS` materials with one weapon and record the `IPCT`, sound and detection level.
10. **Impact throttle.** Fire the same collision twice inside 100 ms and once after 300 ms; count the cues.
11. **Radio range.** Walk a radius station from centre to beyond the radius; record signal, static onset and cutoff.
12. **Radio conversation.** Toggle continuous broadcast and record conversation generation, static and song transitions.
13. **Voice pairing.** Join one archive’s voice files to `INFO` records; confirm the quest/topic truncation and the DLC FormID rule.
14. **Line timing.** Record a voiced line with LIP, a voiced line without LIP and an unvoiced line; measure subtitle and next-line timing.
15. **Media set.** Trigger battle, then explore; record intro, loop, outro, fade and recovery.

## Open decisions

1. Which audio backend and mixer reproduce the six buses, and is the second per-bus multiplier part of the contract or an implementation detail?
2. Do we reproduce the vanilla acoustic-space bug and the child-worldspace radio-range bug, or declare them known differences?
3. Is the voice filename truncation and plugin-local FormID rule confirmed by a full retail archive join, or does the project need an oracle probe per DLC?
4. Does lip parity mean playing the shipped LIP correctly only, or also generating compatible LIP files from new WAV and text?
5. Is the LIP container adopted as a decoded semantic format, or must the project reproduce its exact byte layout?
6. What is the exact attenuation interpolation and how is the five-point curve sampled?
7. How much of the media location controller, faction music and three-ring audio marker behaviour is in scope for the first audio milestone?
8. Is radio signal strength and static percentage a parity rule, or a presentation approximation until an oracle capture exists?
9. What is the canonical output device, sample rate and mix for audio acceptance, and how is a 24 kHz voice asset resampled?
10. Do localised voice sets, lip pairs and string-table variants ship as one matrix, or is each locale a separate oracle set?

## Sources

### Decompilation leads

Paths are relative to the decompilation root. They locate a behaviour only; none is a name to copy into code.

- `bsaudio/bsaudiomanager.cpp` — manager singleton, message queue, cache, volume buses, listener, update and pause.
- `bsaudio/bsgamesound.cpp` — sound object, priority comparison, distance update, start/end time, loop fields.
- `bsaudio/bssoundhandle.cpp` — handle facade and priority.
- `fallout_shared/tessound.cpp` — `SOUN` load, default attenuation curve and time conversion.
- `fallout/audio/falloutaudio.cpp` — region and acoustic loop playback, weather and time filter, one-shot placement.
- `fallout/audio/falloutaudiomedia.cpp` — media sets, music type, fades and volume.
- `fallout/audio/falloutradio.cpp` — station state, signal strength, static, Pip-Boy update and save.
- `fallout/audio/impactmixer.cpp` — material selection, collision throttle, footstep and impact playback.
- `fallout_shared/tesregiondatasound.cpp` — `RDSD`, `RDSI`, `RDSB` and legacy music fields.
- `fallout_shared/audiomarkerdata.cpp` — audio marker layer triggers.
- `fallout_shared/lipsynchanim.cpp`, `staging/blk_004c0000_od.cpp` — LIP header, zero-run decompression, frame channels and keyframe insertion.
- `fallout/ai/mobileobject.cpp` — voice path, lip task, line duration and distance.
- `fallout/ai/highprocess.cpp` — dialogue update, greet timer and next-response gating.
- `fallout/ai/dialoguepackage.cpp` — conversation package and line playback.
- `fallout/ai/lipsyncbackgroundmanager.cpp` — background lip load and cancel.
- `fallout_shared/facegen/bsfacegenanimationdata.cpp` — speech keyframes, transition and speech delay.
- `fallout_shared/tesobjectrefr.cpp` — dialogue distance and reference sound data.
- `include/BSAudioManager.h`, `BSAudio.h`, `BSGameSound.h`, `TESSound.h`, `LipSyncAnimation` declarations — layout and enum leads.

### Public documentation

- fopdoc, Fallout: New Vegas records: [`SOUN`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SOUN.html), [`MUSC`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MUSC.html), [`MSET`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MSET.html), [`IPCT`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IPCT.html), [`IPDS`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IPDS.html), [`ASPC`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ASPC.html), [`REGN`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REGN.html), [`WTHR`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WTHR.html), [`TACT`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/TACT.html), [`VTYP`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/VTYP.html), [`DIAL`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/DIAL.html), [`INFO`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html), [`CELL`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html), [`REFR`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html), [Sound Levels](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Values/Sound%20Levels.html).
- GECK Wiki: [Sound](https://geckwiki.com/index.php/Sound), [Acoustic Space](https://geckwiki.com/index.php?title=Acoustic_Space), [Regions](https://geckwiki.com/index.php?title=Regions), [ImpactData](https://geckwiki.com/index.php?title=ImpactData), [Media Set](https://geckwiki.com/index.php?title=Media_Set), [Media Location Controller](https://geckwiki.com/index.php?title=Media_Location_Controller), [Music Type](https://geckwiki.com/index.php?title=Music_Type), [Radio Stations](https://geckwiki.com/index.php?title=Radio_Stations), [Creating Radio Stations](https://geckwiki.com/index.php?title=Creating_Radio_Stations), [TalkingActivator](https://geckwiki.com/index.php?title=TalkingActivator), [Reference](https://geckwiki.com/index.php?title=Reference), [VoiceType](https://geckwiki.com/index.php?title=VoiceType), [Conversation Tab](https://geckwiki.com/index.php?title=Conversation_Tab), [Dialogue Package](https://geckwiki.com/index.php?title=Dialogue_Package), [StartConversation](https://geckwiki.com/index.php?title=StartConversation), [Say](https://geckwiki.com/index.php?title=Say), [Facial Animation](https://geckwiki.com/index.php?title=Facial_Animation), [Weapons](https://geckwiki.com/index.php?title=Weapons), [INI Settings](https://geckwiki.com/index.php?title=INI_Settings), [Complete List of GameSettings](https://geckwiki.com/index.php?title=Complete_List_of_GameSettings).
- Fallout Wiki: [LIP File Format](https://fallout.wiki/wiki/LIP_File_Format) — Fallout 2 format, not FNV; [Fallout.ini](https://fallout.wiki/wiki/Fallout.ini) — audio setting defaults.
- [Acceptance](acceptance.md#audio) — cue and envelope protocol, tolerances and negative controls. [Formats and DLC](formats-dlc.md#voice-sound-and-music) — OGG, LIP, WAV, MP3 and archive inventory. [Actors and animation](actors-animation.md#face-morphs) — FaceGen morphs and lip application. [World](world.md#regions) — region geometry, weather and streaming.

# Platform and performance

Research ticket #186. The Linux and Windows 64-bit envelope for OpenFNV: supported hardware, graphics API, frame budgets, memory ceilings, load-time targets, display modes, controllers, crash and log behaviour, and the 64-bit affordances that are allowed or forbidden.

Settled decisions live in [ADR 0011](../adr/0011-platform-contract.md); the decisions section below is the research record.

This page records a contract proposal, not a measured release. No retail capture was made for it. The original game's published requirements and behaviour are tagged `[documented]`. The recorded slice is tagged `[measured]`. Every number that is a target rather than a fact is tagged `[proposal]` and needs user approval or a release-build measurement before it becomes a gate.

The local decompilation is an information aid, not authority. This page does not use its code, identifiers, comments, structure or assets. Frame-clock facts are linked to [Runtime](runtime.md) and the settled rule in [ADR 0009](../adr/0009-engine-parity-contract.md), not restated from a disassembly.

## Source and tags

- `[documented]` — owned by a public store page, platform document, engine document, format/API reference, or a repository decision.
- `[measured]` — recorded from this repository's slice. The build, machine and scene are named.
- `[proposal]` — a target or policy that needs user approval, or a release-build measurement, before it gates a release.
- `[hypothesis]` — an unconfirmed claim that needs a retail check.
- `[gap]` — no fact or measurement exists yet. A gap is not a licence to invent one.

## Scope and neighbours

This page owns the platform envelope and the budgets that constrain every subsystem. It does not own the behaviour inside them:

- [Acceptance](acceptance.md) owns the oracle, scenario layers, tolerance ladder, evidence rules and release gates.
- [Rendering](rendering.md) owns the draw path, materials, shaders, image spaces and image-parity tiers.
- [Physics](physics.md) owns Havok-to-Rapier mapping, collision layers and the solver boundary.
- [Settings and localisation](settings-localisation.md) owns the TOML schema, display option inventory and settings precedence.
- [UI and input](ui-input.md) owns the original controller map, deadzones, key bindings and menu input.
- [Runtime](runtime.md) owns the frame phases, timer model and 32-bit hazards; [ADR 0009](../adr/0009-engine-parity-contract.md) settles the engine-level clock and determinism rules.

The target platforms are Linux x86_64 and Windows x86_64. macOS, 32-bit builds, consoles, mobile and web are out of scope for this plan.

## Platform envelope

The original is a 32-bit Direct3D 9.0c Windows game. PCGamingWiki records the executable as 32-bit and notes that the LAA flag may be needed on modern Windows; the store lists Windows XP, Vista and 7. `[documented: PCGamingWiki, Fallout: New Vegas; Steam store API, app 22380]`

OpenFNV is a native 64-bit Bevy application. It cannot use the original's D3D9 device, Havok x86 solver or Win32 ABI. That is an implementation difference, not a free choice to change behaviour.

| Envelope | Original | OpenFNV proposal | Status |
| --- | --- | --- | --- |
| Architecture | 32-bit x86 | x86_64 only | `[documented]` / `[proposal]` |
| Windows | XP, Vista, 7 | Windows 10 22H2 or later | `[documented]` / `[proposal]` |
| Linux | Not shipped | x86_64, Vulkan, X11 or Wayland | `[proposal]` |
| Graphics API | Direct3D 9.0c | Vulkan 1.3 or DX12 | `[documented]` / `[proposal]` |
| OpenGL fallback | Not applicable | Not supported for play; diagnostic only | `[proposal]` |
| Software renderer | Not applicable | Not supported for play; tests only | `[proposal]` |
| System RAM | 1–2 GB | 8 GB minimum | `[documented]` / `[proposal]` |
| GPU memory | 256–512 MB | 2 GB minimum at 1080p | `[documented]` / `[proposal]` |
| Storage | 10 GB | 25 GB free including DLC and caches | `[documented]` / `[proposal]` |

The store API lists 2 GB as the minimum; the public compatibility table lists 1 GB minimum and 2 GB recommended. `[documented: Steam store API, app 22380; PCGamingWiki, Fallout: New Vegas]` Treat 2 GB as the documented floor.

The OS change is unavoidable. wgpu's DX12 backend requires Windows 10 or later, and current graphics drivers no longer support XP, Vista or 7. `[documented: wgpu, supported platforms]` This is a platform-envelope break, not an in-game parity break. The user must approve it explicitly.

### Hardware tiers

These are candidate tiers, not a published hardware list. They must be validated on real machines before release. `[proposal]`

| Tier | CPU | RAM | GPU / API | Storage | Target |
| --- | --- | --- | --- | --- | --- |
| Minimum | 4 cores, 2.5 GHz, SSE2 | 8 GB | Vulkan 1.3 or DX12 FL 11_0, 2 GB VRAM | 25 GB HDD | 1080p, 30 fps, low |
| Reference | 6 cores / 12 threads, 3.5 GHz | 16 GB | 6 GB VRAM, current driver | NVMe | 1080p, 60 fps, high |
| Recommended | 8 cores / 16 threads | 32 GB | 8 GB VRAM, current driver | NVMe | 1440p, 60 fps, high |

The recorded slice machine is a Ryzen 7 5800X3D, 32 GB RAM and a Radeon RX 9070 XT on Linux RADV, at 1280x720. `[measured]` It is a development reference, not the minimum tier.

The API floor is deliberately conservative. Vulkan 1.3 and DX12 avoid the older extension fallbacks and match what Bevy 0.19.1 and wgpu 29.0.4 exercise on the slice. `[documented: Bevy 0.19 Linux dependencies; wgpu supported platforms]` The exact limits and features Bevy requests must be treated as the real floor; `openfnv doctor` should report the adapter, backend, driver, VRAM and any missing feature, and `run` should refuse a software adapter unless the user passes an explicit test override. `[proposal]`

OpenGL is not a support tier. wgpu lists it as second-tier, and Bevy's GL path is not a reliable target for a 3D game. `[documented: wgpu supported platforms]` A GL fallback would turn a clear unsupported-hardware error into a slow, visually different game.

## Frame budgets and target frame rates

The original does not publish a target frame rate. It has a variable frame clock and a documented `iFPSClamp` setting, default 0, which pins the game to a target; the same documentation says that at 0 the game stutters to keep synchronisation, and that missing the target changes game speed. `[documented: GECK, INI Settings]` The practical working point is 60 fps; public performance guidance treats 120+ as requiring a third-party fix. `[documented: PCGamingWiki, Fallout: New Vegas]`

The settled engine rule is in [ADR 0009](../adr/0009-engine-parity-contract.md): reproduce the original variable clock and its clamp, and use a fixed 60 Hz step only for deterministic tests and captures. The exact floor, ceiling and first-frame values remain a hypothesis in [Runtime](runtime.md). This page therefore sets render budgets, not a new simulation clock.

| Tier | Render target | Frame budget | p99 frame | 1% low | Notes |
| --- | --- | --- | --- | --- | --- |
| Minimum | 1080p, 30 fps | 33.3 ms | 50 ms | 24 fps | `[proposal]` |
| Reference | 1080p, 60 fps | 16.7 ms | 25 ms | 48 fps | `[proposal]` |
| Recommended | 1440p, 60 fps | 16.7 ms | 25 ms | 48 fps | `[proposal]` |
| High refresh | 1080p, 120 fps | 8.3 ms | 12.5 ms | 96 fps | Extension, not parity `[proposal]` |

- Default the release to 60 fps with vsync (a 60 Hz present mode or a frame cap). Expose the `iFPSClamp` equivalent and an unlocked mode, but do not treat either as a parity claim. `[proposal]`
- Main-thread work should stay at or below half the frame budget; GPU work should stay within the budget. `[proposal]`
- After the first cell is loaded, no main-thread frame should exceed 50 ms. `[proposal]`
- Do not add a high-resolution delta that replaces the original clamp. A faster renderer must not make the game simulate faster. Link the clock rule to ADR 0009; do not invent a second one here.
- Test the frame-rate matrix at 30, 60 and 144 fps. Acceptance scenarios use the fixed test step from ADR 0009, not the render rate. `[proposal]`
- The current slice has no release-build frame measurement. `[gap]` Software-Vulkan traces are not a hardware performance claim; a recorded llvmpipe trace shows 33 ms p50, 61 ms p95 and 97 ms p99 at 1280x720, which is why software adapters are excluded from play. `[measured]`

## Memory ceilings

The original is limited by its 32-bit address space: 2 GB by default, 4 GB with the LAA flag on 64-bit Windows. `[documented: Microsoft Learn, memory limits; PCGamingWiki, Fallout: New Vegas]` A 64-bit process on 64-bit Windows has a 128 TB user address space, but the contract must be a physical-memory budget, not an excuse to retain everything. `[documented: Microsoft Learn, memory limits]`

Settled figures already exist in the repository:

- The asset source cache is bounded at 256 MiB by default ([ADR 0003](../adr/0003-asset-source.md)). This is a budget, not a target to raise.
- A compressed record is capped at 64 MiB when inflated ([ADR 0002](../adr/0002-plugin-record-model.md)).

Everything else is a proposal pending a release-build measurement:

| Budget | Base game, 1080p | All DLC, 1440p | 4K | Status |
| --- | --- | --- | --- | --- |
| Process working set | 2 GiB | 4 GiB | 6 GiB | `[proposal]` |
| Commit or swap | 3 GiB | 6 GiB | 9 GiB | `[proposal]` |
| GPU memory | 2 GiB | 4 GiB | 8 GiB | `[proposal]` |
| Asset cache | 256 MiB | 256 MiB | 256 MiB | `[documented: ADR 0003]` |
| Growth after warm-up | 5 percent over 1 hour | 5 percent over 1 hour | 5 percent over 1 hour | `[proposal]` |

Rules:

- A larger cache, prefetch buffer or decompression buffer is allowed only inside these ceilings. It must not change which cells, references, LODs or actors are active.
- No unbounded cache. Every cache has a budget, an eviction rule and a metric.
- A memory-pressure path must reduce cache or prefetch, not change simulation behaviour. Unloading gameplay state to save memory is a parity break, not an optimisation.
- Record peak working set, commit and VRAM in the performance report. A number without the scene and settings is not evidence.

## Load-time targets

The original publishes no load-time target. Its cell streaming is part of the engine, not a documented service level. `[gap]` The only honest anchors are the recorded slice and a release-build measurement.

Recorded slice, debug build, reference machine, hardware Vulkan:

- Process start to the 25-cell Goodsprings ring ready: 14.6 s. `[measured]`
- Ring contains 25 cells, 1810 static references and 1628 colliders; the target cell has 130 references and 105 colliders. `[measured]`
- Individual first-time cell loads in that run took roughly 0.5–3.4 s. `[measured]`
- The streaming rework recorded ring moves at about 1 ms of scheduling work. `[measured]`
- A recorded trace shows a 176 ms main-schedule frame during first-seen BSA texture reads; the run used a software Vulkan adapter, so treat it as an I/O stall observation, not a GPU number. `[measured]`

The debug numbers are an engineering input, not a target. A release build with cached shaders and prefetching must beat them.

| Milestone | Reference proposal | Minimum proposal | Notes |
| --- | --- | --- | --- |
| Process start to main menu | 5 s | 10 s | `[proposal]` |
| New game or load to interactive | 10 s | 20 s | `[proposal]` |
| Cell boundary, warm cache | no main-thread stall longer than 50 ms | no stall longer than 100 ms | `[proposal]` |
| Background cell load | 250 ms per cell | 500 ms per cell | `[proposal]` |
| First use of a shader or pipeline | 100 ms | 200 ms | `[proposal]` |
| Save load | 5 s | 10 s | `[proposal]` |

Rules:

- Measure release builds, not debug builds. Record the build profile, commit, driver, settings, scene, cache state and run count.
- Report p50, p95 and p99 over at least three runs. A single run is an anecdote.
- Prefetch the next ring before the boundary. A cell load that blocks the main thread is a failure even when the average is good.
- Precompile shaders and pipelines at load or during the loading screen. First-use compilation is a hitch.
- No wall-clock sleeps in acceptance. Loading is observed by a predicate; the timeout is a failure, not a pass. This is the boundary rule in [Acceptance](acceptance.md).

## Resolution and display modes

The original exposes windowed and fullscreen modes, `iSize W/H`, fullscreen and present-interval settings, MSAA up to 8x, anisotropy up to 15 samples, and 4K, ultrawide and multi-monitor resolutions. Borderless fullscreen is not native; public guides use an external tool. `[documented: PCGamingWiki, Fallout: New Vegas; GECK, INI Settings; Settings and localisation](settings-localisation.md)`

The slice default is a 1280x720 resizable window with `AutoVsync`, and `F5` toggles unlocked presentation ([ADR 0007](../adr/0007-render-baseline.md)). That is a development default, not the release default.

The OpenFNV column below is the proposal. `Parity` means the proposal is a parity claim; `Extension` or `Not parity` means it is allowed only as a documented difference. `[proposal]`

| Mode | Original | OpenFNV proposal | Parity |
| --- | --- | --- | --- |
| Windowed | Yes | Yes, resizable | Parity |
| Fullscreen exclusive | Yes | Yes | Parity |
| Borderless fullscreen | External tool only | Optional extension | Not parity |
| Vsync | Present interval | Yes, default on | Parity |
| Unlocked refresh | Possible; physics risks | Optional, dev toggle | Extension |
| 4:3, 5:4, 16:10, 16:9 | Yes | Yes, 640x480 to 3840x2160 | `[proposal]` |
| 21:9 ultrawide | Via INI/launcher | Best effort, no parity claim | `[proposal]` |
| Multi-monitor | Via INI/Eyefinity | Out of parity scope until measured | `[gap]` |
| MSAA | Up to 8x | 1x, 2x, 4x, 8x where supported | `[proposal]` |
| Anisotropic filtering | Up to 15 samples | 1x–16x | `[proposal]` |

Presentation rules:

- Default FOV is the documented world FOV of 75 degrees. `[documented: GECK, INI Settings]` The capture convention is owned by [Acceptance](acceptance.md#images); do not replace it with a fixed vertical FOV. The working assumption is a Hor+ rule, where the vertical angle is preserved and the horizontal angle grows at wider aspect ratios, but the convention needs an oracle check before it becomes a parity claim. `[hypothesis]`
- The HUD must use the original safe-zone and scaling rules at every supported aspect ratio. That is an input/UI fact, owned by [UI and input](ui-input.md) and [Settings and localisation](settings-localisation.md).
- Apply resolution and mode changes without restarting where the platform allows it. If a mode change fails, keep the previous mode, log the failure and show a clear message. Do not leave a black window. `[proposal]`
- MSAA off is the deterministic fixture default ([ADR 0007](../adr/0007-render-baseline.md)); MSAA is a presentation option, not an acceptance shortcut.
- Do not add a default 21:9 or multi-monitor mode and call it parity. It is an extension until a retail capture proves the HUD, FOV and culling behaviour.

## Controller support

The original supports XInput-compatible controllers with Xbox prompts and DirectInput controllers with their own prompts; the public compatibility table also lists PlayStation controllers with PlayStation prompts. It recognises only the gamepad assigned to Player 1. Rumble is a setting, and the controller can be disabled. `[documented: PCGamingWiki, Fallout: New Vegas; UI and input](ui-input.md)`

The exact default Xbox 360 map, deadzones and menu navigation are owned by [UI and input](ui-input.md). Do not restate the button table here.

The current workspace pins Bevy with default features off and does not enable `bevy_gilrs`, so gamepad input is absent. `[documented: repository manifest]` That is the first implementation gap.

The proposal column below is a target. A pad family that misses it is a known difference, not a silent fallback. `[proposal]`

| Requirement | Proposal | Status |
| --- | --- | --- |
| XInput / Xbox 360, One, Series | Required; same default map | `[proposal]` |
| DirectInput pads | Best effort through gilrs; map to the same actions | `[proposal]` |
| PlayStation pads | Best effort; same actions; prompts only when the device is identifiable | `[proposal]` |
| Player 1 only | Match the original's single-pad rule | `[proposal]` |
| Hot-plug | Connect and disconnect without restarting | `[proposal]` |
| Rumble | Honour the rumble setting when the device supports it | `[proposal]` |
| Disable controller | Provide the equivalent of the original disable setting | `[proposal]` |
| Deadzone and response | Measure the original's radial deadzone and menu deadzone; do not guess | `[hypothesis]` |
| Prompts | Match the connected device family; Xbox is the default | `[proposal]` |
| Keyboard and mouse | Fully supported; no gameplay advantage over a pad | Parity |

Controller rules:

- Add `bevy_gilrs` (which enables `gamepad`) to the workspace. Bevy's default platform set includes `bevy_gilrs`; this workspace deliberately does not. `[documented: Bevy 0.19 Cargo features]`
- Use one input abstraction for pad, keyboard and mouse. Menu and gameplay actions consume the same semantic commands.
- Do not add aim assist, auto-aim, a different deadzone or a different response curve by default. Those change the feel and are not parity.
- Steam's store label says "Partial Controller Support"; the public compatibility table says full support with a Player 1 limitation. `[documented: Steam store API; PCGamingWiki]` Treat the full Xbox map as the parity floor, and record any pad family that falls short as a known difference.

## Crash and log behaviour

No public crash-report format or user-facing crash log is documented for the original. `[gap]` Crash handling is therefore an OpenFNV quality contract, not a parity feature. It must not change gameplay.

The current app already owns logging: a daily rolling file under the OpenFNV data directory, console output, a panic hook that logs before the default hook, an opt-in Trace Event Format report, and `AppExit` mapped to an exit code. `[documented: repository]`

| Concern | Contract | Status |
| --- | --- | --- |
| Run log | Daily `OpenFNV.log` under the data directory; INFO by default; no retail path; no user name; no asset contents | `[proposal]` |
| Trace | `--trace` writes a Trace Event Format report under `traces/`; records OpenFNV spans and the `main app` frame, not every Bevy span; opt-in only | `[documented: repository]` |
| Panic | Panic hook writes the panic, build, OS, adapter and a backtrace to the run log and a crash report | `[proposal]` |
| Crash report | `crash-<time>.txt` beside the run log; last log lines; no retail path; local only | `[proposal]` |
| Minidump | Windows: optional small minidump; Linux: rely on the system core pattern; never upload automatically | `[proposal]` |
| Device loss | Recreate the renderer once; repeated loss stops with a clear error | `[proposal]` |
| Out of memory | Stop rendering, log the condition, exit non-zero; do not continue in a degraded hidden state | `[proposal]` |
| Save integrity | Write to a temporary file, fsync, rename, keep the previous save; never leave a partial save | `[proposal]` |
| Missing required asset | Fail the load with the asset identity and a diagnostic | `[proposal]` |
| Missing optional asset | Warn once, record a known difference, and never substitute an invented asset | `[proposal]` |
| Network | No telemetry and no automatic upload; crash reports stay local | `[proposal]` |
| Retention | Keep the last 10 runs or 30 days, whichever is smaller | `[proposal]` |
| Exit codes | 0 success, 1 user/config error, 2 data error, 3 renderer/device error, non-zero on panic | `[proposal]` |

Rules:

- The current startup line prints the resolved game-data directory. Release logging must replace that with a source tag and a plugin-set hash; no absolute retail path belongs in a log. `[gap]`
- The current cell loader warns and skips malformed references and missing models. That is a development policy, not a release parity policy. Classify every load failure as required or optional before release. `[gap]`
- Tracing must not slow the frame rate it measures. The trace filter keeps OpenFNV spans and the `main app` frame boundary; a full Bevy trace is available through `RUST_LOG` at a known frame-rate cost. `[documented: repository]`
- The game must not silently exit. A fatal error writes the reason, flushes the log and returns a non-zero code.
- Crash reports must not contain retail data, save contents, user names or absolute paths. If a backtrace includes a build path, strip it.
- A save failure must keep the previous save and tell the player. A crash during save must not corrupt the previous file.
- Do not add a crash-recovery mode that restores a different state than the original would after a restart.

## 64-bit benefits and parity limits

The 64-bit build exists to remove the 32-bit address-space wall and to use native x64 libraries. It is not a licence to change the game. The useful distinction is between implementation affordances, which are invisible, and observable state, which is not. The two lists below are the proposed policy and need user approval. `[proposal]`

### Allowed

| Affordance | Condition |
| --- | --- |
| 64-bit address space; no LAA or 4 GB patch | No gameplay or save-visible effect |
| Larger asset, mesh, texture and audio caches | Inside the memory ceilings; no change to streaming, LOD, activation or processing |
| 64-bit file I/O and memory mapping | File formats keep their documented 32-bit fields |
| Native x64 Rapier solver | Physics acceptance stays within the bounded tolerance in [Physics](physics.md) |
| 64-bit internal timers and counters | The parity-visible clock keeps its original tick semantics and clamp |
| 64-bit internal handles, indices and pointers | FormIDs stay 32-bit; the compile index stays 8-bit; the load-order cap stays 255 plugins total, including the base master |
| Multithreading and prefetch | Ordering at every acceptance boundary is unchanged |
| Crash reports and better diagnostics | Local only; no gameplay effect |
| Higher resolution and refresh presentation | The frame clock and simulation rules are preserved |
| Linux support | Same observable behaviour as Windows within the bounded lane |

### Not allowed

| Break | Why it is forbidden |
| --- | --- |
| Widening FormIDs, the compile index or the 255-plugin cap | Changes load-order winners, record identity and save-visible state |
| Changing the RNG width, algorithm, seed or stream identity | Changes outcomes and distributions; the original stream is a hypothesis, not a free choice |
| Replacing the variable clock or its clamp with a raw high-resolution delta | Changes physics, timers, animation and script timing |
| Using `f64` for gameplay maths where the original uses `f32` | Changes rounding and can change outcomes at boundaries |
| Using extra memory to load more cells, farther LOD or more actors | Changes what the player sees and which AI/process levels run |
| Changing actor counts, process levels or AI activation because the machine is faster | Changes combat, detection and scripts |
| Shipping "better" shadows, AA, filtering, draw distance or textures by default | Presentation parity is judged by [Acceptance](acceptance.md#images), not by intent |
| Different gameplay on Linux and Windows | Cross-platform differences are bounded, not a second ruleset |
| Fixing an observable original bug by default | It is a known difference with an owner and an expiry, or it is not done |
| A save format that cannot represent the original state | The own format must cover the state; original `.fos` compatibility is out of scope |

### Determinism boundary

Rapier is locally deterministic by default. Cross-platform determinism requires its `enhanced-determinism` feature and IEEE-754-compliant inputs; enabling it conflicts with `simd8`. `[documented: Rapier, determinism]` The workspace uses `rapier3d` without that feature. `[documented: repository manifest]`

The contract is therefore:

- Same build, same platform, same seed and same input timeline: exact for deterministic checks. `[documented: ADR 0009]`
- Linux versus Windows: bounded tolerances, not bit-identical physics. `[documented: ADR 0009]`
- If a scenario needs cross-platform bit identity, enable `enhanced-determinism`, accept the performance cost and re-baseline. That is a separate decision, not a default.
- Do not widen the RNG or use a 64-bit generator to improve "quality". The original stream is a parity risk, not a quality knob.

## Verification and release gates

`openfnv doctor` is the platform check. It should report the OS, architecture, CPU, RAM, adapter, backend, driver, VRAM, supported display modes, connected gamepad, OpenFNV data directory, game-data source, plugin count and settings hash. It must not print a retail path in a form that is meant to be shared. `[proposal]`

The platform matrix is:

| Job | Platform | What it proves |
| --- | --- | --- |
| Build and unit tests | Linux x86_64 | Rust, formats, engine logic |
| Build and unit tests | Windows x86_64 | Rust, formats, engine logic |
| `doctor` smoke test | Linux and Windows | Data discovery and adapter report |
| Offscreen fixture | Linux software or GPU | Render harness and deterministic fixture |
| Performance run | Reference Linux machine | Frame, memory and load budgets |
| Retail oracle run | Licensed Windows machine | Acceptance evidence, run on the oracle host |

Rules:

- CI does not need retail data and does not measure GPU performance. Performance runs use the reference machine and record the full environment. `[proposal]`
- A release candidate publishes p50, p95 and p99 frame time, 1% low, peak working set, peak commit, peak VRAM and the load-time table. `[proposal]`
- A regression is a budget miss, a new known difference or a worse metric beyond the calibrated noise band. Link the gate to [Acceptance](acceptance.md#regression-and-gates).
- A known difference is explicit, owned and expiring. Platform-envelope differences (OS, API, borderless, high refresh, crash reporting) go in the same ledger as gameplay differences. `[proposal]`
- No parity claim on unsupported hardware. If `doctor` cannot meet the envelope, the game refuses to start with a clear diagnostic instead of running at an unusable frame rate. `[proposal]`
- The release gate is the minimum tier, not the reference machine. A build that only reaches 60 fps on the reference GPU is not a 60 fps release. `[proposal]`

## Gaps to close

- A release-build frame, memory and load measurement on the reference and minimum tiers. No such measurement exists yet.
- A Windows release performance run. The slice was measured on Linux only.
- Gamepad implementation, plus a retail measurement of deadzones, response curves and menu navigation.
- An oracle capture for ultrawide and multi-monitor HUD, FOV and culling behaviour.
- Crash report, minidump and log-redaction implementation.
- A required-versus-optional classification for every asset and record failure in the cell loader.
- Confirmation of the original frame-clock floor, ceiling and first-frame values, as tracked in [Runtime](runtime.md).

## Open decisions

1. **OS and API envelope.** Approve Windows 10 22H2+ x64 and Linux x86_64 with Vulkan 1.3, and drop XP/Vista/7. Approve DX12 as the Windows first-class path and Vulkan as the Linux path.
2. **Minimum hardware.** Approve or replace the 4-core / 8 GB / 2 GB VRAM minimum tier. Decide whether OpenGL and software adapters are diagnostic-only or a supported low-end tier.
3. **Frame target.** Approve 1080p60 as the reference target, 1080p30 as the minimum, and a default 60 fps cap. Decide whether 120/144 Hz is an extension or out of scope.
4. **Memory and load budgets.** Approve the working-set, VRAM, growth and load-time proposals, or require a release-build measurement first. Decide who owns the reference machine and the baseline.
5. **Display scope.** Decide whether borderless, 21:9 and multi-monitor are parity requirements or documented extensions. Approve the supported resolution range and runtime mode changes.
6. **Controller scope.** Approve Xbox as required and DirectInput/PlayStation as best effort. Decide whether Player 1-only behaviour is matched, and approve a retail measurement of deadzones and response.
7. **Crash and log policy.** Approve crash reports, minidumps, exit codes and retention. Decide whether a missing required asset is fatal and whether optional assets may warn-and-skip with a known difference.
8. **64-bit affordances.** Approve the allowed and not-allowed lists, especially the 255-plugin cap, 32-bit FormIDs, 32-bit RNG and the original clock clamp. Decide whether Rapier `enhanced-determinism` is ever enabled.
9. **Enforcement.** Approve the performance harness, the release gate on the minimum tier, and the rule that every platform-envelope difference is a known difference with an owner and an expiry.

## Sources

Public documentation and platform references:

- Steam store API, [Fallout: New Vegas, app 22380](https://store.steampowered.com/api/appdetails?appids=22380) — minimum requirements, Windows-only platforms, "Partial Controller Support".
- PCGamingWiki, [Fallout: New Vegas](https://www.pcgamingwiki.com/wiki/Fallout:_New_Vegas) — 32-bit executable and LAA note, Direct3D 9.0c, controller support and Player 1 limitation, windowed/fullscreen, borderless via external tool, 4K/ultrawide/multi-monitor, 60 fps and 120+ notes, system requirements.
- GECK wiki, [INI Settings](https://geckwiki.com/index.php?title=INI_Settings) — `iFPSClamp`, display keys, `fDefaultWorldFOV`, `fDefaultFOV`, `fDefault1stPersonFOV`, MSAA and anisotropy inventory.
- Fallout Wiki, [Fallout.ini](https://fallout.wiki/wiki/Fallout.ini) — INI sections, display block, launcher and preset behaviour.
- Microsoft Learn, [Memory Limits for Windows and Windows Server Releases](https://learn.microsoft.com/en-us/windows/win32/memory/memory-limits-for-windows-releases) — 2 GB/4 GB 32-bit user address space, 128 TB x64 user address space.
- wgpu, [Supported Platforms](https://github.com/gfx-rs/wgpu#supported-platforms) — Vulkan, DX12 and OpenGL support; DX12 on Windows 10 and later.
- Bevy 0.19, [Linux dependencies](https://github.com/bevyengine/bevy/blob/v0.19.1/docs/linux_dependencies.md) — Vulkan loader and Linux graphics dependencies.
- Bevy 0.19, [Cargo features](https://github.com/bevyengine/bevy/blob/v0.19.1/docs/cargo_features.md) — `bevy_gilrs`, `gamepad`, platform feature sets.
- Bevy 0.19.1, [`RenderErrorHandler`](https://docs.rs/bevy_render/0.19.1/bevy_render/error_handler/struct.RenderErrorHandler.html) and [`RenderErrorPolicy`](https://docs.rs/bevy_render/0.19.1/bevy_render/error_handler/enum.RenderErrorPolicy.html) — device-loss, out-of-memory and validation policy hooks.
- Rapier, [Determinism](https://rapier.rs/docs/user_guides/rust/determinism) — local versus cross-platform determinism and `enhanced-determinism`.
- Rapier, [Getting started](https://rapier.rs/docs/user_guides/rust/getting_started) — 32-bit `rapier3d` and 64-bit `rapier3d-f64` crates.

Repository decisions and measurements:

- [ADR 0002](../adr/0002-plugin-record-model.md) — 64 MiB decompressed record cap.
- [ADR 0003](../adr/0003-asset-source.md) — 256 MiB bounded asset cache.
- [ADR 0007](../adr/0007-render-baseline.md) — 1280x720 development default, `AutoVsync`, `F5` unlock, MSAA off for fixtures.
- [ADR 0009](../adr/0009-engine-parity-contract.md) — variable clock, fixed test step, 1:1 units, bounded cross-platform determinism.
- Recorded slice: 25-cell Goodsprings ring, 1810 static references, 1628 colliders, 15 landscape textures; 14.6 s debug cold load; 0.5–3.4 s first-time cell loads; about 1 ms ring scheduling; 176 ms first-seen BSA texture stall; llvmpipe p50 33 ms at 1280x720. `[measured]`

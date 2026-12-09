# Runtime

Research ticket #170. A hypothesis map of the original Fallout: New Vegas runtime from process start to the end of a frame: bootstrap, the idle, the clocks, process lists, pause gates, the random-number service and 32-bit hazards.

The local decompilation is an information aid for finding how something was done, not authority. Its codebase cleanliness and structure can be inaccurate or assumed. This page uses it only to get close to a behaviour; every lead must be confirmed against the retail oracle and public documentation. Its code, identifiers, comments, structure and assets are never copied. Nothing here is established original behaviour unless tagged `[documented]` or `[observed]`.

No retail runtime trace, capture or timing measurement was made for this page. The ordering, gates and timer constants below are unverified decompilation claims. They need a retail oracle trace before any one is treated as parity.

## Sources and tags

- `[documented]` — owned by GECK, the Fallout Wiki or public format documentation.
- `[observed]` — reproduced in the retail game. This page has no new oracle captures, so the tag appears only where an existing observation is cited.
- `[decomp lead]` — a **hypothesis** from the local decompilation. The cited unit and function are only an information aid. Never authority, evidence, copied code or a design requirement.
- `[nvforever]` — secondary observation from NVForever. A lead, never authority.
- `[hypothesis]` — unconfirmed and not tied to a decompilation lead.

The decompilation-lead shorthand used below:

| Key | Unit |
| --- | --- |
| `M` | `fallout/misc/main.cpp` |
| `IF` | `fallout/interface/interface.cpp` |
| `FM` | `fallout/interface/fadermanager.cpp` |
| `PL` | `fallout/ai/processlists.cpp` |
| `ALT` | `fallout/ai/ailineartaskthreadmanager.cpp` |
| `T` | `bscore/bstimer.cpp` |
| `HUD` | `fallout/interface/menus/hudmainmenu.cpp` |
| `R` | `bscore/bsrandom.cpp`, `bscore/bsrandom.inl` |
| `TDH` | `fallout_shared/tesdatahandler.cpp` |
| `PHYS` | `staging/blk_00c60000_o2.cpp` |
| `BT` | `staging/blk_00aa0000_od.cpp` |
| `MT` | `bsshader/mtrenderingsystem.cpp` |
| `H` | `include/GameTimerRecord.h`, `bscore/bsrandom.h`, `include/ProcessLists.h` |

## Bootstrap

**Status: hypothesis.** Every bootstrap claim below is a decompilation lead until a retail start-up trace confirms it.

### Command line and process start

The executable starts by refusing to run twice and refusing a remote desktop session. It creates a named mutex and exits with a message box if the mutex already exists; it checks the remote-session system metric and exits if set. It then looks for an existing game window, brings it to the foreground and exits instead of starting a second process. `[decomp lead: M/WinMain]`

It initialises the message handler, crash/warning logs and memory manager before reading settings. The processor count is read from the system info and clamped to at least two; the local decompilation treats the machine as dual-threaded even on a single-core CPU. `[decomp lead: M/WinMain]`

Command-line parsing is deliberately thin. The process converts its command line to wide arguments and scans only for arguments beginning with `-`. One such option clears Steam cloud synchronisation; no load-order, plugin, cell or data-directory argument is parsed by the executable. Plugin selection, renderer settings and gameplay settings come from INI files and the local app-data plugin list. `[decomp lead: M/WinMain]`

The INI read order is registry settings, the game INI, a second settings collection, the renderer collection, then a custom INI. If the custom INI handling reports that the launcher must run, the process shuts the renderer down, launches the configured executable through the shell and exits. `[decomp lead: M/WinMain]`

The local decompilation treats the command line as not owning the data path: data-directory selection is configuration, not engine boot state. `[decomp lead: M/WinMain]`

### Window, renderer and scene

After the static data managers, archive search paths and BSA loading are ready, the executable registers a window class and creates a fixed 320×240 client window. `[decomp lead: M/WinMain]`

The startup order after the window exists is:

1. Allocate the global object and interface object.
2. Initialise the renderer. A failure is fatal and reports the renderer's reason string.
3. Lock the renderer, install device-lost and device-reset callbacks, initialise the shader manager, build the scene graph, initialise FaceGen, mark the renderer active, initialise the navmesh renderer and image-space manager, then unlock the renderer. `[decomp lead: M/WinMain]`
4. Create the movie player and start the intro sequence without blocking the rest of startup. `[decomp lead: M/WinMain]`
5. Initialise TES: sky, terrain/LOD roots, tree manager, tasklets, loaded-reference collection, combat manager, scene reset, plugin enable/load, player, file compilation, terrain and landscape, decals, player base and refresh, scripts. `[decomp lead: M/Main::InitTES]`
6. Set the worldspace, preload first-person animations, initialise package locations, autocalc NPCs, initialise the start cell and player start, finish archive startup, create the main menu and wait for the intro movie. `[decomp lead: M/WinMain]`

The scene graph is built with a root scene, a shadow scene, fog, multibound nodes, terrain LOD tree, menu root and 3D menu root. The camera root is translated and the graph is updated once with zero delta before the first frame. `[decomp lead: M/Main::InitSceneGraph]`

### Plugin initialisation and load order

`Main::InitTES` enables up to ten plugin names held in settings, then loads the local app-data plugin list. If neither path enables a file, it enables one hard-coded fallback master. `[decomp lead: M/Main::InitTES]`

The local decompilation puts load-order assembly in `TESDataHandler::CompileFiles`. This is a lead; public documentation owns the load-order rule:

- It walks the data-handler file list in order.
- A checked file that is not the active file is appended to the compiled list and given the next 8-bit compile index.
- The active file is appended last.
- The compiled array is sized for 255 entries; reaching 255 reports "too many selected files". The warning does not stop the walk, so the hard public ceiling is the safer contract.
- A non-master whose master list has changed is flagged as a bad master.
- Each compiled file is opened; failures are data-handler errors.
- Each file's archives are mounted, then object lists are constructed in compiled order. `[decomp lead: TDH/TESDataHandler::CompileFiles]`

The top byte of a FormID is the compile index, so the 8-bit cap is a data-model limit, not a memory limit. The public rule is the same: the first two hex digits are the load-order slot, `FF` is reserved for dynamically created objects, and the theoretical ceiling is 254 additional modules after the mandatory first master. `[documented: Fallout Wiki, Form ID]` The format-side rule for master remapping and record precedence lives in [the ESM container page](../formats/esm-container.md#formids-and-masters); do not restate it here.

## The idle

**Status: hypothesis.** The call order below is unconfirmed. Public documentation does not describe a frame order.

### One frame, one idle

The Win32 loop drains the message queue and then calls `Main::OnIdle` only when the game window is foreground, or a cell test is running, or an always-active exception is set. Otherwise it pauses audio, releases the renderer and sleeps 50 ms; the idle does not run. `[decomp lead: M/WinMain]`

There is no catch-up loop. One pass through the message loop produces at most one `Main::OnIdle`, and a long frame is represented by a clamped delta, not by replaying missed ticks. `[decomp lead: M/Main::OnIdle]`

Early in the idle, an Alt+Tab guard returns before any other work if both Tab and Alt are held. `[decomp lead: M/Main::OnIdle]`

### Observable order

The order below is the **candidate order** reported by the local decompilation, with the later render and post-present phases included. The gates are the flag expressions it reports. This is a hypothesis map, not an observed frame trace.

| # | Phase | Work | Gate | Source |
| --- | --- | --- | --- | --- |
| 1 | pre-tick | Alt+Tab guard | Tab and Alt held → return | `[decomp lead: M/Main::OnIdle]` |
| 2 | pre-tick | Platform utility update | always | `[decomp lead: M/Main::OnIdle]` |
| 3 | pre-tick | Capture menu, dialogue, fader and console state | always | `[decomp lead: M/Main::OnIdle]` |
| 4 | pre-tick | Player update, using the clock's stored delta | always | `[decomp lead: M/Main::OnIdle_UpdatePlayer]` |
| 5 | pre-tick | Steam callbacks | always | `[decomp lead: M/Main::OnIdle]` |
| 6 | pre-tick | Image-space update; advances modifier time | `!menu && !paused` | `[decomp lead: M/Main::OnIdle_UpdateImageSpace]` |
| 7 | pre-tick | Refresh menu/dialogue/fader/console flags | always | `[decomp lead: M/Main::OnIdle]` |
| 8 | pre-tick | Optional pathing profile | setting on | `[decomp lead: M/Main::OnIdle]` |
| 9 | pre-tick | Engine maintenance calls, physics batch reset, foot-cast reset, actor bone fix, sleep manager | always | `[decomp lead: M/Main::OnIdle]` |
| 10 | tick | Frame counter; fade counter when not in menu | always; `!menu` for fade | `[decomp lead: M/Main::OnIdle]` |
| 11 | tick | Timer update, global time multiplier, physics delta | always | `[decomp lead: M/Main::OnIdle_UpdateTimer]` |
| 12 | tick | Device poll and hotkey update, using the new delta | always | `[decomp lead: M/Main::OnIdle_PollControls]` |
| 13 | tick | IO manager queue update | always | `[decomp lead: M/Main::OnIdle]` |
| 14 | tick | Credits/main-menu/loading-menu handling | always | `[decomp lead: M/Main::OnIdle]` |
| 15 | tick | LOD scale, texture-manager update, menu background, faders | always | `[decomp lead: M/Main::OnIdle]` |
| 16 | tick | Screen splatter updates | `!menu && !paused` | `[decomp lead: M/Main::OnIdle]` |
| 17 | simulation | Begin parallel update task | manager present | `[decomp lead: M/Main::OnIdle]` |
| 18 | simulation | Cell test, scene-graph advance, calendar advance, TES animations | `!menu && !paused` | `[decomp lead: M/Main::OnIdle]` |
| 19 | simulation | Actor scripts; radiation, process-level and follower lists | scripts always; lists under the process gate | `[decomp lead: M/Main::OnIdle]` |
| 20 | simulation | Memory level check, texture purge, tree manager, current grid cell | partly always, grid `!menu && !loading && !paused` | `[decomp lead: M/Main::OnIdle_UpdateCurrentGridCell]` |
| 21 | simulation | Interface idle on the single-core path | single-core | `[decomp lead: M/Main::OnIdle]` |
| 22 | simulation | Decals, camera fade and FOV, multibound reset and visibility | always | `[decomp lead: M/Main::OnIdle]` |
| 23 | simulation | Start AI tasks; threaded or single-core start | `(!menu \|\| fader) && !console && !paused` | `[decomp lead: M/Main::OnIdle]` |
| 24 | simulation | Temporary effects, TES update/refresh, particle systems | `(!menu \|\| dialog \|\| fader) && !paused` | `[decomp lead: M/Main::OnIdle_UpdateAnimationsAndEffects]` |
| 25 | simulation | Interface idle and last-minute update when AI was not started | multi-core and `!update` | `[decomp lead: M/Main::OnIdle]` |
| 26 | simulation | Path manager update; navmesh render update | path `!paused`; navmesh always | `[decomp lead: M/Main::OnIdle]` |
| 27 | simulation | Navmesh obstacles and combat manager on the single-core path | single-core; combat pause argument is `menu \|\| fader \|\| paused` | `[decomp lead: M/Main::OnIdle]` |
| 28 | simulation | End parallel update task | manager active | `[decomp lead: M/Main::OnIdle]` |
| 29 | simulation | Sleep/wait menu background render; multibound attachments; queued lights | conditional | `[decomp lead: M/Main::OnIdle]` |
| 30 | render | `Main::Swap`: lock, draw, HUD, click, EndFrame/DisplayFrame, unlock | always when idle runs | `[decomp lead: M/Main::Swap]` |
| 31 | post-present | Audio, throttled process-list timer, particle queue, scripts | process lists under their gate; scripts always | `[decomp lead: M/Main::PostSwapProcess]` |
| 32 | post-present | Recreate render device if flagged | flag | `[decomp lead: M/Main::OnIdle]` |
| 33 | post-present | Wait for AI threads/tasks | when AI was started | `[decomp lead: M/Main::OnIdle]` |
| 34 | post-present | Non-render-safe AI, dialogue speaker, magic effects, animation scenegraph, detection, task-queue input, main-thread combat | always | `[decomp lead: M/Main::UpdateNonRenderSafeAITasks]` |
| 35 | post-present | Delayed script actions, task queue, queued menu open/close, debug prints | always | `[decomp lead: M/Main::OnIdle_PostThreadsProcess]` |
| 36 | post-present | Open queued console; clear script optimisations; real-time accumulator; periodic memory sort | conditional | `[decomp lead: M/Main::OnIdle]` |

If this candidate order is correct, three consequences follow. Each needs an oracle check.

- The player update and image-space advance run before the timer update, so they consume the previous frame's delta. The rest of the idle consumes the newly computed delta. `[decomp lead: M/Main::OnIdle, M/Main::OnIdle_UpdatePlayer, M/Main::OnIdle_UpdateImageSpace, M/Main::OnIdle_UpdateTimer]`
- Input is polled after the player update. The player therefore moves on the previous frame's sampled device state, and the new state is available to the later systems in the same frame. `[decomp lead: M/Main::OnIdle, M/Main::OnIdle_PollControls]`
- Presentation happens before the post-swap audio/process-list/script tail. A frame's simulation tail is not visible until the next present. `[decomp lead: M/Main::OnIdle, M/Main::PostSwapProcess]`

### Render and present

`Main::Swap` locks the renderer, optionally renders the menu background, starts the rendering task threads, draws the world (or the rendered-menu scene), draws the HUD, handles the interface click, waits for the rendering threads, returns borrowed render textures, updates object garbage, and calls the renderer's EndFrame/DisplayFrame path when the renderer frame-state check passes. `[decomp lead: M/Main::Swap]`

The EndFrame/DisplayFrame sequence is explicit in `MTRenderingSystem::EndRenderingTaskThread`: end all rendered textures, call the renderer's EndFrame slot, then the DisplayFrame slot, then increment the frame ID. `[decomp lead: MT/MTRenderingSystem::EndRenderingTaskThread]`

The menu background is a separate world draw. It can run before the main world draw when the menu background needs refreshing, and during sleep/wait when the sleep menu is active. `[decomp lead: M/Main::RenderMenuBackground, M/Main::OnIdle]`

## Fixed and variable update

**Status: hypothesis.** Public INI documentation confirms only the `iFPSClamp` setting semantics. The numeric timer model below is a decompilation lead.

Public INI documentation says `iFPSClamp` defaults to 0 and a non-zero value pins the game to a target frame rate. `[documented: GECK Wiki, INI Settings — iFPSClamp]` The local decompilation's timer model is variable-step by default with a clamp branch; that model is a hypothesis. `[decomp lead: T/GameTimerRecord::Update, HUD/BSTimer::Update]`

The local decompilation's timer model works in 32-bit milliseconds:

- Elapsed = current tick count − first tick count.
- If the timer is disabled, delta is zero.
- If a clamp value is set, the timer accumulates the clamp remainder, advances by whole clamped ticks and uses the clamp value as the delta. This is the fixed-step path.
- Otherwise elapsed is the difference from the last tick. Zero elapsed becomes one millisecond and sets a zero-delta flag. A positive elapsed value is capped at 166 ms.
- Any value below 10 ms, including the zero-elapsed value, is raised to 10 ms and the timer sleeps for the difference.
- The last tick is stored, the unmodified delta is saved, and the delta is multiplied by the global time multiplier. `[decomp lead: T/GameTimerRecord::Update, HUD/BSTimer::Update]`

Consequences:

- The nominal simulation floor is 10 ms (100 Hz) because of the sleep, and the ceiling is 166 ms (about 6 Hz). The zero-delta flag records that the frame had no elapsed time; it does not shorten the delta below the floor. `[decomp lead: HUD/BSTimer::Update]`
- The first update after `BSTimer::Init` has less than 10 ms elapsed and therefore a 10 ms delta: zero becomes 1 ms, then the 10 ms floor raises it. `[decomp lead: BT/BSTimer::Init, HUD/BSTimer::Update]`
- A long frame loses time: the delta is clamped, not replayed. `[decomp lead: HUD/BSTimer::Update]`

The fixed path is the timer's clamp branch. The only setting the decompilation wires to it is `iFPSClamp`: the bootstrap passes that setting to a timer-init object's `Set` entry point when it is between 1 and 199. The body of that setter is not present, so the exact clamp value is inferred, not read. `[decomp lead: M/Main::InitTES, HUD/BSTimer::Update]` The public setting description pins the game to a target frame rate and says that zero leaves the variable, stutter-prone path. `[documented: GECK Wiki, INI Settings — iFPSClamp]`

Physics has its own accumulator and is not a single global fixed tick:

- `bhkWorld::SetDeltaTime` accumulates elapsed time and caps it at 166.67 ms.
- In fixed mode it computes a step size from the global time multiplier and a base step, then runs 1–3 substeps depending on the accumulated time. A quick-simulate call limits it to one step.
- Adaptive mode uses a 1/120 s threshold and divides the accumulator across at most three steps.
- Single-step mode runs one step of the full delta.
- A chase/smoothing mode moves the step size toward the accumulated delta. `[decomp lead: PHYS/bhkWorld::SetDeltaTime]`

Process lists add a frame-rate throttle of their own: below 50 fps, some updates are skipped; below 10 fps, processing is limited to roughly once per second. `[decomp lead: PL/ProcessLists::UpdateProcessLists]`

Animation uses a separate animation delta, computed from the frame delta multiplied by a setting, and forced to zero while the menu flag is set. `[decomp lead: M/Main::OnIdle_UpdateTimer]`

Candidate model: variable-step by default, a clamp/fixed branch that `iFPSClamp` drives, and physics substepped independently of the game clock. This is a hypothesis assembled from the local decompilation; it is not a settled design and the retail runtime has not been traced. `[decomp lead: T/GameTimerRecord::Update, PHYS/bhkWorld::SetDeltaTime, M/Main::InitTES]`

## Process lists

**Status: hypothesis.** The tier structure, thresholds and update sites below are unconfirmed.

The local decompilation describes `ProcessLists` as the actor process manager: a four-level `MobileObjectProcessArray` with head, tail and next-update indices for each level, plus temporary-effect lists, muzzle flashes, object references, alive actors, the actor cache, crime lists, dialogue packages and the task manager. This is a hypothesis about the retail structure. `[decomp lead: H/ProcessLists.h]`

The four levels are high, middle-high, middle-low and low. `[decomp lead: H/PROCESS_TYPE.h]`

| Level | Update site | Cadence | Script call |
| --- | --- | --- | --- |
| High | AI thread pipeline; `RunActorUpdates` | every frame while the AI gate passes | actor script before the process-list lock; high-process update in the AI pipeline |
| Middle-high | `UpdateMiddleHighList` | at least 0.15 game hours since last processed, or the clock moved backwards, or a forced delta | script after update |
| Middle-low | `UpdateLowListProcessLists` | at least 0.30 game hours | script after update |
| Low | `UpdateLowProcesses` | at least 1.0 game hour; time-budgeted with `QueryPerformanceCounter` | script after update |

`[decomp lead: PL/ProcessLists::UpdateProcessLists, PL/ProcessLists::UpdateMiddleHighList, PL/ProcessLists::UpdateLowListProcessLists, PL/ProcessLists::UpdateLowProcesses]`

The high-process pipeline in the AI thread runs in this order: interface idle, combat manager, actor animation updates, parallel animation/movement updates, TES animations, actor magic updates, combatant update, lighting calculation, player-cell actors, detection, actor movement, sky update, actor updates, ragdoll animation updates, destructible objects, cell animations, wait for main rendering, navmesh obstacles, task-queue input end, script optimisation clears. `[decomp lead: ALT/AILinearTaskThreadManager::AIThreadCombined]`

The single-core path performs the same broad phases on the main thread: interface idle, AI task start during rendering, animations/effects, pathing, navmesh, combat manager, then AI task wait. `[decomp lead: M/Main::OnIdle]`

Each `ProcessLists::UpdateProcessLists` pass also advances the process-list timers, updates calendar globals, starts actor dialogue, re-enables doors, updates destructible objects, computes the process-array tail, throttles by frame rate, and conditionally runs low, low-list and middle-high lists and the crime list. `[decomp lead: PL/ProcessLists::UpdateProcessLists]`

The per-frame process housekeeping around the tier updates is: actor scripts, radiation list, process-level temp list and follower temp list. The crime list is updated by the same `UpdateProcessLists` pass on its own timer. `[decomp lead: M/Main::OnIdle, PL/ProcessLists::UpdateRadiationList, PL/ProcessLists::ChangeProcessLevelTempList, PL/ProcessLists::UpdateFollowerTempList, PL/ProcessLists::UpdateProcessLists]`

## Subsystem order and gates

**Status: hypothesis.** The subsystem order and gates below are unconfirmed except where a sentence names a public source.

### Input

The device poll copies the current state into the previous-state buffer, polls XInput, then polls each DirectInput device into an 80-byte current state, the keyboard into 256 bytes and the mouse into 20 bytes. `[decomp lead: XControls/Controls::UpdateValues]`

The device poll runs from `Main::OnIdle_PollControls` after the timer update. The hotkey wheel's `Controls::Poll` converts the frame delta to whole milliseconds and advances its state; hotkeys are updated with the seconds-passed value. `[decomp lead: XControls/Controls::Poll, M/Main::OnIdle_PollControls]`

The player update is earlier in the idle than the poll, so player motion uses the previous frame's device sample. `[decomp lead: M/Main::OnIdle, M/Main::OnIdle_UpdatePlayer, M/Main::OnIdle_PollControls]`

The Win32 message pump runs before the idle. It drains all pending messages with PeekMessage, TranslateMessage and DispatchMessage; it is not interleaved with simulation. `[decomp lead: M/WinMain]`

### Image space

Image-space parameter modifiers are advanced by the clock's stored delta only when the frame is not in a menu and not paused. The same update applies the modifier stack and current parameter data. `[decomp lead: M/Main::OnIdle_UpdateImageSpace]`

The menu-background draw calls the same update with advancement disabled, so a menu background does not consume image-space time. `[decomp lead: M/Main::RenderMenuBackground]`

### Timer

The frame clock is `GameTimerRecord`: a 32-byte record with a disable counter, clamp value and remainder, delta, unmodified delta, last tick, first tick and two flags. `[decomp lead: H/GameTimerRecord.h]`

`BSTimer::Init` zeros the record and stores the current tick in the first-tick field, leaving the last-tick field zero. `[decomp lead: BT/BSTimer::Init]`

The clock has a disable reference count. `TESMain_SetActive(false)` disables it; `Enable` decrements the count and, at zero, rebases the last/first tick fields against the current tick. `[decomp lead: T/GameTimerRecord::Enable, M/TESMain_SetActive]`

The global time multiplier is not applied instantly by default. `SetGlobalTimeMultiplier` stores a target and either snaps the current multiplier or rescales the current delta; `UpdateGlobalTimeMultiplier` moves the current multiplier toward the target by a fraction, clamping so it cannot overshoot. `[decomp lead: T/GameTimerRecord::SetGlobalTimeMultiplier, T/GameTimerRecord::UpdateGlobalTimeMultiplier]` The public INI setting `bChangeTimeMultSlowly` defaults to 1 and names this slow behaviour. `[documented: GECK Wiki, INI Settings — bChangeTimeMultSlowly]`

The multiplier is reset to 1.0 on load, on opening dialogue and on closing VATS. `[documented: GECK Wiki, SetGlobalTimeMultiplier]` The local decompilation also points to immediate reset calls in its save/load and interface units; that is a lead, not the source of the public rule. `[decomp lead: fallout/misc/saveload/bgssaveloadmanager.cpp, fallout/interface/interface.cpp]`

The record exposes both the scaled delta and the unmodified delta; `GetRealTimeSeconds` divides the scaled delta by the current multiplier to undo slow motion. `[decomp lead: H/GameTimerRecord.h, fallout/interface/fadermanager.cpp/GameTimerRecord::GetRealTimeSeconds]`

Script-visible `GetSecondsPassed` is per script and returns the same value for every call in that script in one frame. `[documented: GECK Wiki, GetSecondsPassed]` The condition-function path reads the global frame delta directly; the script-function path delegates to the script result evaluator, which the public documentation describes as per-script. `[decomp lead: fallout_shared/tesscriptfunctions.cpp/Script::GetSecondsPassedFunction, fallout_shared/tesconditionfunctions.cpp/Script_GetSecondsPassedConditionFunction]`

Other timers in the runtime:

- `TimeoutTimer` is a start/target pair of floats, used for gameplay timeouts. `[decomp lead: H/TimeoutTimer.h]`
- `BSAudioSyncTimer` is three 32-bit fields updated by the audio system. `[decomp lead: H/BSAudioSyncTimer.h]`
- The calendar exposes game time in hours as a float; process-list tiers and package schedules compare against it. `[decomp lead: PL/ProcessLists::UpdateMiddleHighList, PL/ProcessLists::UpdateLowProcesses]`
- Low-process and audio code use `QueryPerformanceCounter` for time budgets, while the frame clock uses the 32-bit tick count. `[decomp lead: PL/ProcessLists::UpdateLowProcesses, fallout/audio/falloutaudiomedia.cpp]`

### AI and combat

AI is started before the animations/effects update and waited on after presentation. `[decomp lead: M/Main::OnIdle]`

In the multi-threaded path, the AI thread pipeline owns high-process updates, actor animation, actor movement, detection, magic, combatants and ragdoll updates. The main thread waits for those threads after the render and then runs the non-render-safe AI phase. `[decomp lead: ALT/AILinearTaskThreadManager::AIThreadCombined, M/Main::UpdateNonRenderSafeAITasks]`

Combat is split across three phases: `CombatManager_Update` runs on the AI thread in the multi-core path and on the main thread in the single-core path; `CombatManager_UpdateCombatants` runs inside the AI thread; `CombatManager_UpdateMainThread` runs in the non-render-safe phase. `[decomp lead: M/Main::OnIdle, ALT/AILinearTaskThreadManager::AIThreadCombined, M/Main::UpdateNonRenderSafeAITasks]`

### Scripts

There are four observable script call points:

1. Actor scripts on the high-process list, before the process-list lock. `[decomp lead: PL/ProcessLists::RunActorScripts]`
2. The bulk `TES_RunScripts` call in the post-swap phase, after audio and the process-list timer. `[decomp lead: M/Main::PostSwapProcess, M/Main::RunScripts]`
3. Delayed script actions on references in the post-thread phase. `[decomp lead: M/Main::OnIdle_PostThreadsProcess]`
4. Script optimisation caches cleared at the very end of the idle. `[decomp lead: M/Main::OnIdle]`

Game-mode versus menu-mode filtering happens inside the script/TES layer, not in the idle's call order; the idle calls the script entry points every frame and lets the script layer decide which blocks run. `[decomp lead: M/Main::RunScripts]` Public GECK semantics: object and effect `GameMode` blocks run every frame, roughly at frame rate; `MenuMode` runs whenever the game is not in GameMode. `[documented: GECK Wiki, GameMode; GECK Wiki, MenuMode]`

### Animation

Animation is layered:

- Scene-graph controller advance and, on the single-core path, `TES_RunAnimations` run early, under `!menu && !paused`.
- Actor animation and parallel animation/movement updates run in the AI thread.
- Cell animations run after the high-process block in the AI thread.
- Temporary effects, TES update/refresh and particle systems run in `Main::OnIdle_UpdateAnimationsAndEffects`, under `(!menu || dialog || fader) && !paused`.
- Bone fixing runs near the start of the idle.
- Animation scene-graph update runs in the non-render-safe AI phase. `[decomp lead: M/Main::OnIdle, ALT/AILinearTaskThreadManager::AIThreadCombined, M/Main::UpdateNonRenderSafeAITasks]`

The animation delta is the frame delta multiplied by a setting and is zero while the menu flag is set. `[decomp lead: M/Main::OnIdle_UpdateTimer]`

### Pathing

Pathing starts in bootstrap: the path manager is initialised, its startup entry point is called, and navmesh obstacle listeners are created when the setting is enabled. `[decomp lead: M/WinMain]`

During a frame:

- AI path tasks run inside the AI thread pipeline during rendering.
- The path manager update runs after animations and effects when not paused.
- Navmesh render update runs every frame.
- Navmesh obstacle update runs in the AI thread on the multi-core path and on the main thread on the single-core path. `[decomp lead: M/Main::OnIdle, ALT/AILinearTaskThreadManager::AIThreadCombined]`

### Render and present

The render order inside `Main::Swap` is: renderer lock; optional menu background; renderer frame begin; world or rendered-menu scene; HUD; click; wait rendering threads; return textures; screenshot handling; object garbage; EndFrame; DisplayFrame; camera-scene bind; renderer unlock. `[decomp lead: M/Main::Swap, MT/MTRenderingSystem::EndRenderingTaskThread]`

The post-swap phase is not part of rendering: audio, the throttled process-list pass, queued particles and scripts all run after the present. `[decomp lead: M/Main::PostSwapProcess]`

## Menu pause gates

**Status: hypothesis.** Public documentation confirms only that the console pauses the game. The flag set and gate expressions below are decompilation leads.

The idle derives four flags at the top and refreshes them after the image-space update:

- `menu` — `Interface::IsInMenuMode() || Interface::IsPipboyOpening()`
- `dialog` — `Interface::InDialog()`
- `fader` — `FaderManager::HasFader(1)`
- `console` — `Interface::IsConsoleVisible()`

`[decomp lead: M/Main::OnIdle, IF/Interface::IsInMenuMode, IF/Interface::InDialog, IF/Interface::IsConsoleVisible, IF/Interface::IsPipboyOpening, FM/FaderManager::HasFader]`

The `paused` flag is a byte field at offset 7 on the main object; the idle and the process-list pass read it. The Win32 loop maintains a separate foreground byte at offset 0 and suspends the loading-menu background thread when unfocused. The setter for offset 7 is not present in these units. `[decomp lead: M/Main::OnIdle, M/Main::OnIdle_UpdateProcessLists, M/WinMain]`

The gates are not one boolean. Every row below is a `[decomp lead]` hypothesis unless it names a public source:

| System | Gate | Consequence |
| --- | --- | --- |
| Whole idle | window foreground, cell test or always-active exception | no idle at all when unfocused |
| Player update | always | internal branches handle menu, pipboy and fly camera |
| Image-space time | `!menu && !paused` | modifiers freeze in menus and pause |
| Scene advance and TES animations | `!menu && !paused` | world time stops in menus |
| Process-list low/mid/high tiers | `(!menu \|\| fader) && !console && !paused` | a fully opaque fader is the menu exception; console and pause stop it |
| AI task start | `(!menu \|\| fader) && !console && !paused` | same |
| Animations and effects | `(!menu \|\| dialog \|\| fader) && !paused` | dialogue or a fully opaque fader widens this pass; console does not |
| Path manager | `!paused` | pathing continues in menus unless paused |
| Combat manager | `menu \|\| fader \|\| paused` is passed as its pause argument on the single-core main path | combat still gets a call, with its own pause handling |
| Current grid cell | `!menu && !loading && !paused` | the loading flag blocks cell change |
| Audio | post-swap always; Win32 loop pauses audio when unfocused | audio is not stopped by the in-game menu flag by itself |
| Scripts | actor scripts and post-swap scripts always | the script layer decides GameMode/MenuMode |
| Present | every idle | unfocused windows do not idle |

The console deserves its own note. The public description says the console pauses the game and freezes the camera. `[documented: Fallout Wiki, Console Commands (Fallout: New Vegas)]` In the idle, the console flag blocks the process-list low/mid/high pass and the AI task start, but it is not part of the animation/effects gate. That means the decompilation's call order still runs the animation/effects pass, and on the single-core path the main-thread combat manager, while the console is visible; whether their internal updates early-out on the console flag is outside this unit. `[decomp lead: M/Main::OnIdle, M/Main::OnIdle_UpdateAnimationsAndEffects, M/Main::UpdateNonRenderSafeAITasks]` `[hypothesis]`

Dialogue is narrower than it first looks in the local decompilation. The dialogue flag enters its animation/effects gate (with the fader flag), but not its process-list or AI gates. Those use the fader probe only. If that is right, dialogue is not a general world-simulation exception; an oracle trace of process-list activity in dialogue is still needed. `[decomp lead: M/Main::OnIdle, M/Main::OnIdle_UpdateProcessLists, M/Main::OnIdle_UpdateAnimationsAndEffects]` `[hypothesis]`

The fader probe is a menu exception, not a user pause: `HasFader(1)` is true when the first fader is fully opaque, and that is what widens the process-list/AI and animation/effects gates while `menu` is set. `[decomp lead: FM/FaderManager::HasFader, M/Main::OnIdle]`

The current-cell update uses a separate loading flag, not the fader: the start menu sets it and the loading menu clears it. `[decomp lead: fallout/interface/menus/startmenu.cpp, fallout/interface/menus/loadingmenu.cpp, M/Main::OnIdle_UpdateCurrentGridCell]`

## Random numbers

**Status: hypothesis.** Public documentation confirms only the script-visible range. The algorithm, seed path and stream layout below are unconfirmed.

### Algorithm and state

The local decompilation's random service is a 624-word Mersenne Twister with two extra words and a 32-bit index. The algorithm and stream behaviour below are unconfirmed hypotheses:

- state: 624 × 32-bit words
- index `mti`
- seed word and last-value word
- reported size: 2508 bytes `[decomp lead: R/bsrandom.h, fallout_shared/tesregiondatasound.cpp size check]`

The constructor sets the seed word to 1, the last-value word to 0, and `mti` to `0x271`. The first draw sees the sentinel index, seeds the state from `GetTickCount()`, and continues. `[decomp lead: R/MersenneTwister::MersenneTwister, R/MersenneTwister::GetRandomUInt]`

Explicit seeding:

- word 0 = seed
- each following word = previous word × `0x10DCD`
- `mti` = `0x270` `[decomp lead: R/MersenneTwister::BSRandom_Seed]`

`BSRandom::Init` sets the last-value word to 0, `mti` to `0x271`, then calls the seed function. `[decomp lead: gamebryo2.2/corelibs/nisystem/console/nifile_console_od_variant.cpp/BSRandom::Init]` No boot path in the decompilation calls it; the default `GetTickCount` seed is the only startup seed it reports. `[decomp lead: M/WinMain, M/Main::InitTES, R/bsrandom.cpp]`

Twisting occurs when `mti` reaches `0x270`:

1. For words 0–226: mix the top bit of word `i` with the top bit of word `i+1`, shift, xor word `i+397` and the matrix constant selected by the low bit.
2. For words 227–622: the same, with word `i-227`.
3. For word 623: the same, with word 0 and word 396.
4. Set `mti` to 0.

`[decomp lead: R/MersenneTwister::GetRandomUInt]`

The output is the raw state word at `mti`, then `mti` increments. **The decompilation's output path has no tempering step.** `[decomp lead: R/MersenneTwister::GetRandomUInt]`

Bounded output:

- bound 0 returns 0
- bound `0xFFFFFFFF` or `0x7FFF` returns the word masked by the bound
- any other bound returns the word modulo the bound `[decomp lead: R/MersenneTwister::GetRandomUInt]`

The modulo path has modulo bias. Script `GetRandomPercent` is documented as 0–99 inclusive `[documented: GECK Wiki, GetRandomPercent]`; combat chance checks take a 32-bit random result modulo 100 and compare with `<=` `[decomp lead: fallout_shared/combatformulas.cpp/CheckChanceSuccess]`.

Float conversions:

- `Float0To1` = word × 2⁻³²
- `FloatNeg1To1` maps the word to [-1, 1)
- `FloatTwoPi` maps the word to [0, 2π)
- `Bool(chance)` returns true when `chance >= Float0To1()`

`[decomp lead: R/MersenneTwister::Float0To1, R/MersenneTwister::Bool, staging/blk_004c0000_od.cpp/BSRandom::FloatNeg1To1, staging/blk_004a0000_od.cpp/BSRandom::FloatTwoPi]`

`Float(lo, hi)` is declared and used by `RandomFloat`, but its body is not present. The exact range mapping is an open question. `[hypothesis]`

### Streams, not one generator

The local decompilation reports more than one generator instance. This is a stream-identity hypothesis, not an observed count:

- the helper singleton used by the free `RandomFloat`/`RandomBoolean`/`RandomFloat0To1` functions `[decomp lead: R/bsrandom.inl]`
- a separate heap singleton created by the decal manager `[decomp lead: R/bsrandom_singleton.h, R/bsrandom_singleton.cpp]`
- an audio-local generator with its own `GetRandomUInt` `[decomp lead: bsaudio/bsgamesound.cpp]`
- SpeedTree's own `RandomNumberGenerator`, reseeded per tree `[decomp lead: speedtree/treeengine.cpp/CTreeEngine::SetSeed]`

The local decompilation reports multiple instances; it does not prove the retail stream layout. If confirmed, "the RNG state" is not a single global and a consumer's stream depends on which entry point it calls. `[decomp lead: R/bsrandom.inl, R/bsrandom_singleton.h, bsaudio/bsgamesound.cpp, speedtree/treeengine.cpp]`

### Determinism-sensitive consumers

The local decompilation lists these consumers. Which generator each one actually uses is a hypothesis:

| Area | Examples | Source |
| --- | --- | --- |
| Scripts | `GetRandomPercent`; script random floats | `[decomp lead: fallout_shared/tesscriptfunctions.cpp/Script::GetRandomPercent]` `[documented: GECK Wiki, GetRandomPercent]` |
| Combat | damage multiplier range, hit/critical chance, burst and spread | `[decomp lead: fallout_shared/combatformulas.cpp/CombatFormulas::GetDamageMultiplier, CheckChanceSuccess]` |
| Explosions and projectiles | debris, fragment spread, flame/projectile scatter | `[decomp lead: fallout/ai/combat/explosion.cpp, projectile.cpp, flame projectile units]` |
| AI | sandbox sub-process duration and start hour, combat cover/position choices | `[decomp lead: fallout_shared/aiformulas.cpp/AiFormulas::ComputeRandomSandboxSubProcessDuration]` |
| Levelled lists | which entry a levelled list yields | `[decomp lead: fallout_shared/tesleveledlist.cpp]` |
| Pathing | random points and navmesh search variation | `[decomp lead: fallout_shared/pathfinding/pathfind.cpp, navmeshsearchclosepoint.cpp, navmesh_util.cpp]` |
| Decals, debris, particles | placement, rotation, lifetime, precipitation | `[decomp lead: fallout_shared/tempeffects/bstempeffectparticle.cpp, fallout/ai/combat/explosion.cpp, bscore/bsrandom_precipitation.h]` |
| Audio | sound variant selection | `[decomp lead: bsaudio/bsgamesound.cpp]` |
| Terrain LOD and SpeedTree | tree placement and per-tree variation | `[decomp lead: fallout_shared/testerrainlodmanager.cpp, speedtree/treeengine.cpp]` |
| FaceGen and dialogue | face variation and dialogue skill rolls | `[decomp lead: fallout_shared/facegen/bsfacegenanimationdata.cpp, fallout_shared/combatformulas.cpp]` |

The save/load units do not serialise the generator state. A load constructs or reuses the generator and continues from its current state; it does not restore a saved stream position. `[decomp lead: fallout/misc/saveload, R/bsrandom.cpp]`

If the oracle confirms this algorithm and a scenario needs identical random outcomes, then the exact word stream, raw untempered output, modulo bias, 32-bit float conversion and per-consumer stream identity would all have to be checked. That is a hypothesis to verify, not a design requirement taken from the local decompilation. A standard MT19937 with tempering, a 64-bit generator, or a single shared stream may or may not match. `[decomp lead: R/bsrandom.cpp, R/bsrandom.inl]`

If a scenario does not need identical outcomes, a different generator is still a deliberate divergence and should be recorded as one, not silently substituted.

## 64-bit hazards

The retail executable is a 32-bit Win32 binary; public 4GB-patch documentation describes the Win32 target and the Large Address Aware workaround. `[documented: public 4GB-patch documentation]` The local decompilation is also built around 32-bit layouts, and its units assert pointer and `long` widths of four bytes. Those assertions describe the local decompilation, not proof about the retail binary:

- `sizeof(void*) == 4`
- `sizeof(long) == 4` `[decomp lead: bgsencounterzone_layout_support.h]`

The shader layout units repeat the pointer assertion. `[decomp lead: bsshader/lighting30shader.cpp, bsshader/lighting30shader_lighting30_factory_types.h]`

The hazards below are engineering inference from the local decompilation and the public fact that the retail executable is 32-bit. The list is not a claim that every internal layout in the decompilation matches retail. Confirm each before treating it as a porting constraint.

| Hazard | Decompilation lead | Consequence to confirm for a 64-bit port |
| --- | --- | --- |
| Pointer width | `sizeof(void*) == 4`; many fixed-size structs and vtable offsets | Every pointer-bearing struct, vtable slot index and serialized layout would need rebuilding; a recompile is not enough. |
| `long` width | `sizeof(long) == 4`; `long` casts in SpeedTree seeding | On LP64 Linux `long` is 8 bytes. Use fixed-width types at every boundary. |
| Pointer-to-int truncation | Interface getters return `int` for object pointers; scene-graph bootstrap stores a new node in an integer-typed global and casts it back | The upper 32 bits are lost. Replace with typed handles or pointers; never keep the integer round-trip. |
| Vtable slot indexing | Calls index vtables by byte offset divided by `sizeof(void*)` | Slot stride changes from 4 to 8; byte offsets and slot numbers diverge. Do not port the numeric slot tables. |
| Fixed record sizes | `GameTimerRecord` 32 bytes; `MersenneTwister` 2508 bytes; `ProcessLists` 0x103E0 bytes; `NiUpdateData` 12 bytes | Layout checks fail or, worse, silently overlap. Rebuild with named fields and explicit layout only where a binary format requires it. |
| Allocator ABI | The decompilation's `operator new(unsigned int)` and string-copy helpers take 32-bit lengths | `size_t` is 64-bit. Use `usize` and checked conversions; do not keep 32-bit allocation signatures. |
| 32-bit frame clock | `GetTickCount` milliseconds stored in `unsigned int` | The counter wraps every ~49.7 days. Unsigned subtraction keeps deltas correct across the wrap; a 64-bit clock would change long-session timing. |
| 32-bit RNG | 624 × 32-bit words, raw output, 2⁻³² float conversion | If the algorithm is confirmed, widening the words or adding tempering would change every random result. Exactness needs an oracle check. |
| Havok 7.1 x86 | 16-byte-aligned Havok structs, SSE solver paths, 32-bit pointer offsets in solver schemas | Havok binary layouts and solver schemas are not portable to x64. Rebuild physics against a 64-bit solver; do not deserialize the original solver state. |
| D3D9 and Win32 ABI | Direct3D 9 renderer; `__thiscall`, `__fastcall`, `__readfsdword` in the local decompilation's code | No 64-bit path in the retail build. Win32 TLS and x86 calling conventions need platform replacements. |
| FormID and compile index | 32-bit FormID, 8-bit compile index, 255-file cap | Widening FormIDs or the load-order index would change save data and ordering; a 64-bit engine can still keep a 32-bit FormID and an 8-bit slot. |
| Float evaluation | The decompilation mixes `float` and `double` in timer and RNG conversions | x87 and SSE2 can differ in the last bits. Treat rounding as a parity risk and test against the oracle, not just against a formula. |
| Absolute addresses | The local decompilation uses fixed global addresses and integer-typed object slots; retail address layout is unconfirmed | A 64-bit build cannot preserve a 32-bit address map. Replace absolute globals with owned state and explicit ordering. |

Two hazards are often missed:

- The decompilation reports a 10 ms timer floor and a 166 ms ceiling. If retail has the same limits, a 64-bit port that uses a raw high-resolution delta would run faster and with different physics. `[decomp lead: HUD/BSTimer::Update]` `[hypothesis]`
- The decompilation reports a 32-bit frame counter and 32-bit IDs, with an 8-bit compile index. If retail matches, widening them would change save data, FormIDs and ordering even when the arithmetic is otherwise correct. `[decomp lead: H/GameTimerRecord.h, TDH/TESDataHandler::CompileFiles]` `[hypothesis]`

## Candidate checks before design

None of these is a requirement taken from the local decompilation. Each is a question to settle against the retail oracle and public documentation before any design choice is made:

1. Is there one ordered idle per rendered frame, and does it have the reported pre-tick, tick, simulation, render and post-present phases? `[hypothesis]` `[decomp lead: M/Main::OnIdle]`
2. Does the retail frame present before its post-swap audio, process-list and script tail? `[hypothesis]` `[decomp lead: M/Main::Swap, M/Main::PostSwapProcess]`
3. Is the default clock variable, and what are the real floor, ceiling and first-frame values? Public docs only settle `iFPSClamp`'s frame-rate pinning. `[documented: GECK Wiki, INI Settings]` `[hypothesis]`
4. Does physics substep independently of the game clock, and with what cap and modes? `[hypothesis]` `[decomp lead: PHYS/bhkWorld::SetDeltaTime]`
5. What are the real process-list tiers and update thresholds, and which run in the AI phase versus the throttled pass? `[hypothesis]` `[decomp lead: PL/ProcessLists::UpdateProcessLists]`
6. Which menu flags actually gate the process-list/AI and animation/effects passes? The fader, dialogue and console split is a decompilation hypothesis. `[hypothesis]`
7. Does the player update run before the input poll, and does image-space time advance before the timer refresh? `[hypothesis]`
8. What random algorithm, seed path and stream identity does the retail runtime use? Public docs settle only `GetRandomPercent`'s 0–99 range. `[documented: GECK Wiki, GetRandomPercent]` `[hypothesis]`
9. Which 32-bit assumptions in the local decompilation are also true of the retail binary? The 32-bit executable is documented; the specific pointer, vtable and record-layout assumptions are not. `[documented: public 4GB-patch documentation]` `[hypothesis]`

## Open questions

- The local decompilation does not contain the timer setter body; the mapping from `iFPSClamp` to the clamp value is inferred from its clamp branch and the public setting description. `[hypothesis]`
- The local decompilation has no boot path that seeds the generator explicitly. A hidden seed call in the retail runtime, a plugin or the script extender would change the stream. `[hypothesis]`
- The local decompilation shows two generator implementations, helper and decal. Which retail consumers use which stream is unconfirmed. `[hypothesis]`
- The local decompilation's `Interface::IsInMenuMode` and its separate console flag may not cover every menu type in the same way as the public `MenuMode` taxonomy. `[hypothesis]`
- The local decompilation's normal `Main::Swap` path reaches EndFrame/DisplayFrame; the retail offscreen and device-lost paths still need an oracle frame capture. `[hypothesis]`
- The local decompilation reports game-hour thresholds of 0.15, 0.30 and 1.0. Their interaction with `Timescale` and sleep/wait needs an oracle check. `[hypothesis]`
- The 32-bit float rounding differences between the retail 32-bit build and a 64-bit SSE2 build have not been measured. `[hypothesis]`
- NVForever uses a fixed physics step (60 Hz in its tools and tests) and Bevy `Update`/`Time<Virtual>` scheduling; the units inspected do not expose a single ordered idle equivalent. That is an implementation choice, not evidence of the original. `[nvforever]` Do not copy its schedule or step as a parity source.

## Sources

Decompilation leads (non-authoritative; unit paths relative to its source root). These names locate leads only; none is a name to copy into code:

- `fallout/misc/main.cpp` — `WinMain`, `Main::InitTES`, `Main::InitSceneGraph`, `Main::OnIdle`, `Main::OnIdle_UpdateTimer`, `Main::OnIdle_PollControls`, `Main::OnIdle_UpdateImageSpace`, `Main::OnIdle_UpdatePlayer`, `Main::OnIdle_UpdateAnimationsAndEffects`, `Main::OnIdle_UpdateCurrentGridCell`, `Main::Swap`, `Main::PostSwapProcess`, `Main::UpdateNonRenderSafeAITasks`, `Main::OnIdle_PostThreadsProcess`, `TESMain_SetActive`.
- `fallout/interface/interface.cpp` — `Interface::IsInMenuMode`, `Interface::InDialog`, `Interface::IsConsoleVisible`, `Interface::IsPipboyOpening`.
- `fallout/interface/fadermanager.cpp` — `FaderManager::HasFader`.
- `fallout/ai/processlists.cpp` — `ProcessLists::UpdateProcessLists`, `UpdateMiddleHighList`, `UpdateLowListProcessLists`, `UpdateLowProcesses`, `RunActorUpdates`, `ProcessLists_RunActorScripts`, `UpdateRadiationList`, `ChangeProcessLevelTempList`, `UpdateFollowerTempList`.
- `fallout/ai/ailineartaskthreadmanager.cpp` — `AILinearTaskThreadManager::AIThreadCombined`, `AIThread1TaskFunc`.
- `bscore/bstimer.cpp` — `GameTimerRecord::Enable`, `Update`, `SetGlobalTimeMultiplier`, `UpdateGlobalTimeMultiplier`.
- `fallout/interface/menus/hudmainmenu.cpp` — `BSTimer::Update(unsigned int)`.
- `staging/blk_00aa0000_od.cpp` — `BSTimer::Init`.
- `bscore/bsrandom.cpp`, `bscore/bsrandom.inl` — `MersenneTwister`, `BSRandom::Seed`, `GetRandomUInt`, `Float0To1`, `Bool`, helper singletons.
- `gamebryo2.2/corelibs/nisystem/console/nifile_console_od_variant.cpp` — `BSRandom::Init`.
- `staging/blk_004c0000_od.cpp`, `staging/blk_004a0000_od.cpp` — `BSRandom::FloatNeg1To1`, `FloatTwoPi`.
- `fallout_shared/tesdatahandler.cpp` — `TESDataHandler::CompileFiles`.
- `staging/blk_00c60000_o2.cpp` — `bhkWorld::SetDeltaTime`.
- `bsshader/mtrenderingsystem.cpp` — `MTRenderingSystem::EndRenderingTaskThread`.
- `bgsencounterzone_layout_support.h`, `bsshader/lighting30shader.cpp` — 32-bit layout assertions.
- `include/GameTimerRecord.h`, `bscore/bsrandom.h`, `include/ProcessLists.h`, `include/TimeoutTimer.h`, `include/BSAudioSyncTimer.h` — record layouts.

Public documentation:

- GECK Wiki, [GetSecondsPassed](https://geckwiki.com/index.php?title=GetSecondsPassed).
- GECK Wiki, [GetRandomPercent](https://geckwiki.com/index.php/GetRandomPercent).
- GECK Wiki, [SetGlobalTimeMultiplier](https://geckwiki.com/index.php?title=SetGlobalTimeMultiplier).
- GECK Wiki, [INI Settings](https://geckwiki.com/index.php?title=INI_Settings) — `iFPSClamp`, `bChangeTimeMultSlowly`.
- GECK Wiki, [GameMode](https://geckwiki.com/index.php/GameMode) and [MenuMode](https://geckwiki.com/index.php/MenuMode).
- Fallout Wiki, [Form ID](https://fallout.wiki/wiki/Form_ID) — load-order byte, `FF` dynamic range and module ceiling.
- Fallout Wiki, [Console Commands (Fallout: New Vegas)](https://fallout.wiki/wiki/Console_Commands_\(Fallout:_New_Vegas\)) — console pauses the game.
- Public 4GB-patch documentation, [fallout-skyrim-optimizer](https://github.com/holy-shit/fallout-skyrim-optimizer) — the retail executable is a Win32 build and the community patch sets Large Address Aware.

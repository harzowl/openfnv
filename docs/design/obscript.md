# ObScript

`openfnv-obscript` owns the compiled ObScript runtime, host interface and quest script scheduler. It is Bevy-free and exposed as `openfnv::obscript`. The contract is in [research 25](../research/25-obscript-runtime.md).

## Ownership

- `openfnv-data` decodes `SCPT` headers, bytecode, source text, locals and reference tables, `QUST` flags, delay and script links, and `GLOB` values with their `FNAM` type markers.
- `openfnv-world` stores script, quest and ordered global components. The loader resolves script reference FormIDs and quest script links through the plugin load order.
- `openfnv-game` owns one `ScriptRuntime` in the session and supplies the current player pose, interior state, rain and snow conditions, current weather, transition percentage, game clock time and day of week through `ScriptView`. The session also owns the applied global time multiplier, audio ignore flag and script-processing state.
- The renderer reads enabled activator references from `Session::active_weather_activators()`; it does not execute scripts.
- `openfnv-obscript::command_table()` owns the embedded retail command metadata: 205 console commands, 640 script functions and 16 parser keywords with names, aliases, opcodes, descriptions and parameter descriptors. Console commands and implemented script functions always carry a description, using concise fallback text where the retail table left the field blank, so the console suggestion popup never shows empty rows for usable commands. Each row also carries its public documentation link and audit status from #405: 47 implemented, 16 parser keywords, 63 unused engine/debug entries and 735 blocked entries. Blocked rows name a prerequisite subsystem issue: actors #411, inventory #412, quests #413, combat #414, AI #415, UI #416, renderer #417, audio #418, physics #419 and world #420. The host console derives parsing, completion and `help` listings from it, and runtime tests use it to match command names and status.

## Runtime

`ScriptRuntime::new` builds one instance for each start-game-enabled quest with a script that passes the command support screen. Each instance keeps its local variable store, delay timer, seconds buffer and failure state. `ScriptRuntime::update` runs due quest scripts in form insertion order and shares dynamic global, reference, quest-local, random-stream, time-multiplier and weather-request state across scripts. Processing can be toggled off and on through `ScriptRuntime::toggle_script_processing`, which the console `ToggleScripts` handler reaches through the session; disabled processing skips updates. After the scripts run, the runtime drains deferred reference actions in the retail order: pending enables newest-first, pending disables newest-first, then pending fade-disables that have no visible fade node, followed by the queued script task list in call order when the processor count is above one. Script weather and time-multiplier requests are applied by the session after the script update.

The public `ScriptHost` trait is the command side of the VM. The crate's host adapter implements it over the world and the session view:

- `GetSecondsPassed` returns the accumulated delay buffer or frame delta for the run. `GetCurrentTime` returns the fractional game hour and `GetDayOfWeek` returns the elapsed-day count modulo seven with Sunday as zero.
- `GetRandomPercent` draws a value from zero through ninety-nine from the shared Mersenne Twister stream. The stream follows the engine's seed expansion and twist, and seeds once from the host millisecond clock on the first non-zero draw; tests inject a fixed seed.
- `GetGameSetting` (`GetGS`) reads one loaded game setting by editor ID through the length-prefixed string operand encoding, returning integer and float values and defaulting missing, string and other non-numeric settings to `0.0`.
- `GetGlobalValue` reads a global form and returns `-1.0` when the form is missing or is not a global. `Sin`, `Cos` and `Tan` take degrees and an optional non-zero arc flag that selects the inverse function in degrees; `Sqrt`, `Log` and `Abs` compute float math with `Log` defaulting to base e and returning `0.0` for base one.
- `SetGlobalTimeMultiplier` requests a new global time multiplier and optional audio ignore flag for the session to apply after the run.
- `GetPos`, `GetAngle`, `GetScale` and `GetDistance` read reference pose, scale and distance; `GetAngle` converts stored angles from radians to degrees, and the player uses the same pitch-down, yaw-clockwise convention.
- `SetPos`, `SetAngle` and `SetScale` write reference transform and scale overrides. `SetScale` feeds the activator scale exposed to the renderer.
- `Enable` and `Disable` queue post-frame reference actions and remove opposite pending actions. `GetDisabled` reads the pending enabled and disabled lists in the same run, while faded disables become disabled when the post-frame pass finds no visible fade node. The session has no fade nodes yet, so every pending fade-disable completes on its first post-frame pass.
- `MoveTo` moves a reference immediately when the logical processor count is one; otherwise it queues the move for the script task queue, which drains after delayed reference actions in call order.
- `IsRaining`, `IsSnowing`, `GetCurrentWeatherPercent`, `GetIsCurrentWeather` and `IsInInterior` read the session view and the reference's cell. `SetWeather`, `ForceWeather` and `ReleaseWeatherOverride` queue weather changes for the session after the script run.
- `SetQuestDelay` writes a quest processing delay override that applies to that quest on the next schedule update and after its next clean run.
- `GetSelf` returns the owning reference form. Global reads and writes update the shared global override table.
- Remote script variable reads resolve another quest's locals through the shared quest-local snapshot.
- The session applies the global time multiplier to the game clock, fixed-step physics, flight and script delta, and resets it to `1.0` when a save loads. The audio ignore flag is retained for the audio backend tracked in #418; dialogue and VATS reset points belong to the systems tracked in #413 and #414.

`ActiveActivator` carries a script-enabled `ACTI` reference form, model path, world transform and scale. A scripted rain script enables and moves its near and far activator references; the session exposes them to the renderer, which binds roots by reference form and model, caches hidden roots across disables and model swaps, and updates placement relative to the player eye without restarting particle simulations.

## Implemented subset

The VM decodes compiled lines with the `Begin` GameMode flow, `End`, `Set`, `If`/`ElseIf`/`Else`/`EndIf`, `ScriptName` and `Return` opcodes. It evaluates typed postfix expressions with locals, globals, references, remote quest variables, comparisons and arithmetic. Integer conversion uses the original x86 truncation rule, where NaN and out-of-range doubles produce the indefinite integer value. The command table covers `GetDistance`, `GetPos`, `SetPos`, `GetAngle`, `SetAngle`, `GetSecondsPassed`, `GetCurrentTime`, `GetDayOfWeek`, `GetRandomPercent`, `GetGameSetting`, `GetGlobalValue`, `Sin`, `Cos`, `Tan`, `Sqrt`, `Log`, `Abs`, `GetScale`, `SetScale`, `GetSelf`, `Enable`, `Disable`, `GetDisabled`, `MoveTo`, `IsRaining`, `IsSnowing`, `GetCurrentWeatherPercent`, `GetIsCurrentWeather`, `SetWeather`, `ForceWeather`, `ReleaseWeatherOverride`, `SetGlobalTimeMultiplier`, `SetQuestDelay` and `IsInInterior`.

A quest script whose commands or expressions are outside the supported runtime surface is skipped rather than partially executed. Direct form references are accepted for every form loaded by the world; a missing direct form still screens the script out. Commands that drive actor, inventory, combat, dialogue, package and quest-stage systems remain outside the runtime slice and are tracked with general script coverage under [#26](https://github.com/harzowl/openfnv/issues/26).

## Scheduling and assumptions

A quest delay comes from `QUST DATA` when non-zero; otherwise the runtime uses the `gameplay.quest_script_delay` setting (original `fQuestScriptDelayTime`, default five seconds); `SetQuestDelay` can override a quest's delay at runtime. Quests with their own delay start immediately. Quests using the default start on the retail stagger: slot 0 uses the full setting, and other slots sum `setting / 2^(bit+1)` over the set bits of the low byte. After a clean run the delay reloads only when the default setting is positive, preferring the quest's own delay when non-zero. Errors stop the script and leave it disabled for later frames. Deferred reference actions and the queued move path follow the retail post-frame order; a future fade-node integration can supply the visibility test that currently completes immediately because the session renders no fade node.

## Tests

Unit tests cover bytecode tokenization, expression arithmetic and error cases, `If`/`Else` skips, reference commands, string command operands, game-setting queries, time/random/math primitives, first-use random seeding, command support screening, script processing toggles, deferred enable/disable lists, queued move ordering, quest delay overrides and quest scheduler instances. Session tests cover a synthetic rain quest, weather actions, script-requested time multiplier changes and, when `OPENFNV_GAME_DATA_DIR` is set, the add-on rain script's normal and upward-pitched activator models.

# ObScript

`openfnv-obscript` owns the compiled ObScript runtime, host interface and quest script scheduler. It is Bevy-free and exposed as `openfnv::obscript`. The contract is in [research 25](../research/25-obscript-runtime.md).

## Ownership

- `openfnv-data` decodes `SCPT` headers, bytecode, source text, locals and reference tables, and decodes `QUST` flags, delay and script links.
- `openfnv-world` stores script and quest components. The loader resolves script reference FormIDs and quest script links through the plugin load order.
- `openfnv-game` owns one `ScriptRuntime` in the session and supplies the current player pose, interior state and rain condition through `ScriptView`.
- The renderer reads enabled activator references from `Session::active_weather_activators()`; it does not execute scripts.

## Runtime

`ScriptRuntime::new` builds one instance for each start-game-enabled quest with a script that passes the command support screen. Each instance keeps its local variable store, delay timer, seconds buffer and failure state. `ScriptRuntime::update` runs due quest scripts in form insertion order and shares dynamic global and reference overrides across scripts.

The public `ScriptHost` trait is the command side of the VM. The crate's host adapter implements it over the world and the session view:

- `GetSecondsPassed` returns the accumulated delay buffer or frame delta for the run.
- `GetPos` and `GetAngle` read a reference's world pose; player `GetAngle X` uses the record angle convention.
- `Enable` and `Disable` write a reference's enabled override, and `GetDisabled` reads the current state.
- `MoveTo` writes a reference's transform override.
- `IsRaining` and `IsInInterior` read the session view and the reference's cell.
- Global reads and writes update the shared global override table.

`ActiveActivator` carries a script-enabled `ACTI` model path, its world transform and scale. A scripted rain script enables and moves its near and far activator references; the session exposes them to the renderer, which places their model roots relative to the player eye.

## Implemented subset

The VM decodes compiled lines with the `Begin` GameMode flow, `End`, `Set`, `If`/`ElseIf`/`Else`/`EndIf`, `ScriptName` and `Return` opcodes. It evaluates typed postfix expressions with locals, globals, references, comparisons and arithmetic. The command table currently covers `GetPos`, `GetAngle`, `GetSecondsPassed`, `Enable`, `Disable`, `GetDisabled`, `IsRaining`, `MoveTo` and `IsInInterior`.

A quest script whose commands, expressions or direct form references are outside the supported runtime surface is skipped rather than partially executed. General script coverage, reference scripts, result scripts, magic effects, events, save persistence and the full command table remain open under [#371](https://github.com/harzowl/openfnv/issues/371) and [#26](https://github.com/harzowl/openfnv/issues/26).

## Scheduling and assumptions

A quest delay comes from `QUST DATA` when non-zero; otherwise the runtime uses the documented five-second default. The startup stagger, settings-driven default and deferred reference actions behind `Enable`, `Disable` and `MoveTo` are tracked by `TODO(#371)` markers until compared with retail. Errors stop the script and leave it disabled for later frames.

## Tests

Unit tests cover bytecode tokenization, expression arithmetic and error cases, `If`/`Else` skips, reference commands, command support screening and quest scheduler instances. Session tests cover a synthetic rain quest and, when `OPENFNV_GAME_DATA_DIR` is set, the add-on rain script's normal and upward-pitched activator models.

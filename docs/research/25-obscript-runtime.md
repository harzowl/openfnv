# Research 25: ObScript runtime contract

Status: research note, not a design or an implementation plan. The retail game is the oracle; a reading from the decompilation reference is a hypothesis until the oracle or public documentation confirms it [S29][S31]. Evidence used here is public documentation and the pinned reference checkout; no game files, local paths or decompiled output are reproduced.

## Question

Which ObScript VM behaviours are observable and must be reproduced? This narrows the broad scripting research [S11] to the runtime. Compiler behaviour, editor tooling and NVSE extensions are separated from the runtime contract here.

## Finding in one paragraph

The ObScript runtime is a synchronous, non-preemptive line interpreter over compiled `SCPT` bytecode. Each run creates or borrows a per-instance locals store, executes a sequence of two-byte opcode records with relative skip lengths, and returns when the script ends, returns, errors or reaches an end block. Latency is not implemented as instruction suspension: it comes from quest script delays, magic-effect start/update/finish calls, event dispatch on later frames and deferred side-effect queues processed after script execution. Observable parity therefore needs the bytecode decoder, expression evaluator, locals store, command argument decoding, event and result-script order, save/load locals and the frame/tick points that drive scripts and queued actions.

## Decision this unblocks

The map can settle one implementation boundary: a first-party, Bevy-free script runtime crate with four replaceable seams.

1. **Script data and bytecode decoder.** Parse compiled `SCPT` records into headers, referenced-object tables, variable tables and line records. Keep source text for diagnostics, but execute compiled data; recompiling vanilla source is not part of the runtime contract.
2. **VM and expression engine.** Execute flow lines, postfix expressions and typed locals with fixed stack/depth limits and the reference's stop-on-error behaviour. Expose trace hooks at line, expression, local write and error boundaries.
3. **Command host.** Register the exact opcode table and per-command parameter descriptors. The VM decodes arguments using those descriptors; game systems implement command effects and read or write game state through a host interface.
4. **Scheduler and persistence.** Drive quest scripts, object/reference scripts, magic-effect scripts, result scripts and delayed actions from the game loop; save and load locals and quest script state by variable ID.

The compiler is not required to execute vanilla scripts. Its runtime reachability and save interactions are [ticket #26](https://github.com/harzowl/openfnv/issues/26). NVSE user-defined functions, arrays, strings and event handlers are third-party extensions, not the vanilla contract [S11][S12][S13].

## Script record and bytecode contract

A script record carries a header, source text, compiled bytecode, a variable table and a referenced-object table [S16][S29]. The header contains a variable count, a referenced-object count, compiled size, a data offset and flags for compiled, quest and effect scripts [S29].

The runtime reads the compiled `SCDA` bytes and resolves references through the record's referenced-object table. The table is indexed by 16-bit reference numbers embedded in bytecode lines. On load the reference validates the table count against the header; a missing referenced form or count mismatch disables the script with a warning and clears its executable size [S29].

Compiled data is a stream of 16-bit little-endian words. The decoder advances line by line using the line length and skip counts; it must not treat the stream as a simple instruction array, because branch records skip bytes belonging to other lines [S29].

### Flow opcodes

The flow section occupies opcodes 16 through 31. The reference's flow records are [S29]:

| Opcode | Flow line                 | Runtime effect                                                                                                                                                        |
| -----: | ------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
|     16 | Begin block               | Reads a 16-bit block ID and 32-bit skip length, then optional block arguments; decides whether to skip the block body.                                                |
|     17 | End block                 | Marks the end of a block body; treated as a no-op during normal line evaluation.                                                                                      |
|     18 | Short literal             | Pushes or defines a 16-bit value.                                                                                                                                     |
|     19 | Long literal              | Pushes or defines a 32-bit value.                                                                                                                                     |
|     20 | Float literal             | Pushes or defines a floating-point value.                                                                                                                             |
|     21 | Set                       | Reads a variable-kind tag, optional reference/variable index, a 16-bit expression byte length and a postfix expression; writes a local, global or reference variable. |
|     22 | If                        | Reads a relative skip count, a 16-bit condition length and a postfix condition; tracks the conditional state for nested branches.                                     |
|     23 | Else                      | Reads a relative skip count and flips the active branch state when a prior condition passed.                                                                          |
|     24 | ElseIf                    | Reads a skip count and condition; evaluates only when no earlier branch in the block passed.                                                                          |
|     25 | EndIf                     | Pops one conditional nesting level.                                                                                                                                   |
|     26 | While                     | Starts a loop with condition and relative skip data.                                                                                                                  |
|     27 | EndWhile                  | Closes the loop and returns to its condition when active.                                                                                                             |
|     28 | Reference function prefix | Reads a 16-bit referenced-object index and then the real function opcode; resolves the line owner for the command.                                                    |
|     29 | Script name               | Marker record with no execution effect.                                                                                                                               |
|     30 | Return                    | Terminates the current script run.                                                                                                                                    |
|     31 | Reference                 | Carries a reference operand used by the line.                                                                                                                         |

The reference runner keeps ten nested `if` states and ten nested `while` states. Overflow or underflow of either stack produces a script or expression error and stops execution [S29]. An unknown reference index, an unknown opcode or a command requiring an owner when none is present also stops execution and invalidates the script for that run [S29].

### Command opcodes

Non-flow opcodes select a command from the game's fixed command table. The observed sections are console commands (206 opcodes from 256 through 461), script/gameplay functions (635 opcodes from 4096 through 4730) and the done marker at 65535 [S29].

Command names and their short aliases are matched case-insensitively when source text is compiled, including console input compiled as a temporary script [S29].

Each command entry owns metadata: canonical and short names, output kind, description, parameter descriptors, an execution callback, a compile callback and a condition callback, plus flags for requiring a reference owner and setting the runner's execution stop flag [S29]. Runtime argument decoding therefore needs the parameter descriptors, not a single global encoding. A command receives the decoded arguments, the current owner reference, container, script, locals and a mutable byte offset; it returns a result and advances the offset by exactly the bytes it consumed [S29].

The compiler callback belongs to compiler support, not to the runtime interpreter. The condition callback belongs to condition evaluation, which shares the command surface but runs outside normal bytecode execution [S29].

### Expressions

Expression operands are evaluated with an operator stack of 64 entries and an operand stack of 32 entries [S29]. The reference's expression operators are parentheses, logical `and` and `or`, comparisons (`<=`, `<`, `>=`, `>`, `=`, `!=`), arithmetic (`+`, `-`, `*`, `/`, `%`) and unary minus [S29].

A compiled expression is a postfix token sequence. Tokens include integer, floating-point and string literals, script variables, global variables, reference variables, function calls that return a value and form references [S16][S29]. Expression errors are recorded separately from script errors and abort the line; the error text is emitted to the script warning path [S29]. The parser has 512-byte expression and token buffers, so long or malformed expressions are a hostile-input case as well as a semantic error [S29].

The runtime must preserve numeric behaviour: values are carried as doubles; integer script variables truncate when written; comparisons and short-circuiting follow the reference evaluator; division and modulus edge cases, missing variables and non-numeric operands are capture points [S29].

## Locals, variables and persistence

Each script instance has a locals store containing its master script, a list of local variables, an action-flag list and optional script-effect state [S29].

A local variable record carries a 32-bit variable ID, an 8-byte double value and a string flag [S29]. The script record's variable table maps source names to those IDs. Lookups use the ID, not the source name, and a missing ID produces a warning and leaves the value unchanged [S29].

Reference-valued variables store a numeric form identifier in the double's bits. Save records mark reference entries with the high bit of the variable ID and store the form identifier after stripping that marker; ordinary nonzero locals store the variable ID and eight-byte value [S29]. Zero-valued locals are omitted from the saved local block, so loading must recreate omitted locals from the script's variable table [S29].

The locals store is attached to its owner: reference scripts keep locals in extra data on the reference; quest scripts keep quest locals on the quest; magic-effect scripts keep effect locals on the active effect [S29]. Script effect locals also carry a pointer-like effect payload whose presence is saved, and loading initializes it when the current save version includes it [S29].

`Set` on a global writes the global's float value. `Set` on a local writes an integer for long/short variables and a double for float variables. The reference marks changed reference owners for script-variable persistence under its cell and temporary-reference rules [S29].

Saving and loading are part of the runtime contract, not a serializer detail:

- A save writes the count and entries of nonzero locals in the locals list, the script-effect payload flag, and the effect payload data when present [S29].
- Loading reads those entries and assigns them by variable ID, warns for missing IDs, restores the effect payload flag and, on newer save versions, reads an additional load flag that restores action flag `0x1000` [S29].
- Reverting a script instance clears its local list back to the script's template variables and clears action flags and effect data [S29].
- Quest stage scripts and quest state are save-baked, so capture tests must cover both script locals and quest stage state [S9].

Action flags are a separate per-instance state: entries pair a form with flag bits, can be set and cleared by commands or events, and are cleared after a successful complete run unless the run was partial [S29]. Their exact flag meanings are command-specific and need capture coverage.

## Execution model

A run is entered with the script, owner reference, optional locals, owner container, partial-script flag, script-effect start flag, script-effect finish flag and elapsed seconds [S29]. If no locals are supplied, the runtime allocates a temporary locals store for the run [S29].

The reference keeps a reusable runner behind a script-run lock. If the lock is already held, a temporary runner is allocated and restored around the nested run [S29]. A runner tracks the current container, object, locals, dialogue topic, global, running script, error state, conditional/loop stacks and an execution-stop flag [S29]. Re-entering the same runner while it already has a running script emits a nested-script warning and refuses the run [S29].

The execution loop reads the next line, honors a line skip counter, terminates on the return flow opcode, evaluates ordinary lines, and advances by the line size plus any branch skip count [S29]. On an error, the runner stops and the script header's executable size is cleared so the invalid script does not run again [S29]. A full successful run clears action flags unless it was a partial run [S29].

### Quest scripts and delays

Quest scripts run only while the quest is enabled [S29]. The reference gates each quest script with a delay timer:

1. If the script is a quest script and its remaining delay is positive, subtract the frame's game seconds and accumulate them in a seconds buffer; return without executing while the remaining delay stays positive [S29].
2. After a run, reload the delay from the game setting for quest script delay, or the quest's overridden delay, and clear the seconds buffer [S29].
3. `SetQuestDelay` changes the quest's script processing delay [S29].

The game setting default is five seconds according to public quest-script documentation [S7][S10]; the exact setting value and buffer interaction are capture items.

### Frame and result-script order

At the frame script phase, the reference takes a busy guard and script lock, clears per-frame script caches, then runs in this order [S29]:

1. Every enabled quest script in the data handler's quest-list order.
2. The current interior cell's scripts, or exterior cell scripts found by scanning the loaded grid until a cell reports that it ran scripts.
3. The player reference's script.

The frame order is observable because stage changes, global writes and queued side effects from an earlier script can affect later scripts in the same frame [S29].

Quest stage completion is synchronous and re-entrant. `SetStage` returns success when a matching stage exists; setting a stage on a non-running quest enables the quest; stage completion applies conditions, records the completion date, may complete or fail the quest, may complete an objective and may select the next quest [S8][S9][S29]. Then it runs the stage's result script immediately with the player as owner and the player reference's locals [S29]. A stage that already completed is refused when repeat stages are disabled [S9][S29]. A result script calling `SetStage` runs nested through the script-run lock before the outer result script continues [S29].

Dialogue result scripts, package scripts and magic-effect result scripts use the same script-run entry point and need their own capture points [S29].

### Events

`Begin` blocks are the event surface. Each complete script run visits the script's `Begin` records; a block callback decides whether its event condition passes, and a false result skips the block body using the block's skip length [S5][S29].

The block table includes frame blocks (`GameMode`, `MenuMode` with an optional menu type), reference events such as activation, add/equip/drop/hit/death/trigger/open/close, package and dialogue events, and script-effect start/finish/update blocks [S5][S29].

The block callback receives the current block arguments, owner reference, container, script and locals. `GameMode` returns false while a save/load or pause fade is active; effect-start/finish return their state from the effect locals; `MenuMode` compares against the supplied mode [S29]. A parameterized block decodes its event arguments before dispatch, and scripts with a missing required reference stop with a warning [S29].

### Script effects and latent work

Magic-effect scripts receive three runtime calls: start, update with elapsed seconds and finish [S5][S29]. Start creates effect locals and runs the start block; update runs the effect block with the elapsed seconds; finish runs the finish block and releases the effect locals [S29]. The effect locals store the start/finish state used by the block callbacks and are saved and copied with the active effect [S29].

The VM has no yield or sleep instruction. Commands that need later work either queue side effects for the game's task queue or mutate state immediately. The reference also keeps deferred reference-action lists: enabled references, disabled references, fade-hidden references and references to delete. They are processed in a post-frame pass after the frame's scripts and before queued menu work [S29].

Parity must therefore trace both sides: commands and their immediate mutations, plus queued work in the order it is drained. Examples include enable/disable delays, fade-dependent disables, deletions and commands that switch between immediate and queued execution depending on engine state [S29].

## Runtime versus compiler and tools

| Concern       | Runtime contract                                                                                   | Separate compiler/tooling concern                                            |
| ------------- | -------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------- |
| Script record | Read `SCHR` header, `SCTX` source for diagnostics, `SCDA` bytecode, variable and reference tables. | Emit `SCDA`, variable indices and compiler metadata.                         |
| Flow lines    | Decode and execute all 16 flow opcodes with skip lengths and stack limits.                         | Generate branch skip lengths and loop layout.                                |
| Expressions   | Evaluate postfix tokens, operands, operators, function calls and errors.                           | Tokenize source, assign operator precedence and allocate expression buffers. |
| Commands      | Lookup by opcode, decode declared arguments, execute callback, return result and offset.           | Compile command calls, validate parameter syntax and map aliases.            |
| Locals        | Create zeroed locals by variable ID, read/write, save/load and revert.                             | Assign stable variable IDs from names and diagnose renames/reorders.         |
| Errors        | Stop execution, clear executable size, emit warning and preserve error kind.                       | Produce source diagnostics, line/column and compiler error codes.            |
| NVSE          | Out of vanilla runtime contract.                                                                   | Optional extension surface; not a parity dependency.                         |

The source text stays in records and save data may refer to variable IDs. Executing vanilla bytecode is therefore sufficient to run loaded scripts; console input is the runtime exception because each entered line is compiled as a temporary script before it runs.

### Compiler runtime scope

The executable keeps its script compiler because console input is compiled at runtime. The console owns one compiler object for its lifetime. Running a console line creates a temporary script object, sets its source text, compiles it with the console compiler and the current console reference in output-enabled mode, force-runs the resulting bytecode, and destroys the temporary script. Console batch scripts use the same path.

No loaded script executes the compiler. Loaded `SCPT` records continue to run their stored compiled data, and no script command or save/load path recompiles a script record. Recompilation therefore cannot change an existing script record's variable IDs or saved locals. Console scripts are temporary and never enter saves; their compile-time variable table lives only in the temporary script.

Compiler functions in the executable are runtime-observable console behaviour and remain covered ledger rows, not an exclusion. The external editor compiler is editor tooling and is outside the executable ledger. Tests for the compiler must cover the console temporary-script lifecycle, source diagnostics, variable allocation within one console line, and the absence of mutations to loaded script records.

## Parity capture points

A script trace needs enough fields to replay and compare state transitions without relying on screenshots. Capture points should record:

- **Run entry and exit:** script FormID and editor ID, script type, owner reference/form/container, locals instance ID, entry reason (frame, event, result, effect update, console), partial/effect flags, elapsed seconds, lock/nesting depth, final status and error kind.
- **Line execution:** byte offset, opcode, decoded flow payload or command opcode, raw parameter bytes when relevant, branch taken or skip length, and resulting line offset.
- **Expression evaluation:** operator/operand count, operand values, command calls used as operands, result, truncation and expression error.
- **Locals and action flags:** variable ID, variable name when available, type, value before and after writes, reference form identifier, string flag, action-flag entries, and instances created or destroyed.
- **Commands and side effects:** decoded arguments, return value, changed global/quest/reference/inventory state, and any queued task with its queue position.
- **Events:** block ID and arguments, subject and target references, condition result, block skipped or entered, and effect start/update/finish state.
- **Quest flow:** stage request and result, condition result, stage completion date/state, objective state, completion/failure, next quest and the exact start/end order of result scripts.
- **Frame ordering:** quest script delay/skip decisions, quest list order, interior/exterior cell script selection, player script position and delayed-action drain order.
- **Persistence:** script record variable/reference tables, saved local entries, effect payload and load flag, load warnings for missing IDs, revert results and quest stage state.

Traces should record the game tick and enough loop input to compare fixed-step and variable-delta runs. Raw captures stay outside the repository [S31][S32].

## Open questions and next evidence

1. **Complete command argument descriptors.** The command table metadata is available in the reference, but each command's wire tags and edge cases need a corpus and decoder tests. Capture every vanilla command used by quest, weather, dialogue and result scripts first.
2. **Exact argument token format.** The shared TES4 documentation is for Oblivion; FNV deltas in operand tags, string encoding and function argument tags need confirmation against a byte-level corpus [S16].
3. **`while` skip encoding.** The flow IDs and stack limits are known; exact while/endwhile branch payloads and loop-limit errors need fixtures.
4. **Action flag semantics.** Flag bits are command-specific; inventory the bits used by vanilla scripts and capture their set/clear/save lifetime.
5. **Deferred task ordering.** The main loop drains delayed reference actions after scripts; the complete order against AI, process lists, menu updates and the task queue is a capture point.
6. **Save version differences.** The locals loader branches on save version for effect payloads and the load flag; capture each supported retail version or record the minimum version in scope.
7. **Script error policy.** Vanilla records may contain warnings or malformed references; capture whether the game clears executable size, continues other scripts and what it logs.
8. **String variables and locale.** Vanilla script locals have a string flag, but NVSE introduces broader string features; establish which string operations are vanilla and which are extension-only [S11][S16].
9. **Dialogue and package result scripts.** These share the VM but have different owner/target/locals and event timing; capture them separately from quest stage scripts.

## Sources

Sources were consulted for this note; the reference can change only by re-pinning and re-reading it [S31].

- [S4] GECK Wiki, _Scripting for Beginners_. https://geckwiki.com/index.php/Scripting_for_Beginners
- [S5] GECK Wiki, _Begin_. https://geckwiki.com/index.php/Begin
- [S6] GECK Wiki, _GameMode_. https://geckwiki.com/index.php/GameMode
- [S7] GECK Wiki, _Quest scripts_. https://geckwiki.com/index.php/Quest_scripts
- [S8] GECK Wiki, _SetStage_. https://geckwiki.com/index.php/SetStage
- [S9] GECK Wiki, _Quest Stages Tab_. https://geckwiki.com/index.php/Quest_Stages_Tab
- [S10] GECK Wiki, _Quest Data Tab_. https://geckwiki.com/index.php/Quest_Data_Tab
- [S11] OpenFNV, _Research 11: Scripting, UI and localization parity_ (research branch note). https://github.com/harzowl/openfnv/blob/research/11-scripting-ui/docs/research/11-scripting-ui.md
- [S12] GECK Wiki, _NVSE Event Handling_. https://geckwiki.com/index.php?title=NVSE_Event_Handling
- [S13] GECK Wiki, _NVSE Opcode Base_. https://geckwiki.com/index.php/NVSE_Opcode_Base
- [S16] UESP Wiki, _Oblivion Mod:Mod File Format/SCPT_. https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/SCPT
- [S29] Reference reconstruction, `momusdigital/fnv_decomp` (public decompilation). https://github.com/momusdigital/fnv_decomp. Units consulted: script record, script header, script data, script runner, script run manager, expression evaluator, script locals, quest, quest stage, quest stage item, active script effect, game main loop and delayed script actions. Readings remain hypotheses until confirmed by the oracle [S31].
- [S31] OpenFNV, _docs/parity/README.md_ (oracle, ledger and middleware parity rule). https://github.com/harzowl/openfnv/blob/main/docs/parity/README.md

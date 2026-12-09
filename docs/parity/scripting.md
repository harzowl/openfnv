# Scripting, conditions and console

Research ticket #181. A hypothesis map of the Fallout: New Vegas script unit, compiler, virtual machine, condition system and console: file format, scopes, event blocks, the command table, condition functions, the console surface, debug toggles, and the hooks each game subsystem must expose.

The local decompilation is an information aid for finding how something was done, not authority. It supplies leads for behaviour and layout; every lead is labelled and treated as a hypothesis. Its code, identifiers, comments, structure and assets are never copied. Nothing here is established original behaviour unless tagged `[documented]` or `[observed]`.

No retail runtime trace was made for this page. Command names, aliases, arguments and condition indices come from public data dumps and public documentation. The VM and compiler internals below are decompilation hypotheses until a retail probe or a fuller public format note confirms them.

## Sources and tags

- `[documented]` — GECK, fopdoc, the Fallout Wiki, UESP, or a public function-table dump.
- `[observed]` — reproduced in the retail game. This page has no new oracle captures.
- `[decomp lead]` — a **hypothesis** from the local decompilation. The unit and entry point locate a lead; they are never authority, evidence, copied code or a design requirement.
- `[hypothesis]` — unconfirmed and not tied to a decompilation lead.

Decompilation-lead shorthand:

| Key | Unit |
| --- | --- |
| `TS` | `fallout_shared/tesscript.cpp` |
| `TRM` | `fallout_shared/tesscriptrunmanager.cpp` |
| `TC` | `fallout_shared/tesscriptcompiler.cpp` |
| `EX` | `fallout_shared/expression.cpp` |
| `CF` | `fallout_shared/tesconditionfunctions.cpp` |
| `TF` | `fallout_shared/tesscriptfunctions.cpp` |
| `CI` | `fallout_shared/tesconditionitem.cpp` |
| `MC` | `fallout/interface/menuconsole.cpp` |
| `H` | `include/Script.h`, `include/ScriptHeaderData.h`, `include/SCRIPT_OUTPUT.h`, `include/ScriptFunctionInfo.h`, `include/COMPILER_NAME.h`, `include/ExpressionOperator.h` |

## Shape of the surface

The script language has one function table. Console commands sit in a separate low range of the same 16-bit opcode space; condition functions are the function table itself.

| Surface | Opcode range | Slots | Named | Condition-capable |
| --- | --- | ---: | ---: | ---: |
| Console commands | `0x0100`–`0x01CC` | 205 | 205 | — |
| Script functions, base range | `0x1000`–`0x11D8` | 473 | 452 | 211 |
| Script functions, FNV additions | `0x11D9`–`0x1271` | 153 | 153 | 39 |
| Script functions, total | `0x1000`–`0x1271` | 626 | 605 | 250 |
| Event block types | `0`–`37` | 38 | 36 | — |

`[documented: community FNV function/event dump]` `[documented: fopdoc, CTDA function indices]`

The ticket's **473 `Cmd_*` commands** are the base range `0x1000`–`0x11D8`: 473 table slots, of which 452 are named and 21 are reserved. Fallout: New Vegas appends 153 functions at `0x11D9`–`0x1271`. The split is inferred from the table order: the base range ends exactly at slot 473, and every entry after it is an FNV-specific hook (reputation, challenges, casino, hardcore, DLC, weapon health, screen splatter, extra menus). `[hypothesis]` Confirm the split against the retail executable and the shipped masters before treating it as a hard boundary.

The public dump occupies 626 slots and stops at `0x1271`; the decompilation's lookup loop covers a 640-slot table (`0x1000`–`0x127F`), so 14 slots at the top are unnamed. `[decomp lead: TC, ScriptCompiler_GetFunction]` Of the 626 occupied slots, 21 are reserved names with no behaviour; the coverage matrix lists 605 named commands. The 205 console slots are a separate range: the local decompilation resolves them as `0x100`–`0x1CC`, and the public table matches that count. `[documented: community FNV function/event dump]` `[decomp lead: TC, GetFunctionByOpcode]`

## Script units and file format

A script is a `SCPT` record or an embedded script collection. fopdoc gives the subrecord set:

| Subrecord | Meaning |
| --- | --- |
| `EDID` | Editor ID (`SCPT` only). |
| `SCHR` | Basic script data: 4 unused bytes, reference count, compiled size, variable count, script type, flags. |
| `SCDA` | Compiled script bytes. This is what the VM runs. |
| `SCTX` | Script source text. Retained for editing and recompilation. |
| `SLSD` + `SCVR` | Local variable list: index and flags, then the variable name. |
| `SCRO` | A reference used by the script: a FormID, or a local-variable reference index. |

`[documented: fopdoc, Script; fopdoc, SCHR]`

`SCHR` is 20 bytes. The type values are:

| Value | Type |
| ---: | --- |
| `0` | Object |
| `1` | Quest |
| `0x100` | Effect |

The only documented `SCHR` flag is `0x0001` Enabled. `[documented: fopdoc, SCHR]`

`SLSD` is 24 bytes: index `u32`, 12 unused bytes, a flags byte, and 7 unused bytes. Flag `0x01` is `IsLongOrShort`. `SCVR` is a null-terminated name. `[documented: fopdoc, Script — Local Variables]`

The FNV page lists only `SCRO`; the Oblivion page also lists `SCRV` for reference variables. The decompilation resolves an `SCRO` entry either as a FormID or through the script's local variables, so the on-disk word can be a local index. `[documented: UESP, Oblivion SCPT]` `[decomp lead: TS, Script::GetReferencedObject]` The exact rule that distinguishes the two cases in FNV is a hypothesis.

An empty script has a four-byte `SCDA`: `1D 00 00 00`, the script-name statement with a zero-length body. `[documented: UESP, Oblivion SCPT]`

The file header and the in-memory header are not the same struct. The VM keeps a reference ID, a data size, a data offset and compiled/quest/effect flags in addition to the on-disk counts. `[decomp lead: H, ScriptHeaderData]` Do not use the in-memory field order to parse `SCHR`.

### Embedded script units

A named `SCPT` is only one owner. The same script collection is embedded in other records:

| Owner | Field or collection | Shape | Scope |
| --- | --- | --- | --- |
| `SCPT` | Script collection | Full script | Object, quest or effect |
| `QUST` | `SCRI` | Full script | Quest |
| `QUST` stage log entry | Embedded script after `CNAM` | Result fragment | Quest stage |
| `INFO` | Embedded script, Begin and End | Result fragment | Dialogue |
| `PACK` | `POBA` / `POEA` / `POCA` embedded script | Result fragment | Package begin, end, change |
| `TERM` | Embedded script | Result fragment | Terminal |
| `REFR` patrol data | Embedded script | Result fragment | Patrol |
| `PERK` entry | Embedded script after `EPF3` | Result fragment | Perk entry point |

`[documented: fopdoc, QUST; INFO; PACK; TERM; REFR; PERK]`

The distinction that matters for the VM is not "named versus embedded"; it is whether the unit is a full script with `Begin` blocks or a result fragment that runs once on an event. Result fragments have no script name and no `Begin` blocks. `[documented: UESP, Result scripts]`

## Scopes and variables

Scripts differ by what `this` is, where locals live, and which blocks can run.

| Scope | Script type | Owner | Blocks | Locals | Remote variable access |
| --- | --- | --- | --- | --- | --- |
| Object / reference | Object | A base form with references, or an inventory item | Reference and general blocks | One set per reference | `Ref.var` for a persistent reference |
| Quest | Quest | A `QUST` record | `GameMode`, `MenuMode` | One set per quest | `Quest.var` |
| Effect | Effect | A magic effect applied to a target | `ScriptEffectStart`, `ScriptEffectUpdate`, `ScriptEffectFinish` | One set per target and effect instance | Not remote |
| Dialogue result | Embedded in `INFO` | The speaking actor | None; runs once | None declared | Uses the speaking actor as the implied reference |
| Stage result | Embedded in a stage item | The quest | None; runs once | None declared | Quest scope, not a reference |
| Package fragment | Embedded in `PACK` | The actor running the package | None; runs once | None declared | Actor scope |
| Terminal, patrol, perk entry | Embedded | The owning form or reference | None; runs once | None declared | Owner scope |

`[documented: GECK, Scripting for Beginners; GECK, Quest Data Tab; GECK, Quest Stages Tab; GECK, Category:Packages; GECK, Category:Dialogue; fopdoc record pages]`

Vanilla local variables are `int`/`short`/`long` (one 32-bit integer type), `float`, and `ref`. They default to zero. There are no string variables, arrays, maps or user-defined functions in the base language; those are script-extender additions. `[documented: GECK, Scripting for Beginners]` `[documented: GECK, While — NVSE only]`

`set x to expression` writes a local, a quest variable, or a global. A global is a `GLOB` form; a quest variable is addressed as `Quest.var`; a persistent reference's variable is addressed as `Ref.var`. A function return cannot be used directly as the left side of a reference call; store it in a `ref` local first. `[documented: GECK, Scripting for Beginners]`

The on-disk local list gives the index, name and an integer-width flag. The operand encoding in `SCDA` also carries a type tag for each use. How the two interact for float and ref locals is a decompilation lead, not a settled format rule. `[decomp lead: TRM, ScriptRunner::EvaluateLine]` `[hypothesis]`

Persistence follows the owner:

- Reference locals live in the reference's extra data and are saved with it. `[decomp lead: TS, Script::GetOrCreateScriptLocals]`
- Quest locals live on the quest and survive `StopQuest`; `ResetQuest` clears them. `[documented: GECK, ResetQuest]`
- Effect locals belong to the effect instance. They are not reachable from another script, and public notes report them resetting when an actor unloads and reloads. `[documented: GECK, Effect Script; UESP, Magic effect scripts]`
- Result fragments must not declare variables. A dialogue result that declares a variable overwrites the quest variable at the same index. `[documented: GECK, Category:Dialogue]`

`GetSecondsPassed` is per script: repeated calls in one frame return the same value, and `SetGlobalTimeMultiplier` scales it. `[documented: GECK, GetSecondsPassed]` Quest scripts are gated by a separate processing delay. `[documented: GECK, SetQuestDelay]`

## Event blocks

The block type is a 16-bit ID stored in the `Begin` statement. The public table has 38 IDs; two are unused.

| ID | Block | Parameter | Runs on | Trigger | Subsystem |
| ---: | --- | --- | --- | --- | --- |
| 0 | `GameMode` | — | Object, quest, effect | Every frame; quest scripts on the processing delay | Runtime |
| 1 | `MenuMode` | Menu type | All | Every frame while a menu is open; optional type filter | UI |
| 2 | `OnActivate` | — | Object | Reference activated | World |
| 3 | `OnAdd` | Container | Object (inventory item) | Item added to a container | Inventory |
| 4 | `OnEquip` | Actor / container | Object | Item equipped | Inventory |
| 5 | `OnUnequip` | Actor / container | Object | Item unequipped | Inventory |
| 6 | `OnDrop` | Container | Object | Item dropped | Inventory |
| 7 | `SayToDone` | Topic | Object | A `SayTo` line finishes | Dialogue |
| 8 | `OnHit` | Actor | Object | Reference hit | Combat |
| 9 | `OnHitWith` | Object | Object | Reference hit by a weapon | Combat |
| 10 | `OnDeath` | Actor | Object (actor) | Actor dies | Combat |
| 11 | `OnMurder` | Actor | Object (actor) | Actor is murdered | Faction, combat |
| 12 | `OnCombatEnd` | — | Object (actor) | Actor leaves combat | Combat |
| 13 | — | — | — | Unused | — |
| 14 | — | — | — | Unused | — |
| 15 | `OnPackageStart` | Package | Object (actor) | Package starts | AI |
| 16 | `OnPackageDone` | Package | Object (actor) | Package completes or fails | AI |
| 17 | `ScriptEffectStart` | — | Effect | Effect applied | Magic |
| 18 | `ScriptEffectFinish` | — | Effect | Effect removed | Magic |
| 19 | `ScriptEffectUpdate` | — | Effect | Effect updates | Magic |
| 20 | `OnPackageChange` | Package | Object (actor) | Actor changes package | AI |
| 21 | `OnLoad` | — | Object | Object's 3D loads | World |
| 22 | `OnMagicEffectHit` | Magic effect | Object | Magic effect hits | Magic |
| 23 | `OnSell` | Actor | Object | Item sold | Inventory, dialogue |
| 24 | `OnTrigger` | Reference | Object (trigger) | Trigger fires | World |
| 25 | `OnStartCombat` | Actor | Object (actor) | Actor enters combat | Combat |
| 26 | `OnTriggerEnter` | Reference | Object (trigger) | Reference enters trigger | World |
| 27 | `OnTriggerLeave` | Reference | Object (trigger) | Reference leaves trigger | World |
| 28 | `OnActorEquip` | Object | Object (actor) | Actor equips an item | Inventory |
| 29 | `OnActorUnequip` | Object | Object (actor) | Actor unequips an item | Inventory |
| 30 | `OnReset` | — | Object | Cell resets | World |
| 31 | `OnOpen` | — | Object | Object opens | World |
| 32 | `OnClose` | — | Object | Object closes | World |
| 33 | `OnGrab` | — | Object | Object grabbed | Physics, world |
| 34 | `OnRelease` | — | Object | Object released | Physics, world |
| 35 | `OnDestructionStageChange` | Integer | Object | Destruction stage changes | World |
| 36 | `OnFire` | — | Object (weapon) | Weapon fires | Combat |
| 37 | `OnNPCActivate` | — | Object | NPC is activated | World, dialogue |

`[documented: community FNV function/event dump; GECK, Begin]` Parameter labels follow the public dump. The GECK labels `OnEquip`'s parameter `ActorID` and `OnUnequip`'s `ContainerRefID`; treat the exact actor/container distinction as an oracle check. `[hypothesis]`

Several blocks of the same type with different parameters are all evaluated; an unparameterised block also runs when a parameterised one matches. Blocks are evaluated top to bottom in source order. `[documented: GECK, Begin]`

`OnActivate` suppresses the object's default activation; call `Activate` inside the block to run it. `AddItem` fires `OnAdd` once per item in the count. `OnDeath` runs after the dying timer, which is 2 seconds in vanilla. `[documented: GECK, OnActivate; GECK, AddItem; GECK, OnDeath]` The timing comparison belongs to [Acceptance](acceptance.md#scripts).

Quest scripts cannot use reference block types. Effect scripts use the three `ScriptEffect*` blocks; public notes also describe `OnActivate` and `MenuMode` behaving specially in an effect script. `[documented: GECK, Scripting for Beginners; GECK, OnActivate]`

`OnPackageDone` and `OnPackageChange` do not fire for temporary interrupt packages such as combat or conversation. `[documented: GECK, OnPackageDone; GECK, OnPackageChange]`

The script extender overlays block ID 13 with its `Function` block. That is outside base-game parity. `[documented: GECK, Begin — NVSE note]`

## Compiler

The compiler turns source text into `SCDA` and stores the source as `SCTX`. The retail console also compiles each entered line at runtime; the GECK uses the same language for authored scripts. `[documented: Fallout Wiki, Console Commands]` `[decomp lead: MC, ConsoleManager::Idle]`

A minimal script has a name, declarations, and one or more blocks:

```text
scn MySwitchScript
short pressed
ref actor

begin OnActivate
    set actor to GetActionRef
    if actor == player
        set pressed to 1
        Activate player
    endif
end
```

The grammar the base compiler accepts:

| Form | Notes |
| --- | --- |
| `ScriptName name` / `scn name` | Required for a named script; absent from result fragments. |
| `short`, `int`, `long`, `float`, `ref` declarations | At top level, outside blocks; default zero. |
| `begin BlockType [parameter]` … `end` | Blocks evaluated in order. |
| `set variable to expression` | Assignment; no compound assignment in vanilla. |
| `if expr` / `elseif expr` / `else` / `endif` | Nesting allowed. |
| `return` | Ends the current block or script run. |
| Function call | `Name arg1 arg2`, or `reference.Name arg1 arg2`. |
| Expression | Infix `+ - * / %`, comparisons, `&&`, `\|\|`, parentheses, function calls. |

`[documented: GECK, Scripting for Beginners; UESP, Oblivion SCPT — SCDA output codes]`

Vanilla has no `while`/`loop`, no `let`, no `continue`/`break`, no arrays, no strings, and no user-defined functions. Those are New Vegas Script Extender features. `[documented: GECK, While; GECK, Loop]`

Name lookup is case-insensitive and accepts both the long name and the short alias (`GetActorValue` and `GetAV`). The compiler matches a name against a 16-entry command/keyword table, the 640-slot function table and the 205-slot console table. `[decomp lead: TC, ScriptCompiler_GetFunction]` A console name therefore compiles into an authored script; whether the retail VM executes it there is an oracle check.

Parameter checking is by the table's parameter list: count, type and whether a reference is required. `[decomp lead: TF, ExtractArgs]` Optional trailing arguments are omitted from the operand stream; their defaults are the command's concern. `[hypothesis]`

Expressions are compiled from infix to postfix. The evaluation stack does not short-circuit `&&` or `||`; both operands are evaluated before the operator. `[decomp lead: EX, CExpression::Eval]` That matters when the right operand has a side effect, such as a function that mutates state.

The expression buffer is capped at 512 bytes. The decompilation rejects a longer postfix expression and keeps separate operand and operator stacks. `[decomp lead: EX, CExpression::Eval]`

Variable and reference lists are built while compiling:

- Each local gets an `SLSD`/`SCVR` pair and an index.
- Each referenced form gets an `SCRO` entry and a one-based reference index.
- A `reference.Function` call compiles to a reference prefix (`0x001C`) plus the reference index and then the function opcode. `[documented: UESP, Oblivion SCPT]` `[decomp lead: TRM, ScriptRunner::GetNextLine]`
- `set` records the target kind (local, global, or another reference's local), the index and the expression. `[decomp lead: TRM, ScriptRunner::EvaluateLine]`

The compiler has distinct modes for a normal script, the system console and dialogue. `[decomp lead: H, COMPILER_NAME]` The dialogue mode is the likely reason result fragments compile without a script name or `Begin` blocks; the exact relaxation is a hypothesis. `[hypothesis]`

A compile failure leaves the script without a usable compiled body; the GECK reports the error and does not run the failed version. `[hypothesis]` The decompilation reports an expression error by zeroing the script's data size at runtime, which stops execution. `[decomp lead: TRM, ScriptRunner::EvaluateLine]`

## Virtual machine

The VM reads `SCDA` as a stream of statements. Each statement starts with a 16-bit opcode. A reference-prefixed call inserts a 16-bit reference index before the real opcode. A 16-bit line size follows the final opcode, then the statement body.

| Opcode | Statement | Body | Notes |
| ---: | --- | --- | --- |
| `0x0010` | `Begin` | block ID `u16`, skip size `u32` | Skip size jumps over the block when its block function returns false. |
| `0x0011` | `End` | — | Closes a block. |
| `0x0015` | `Set` | target kind, target index, expression size `u16`, expression | Target can be a local, a global, or another reference's local. |
| `0x0016` | `If` | skip count `u16`, expression size `u16`, expression | Skip count jumps to the next `elseif`/`else`/`endif`. |
| `0x0017` | `Else` | skip count `u16` | Skips the remaining arm when an earlier arm matched. |
| `0x0018` | `ElseIf` | skip count `u16`, expression size `u16`, expression | Same layout as `If`. |
| `0x0019` | `EndIf` | — | Clears the nesting state. |
| `0x001A` | `While` | — | Reserved flow code in the base table; NVSE adds the source form. |
| `0x001B` | `EndWhile` | — | Reserved flow code in the base table. |
| `0x001C` | Reference prefix | reference index `u16`, then a function opcode | Used for `ref.Function`. |
| `0x001D` | `ScriptName` | — | Empty body; the name is not stored in `SCDA`. |
| `0x001E` | `Return` | — | Ends the current run. |
| `0x001F` | `Ref` | — | Reserved flow code. |
| `0x0100`–`0x01CC` | Console command | Command-specific | Separate table range. |
| `0x1000`–`0x1271` | Script function | Command-specific | Same table as conditions. |

`[documented: UESP, Oblivion SCPT — SCDA output codes]` `[decomp lead: TRM, ScriptRunner::GetNextLine, ScriptRunner::EvaluateLine; H, SCRIPT_OUTPUT]`

`0x0012`–`0x0014` are the short, long and float operand flow codes in the same enum; the decompilation's line loop does not treat them as top-level statements. `[decomp lead: H, SCRIPT_OUTPUT]`

The numbered execution path is a hypothesis assembled from the decompilation `[decomp lead]`:

1. `Script::Run` rejects a script with a data size of four or less, applies the quest processing delay, and enters the run manager. `[decomp lead: TS, Script::Run]`
2. The runner takes a lock, so script runs are serialised. Nested runs are reported through a nested-run message path. `[decomp lead: TRM, ScriptRunManager::Run]`
3. For each statement, `GetNextLine` reads the opcode, optional reference prefix and line size. A reference prefix that cannot resolve to a form or a local reference stops the script with an error. `[decomp lead: TRM, ScriptRunner::GetNextLine]`
4. `Begin` reads the block ID and skip size, looks up the block function, checks whether a reference is required, and runs the block function. A false result or an initialisation pass adds the skip size to the line size. `[decomp lead: TRM, ScriptRunner::EvaluateLine]`
5. `Set` reads the target kind and index, evaluates the expression, writes the local/global, and marks a non-temporary reference as having changed script variables. `[decomp lead: TRM, ScriptRunner::EvaluateLine]`
6. `If`/`ElseIf` evaluate the expression; a false condition adds the skip count to the lines to skip. `Else` skips its arm when an earlier arm matched. `EndIf` pops the nesting state. `[decomp lead: TRM, ScriptRunner::EvaluateLine]`
7. A function opcode resolves through the function table. A function that requires a reference fails when `this` is null. The function reads its operands from the stream and writes a double result. `[decomp lead: TRM, ScriptRunner::EvaluateLine; TF, ExtractArgs]`
8. A function marked as setting an execution flag stops the object script run. `[decomp lead: TRM, ScriptRunner::EvaluateLine]` Which functions carry that flag is not established.

The run manager is entered from the frame at four points: actor scripts before the process-list lock, the post-swap bulk script pass, delayed actions on references in the post-thread phase, and script-optimisation clears at the end of the idle. `[decomp lead]` The frame order and gates are owned by [Runtime](runtime.md#scripts). Do not duplicate them here.

### Expressions

Expressions are postfix ASCII, not a separate binary opcode stream. The tokens that matter:

| Token | Meaning |
| --- | --- |
| Number text | Integer or float literal. |
| `s`, `l`, `f` followed by an index | Short/long/float local. |
| `G` followed by an index | Global. |
| `r` followed by an index | Reference. |
| `X` followed by a function opcode and parameter bytes | Function call inside an expression. |
| `n`, `z` | Reserved operand forms. |
| Operator characters | `+ - * / %`, comparisons, `&&`, `\|\|`, parentheses, unary minus. |

`[documented: UESP, Oblivion SCPT — SCDA expression codes]` `[decomp lead: EX, CExpression::Eval; TRM, FNVTokenParser::ParseToken]`

The operator enum has left and right parentheses, `&&`, `||`, `<=`, `<`, `>=`, `>`, `==`, `!=`, `-`, `+`, `*`, `/`, `%`, unary minus, and a count sentinel. `[decomp lead: H, ExpressionOperator]` Integer/float coercion happens per operator, and comparisons return 0 or 1. `[decomp lead: EX, CExpression::Eval]`

### Quest timing

`fQuestScriptDelayTime` in `[MAIN]` defaults to 5 seconds. `SetQuestDelay` changes it per quest and is save-baked; zero restores the INI default. A quest script runs only while its quest is running. `[documented: GECK, INI Settings — fQuestScriptDelayTime; GECK, SetQuestDelay; GECK, Quest Data Tab]`

The VM decrements the quest delay by the global frame delta and keeps a per-script seconds buffer. If the delay has not elapsed, the run returns without executing. After a run, the delay is re-armed from the quest's stored delay or the global default. `[decomp lead: TS, Script::Run]` The exact rounding and whether the first run is immediate are oracle checks.

`SetStage` starts the quest if it is not running, then resolves the matching stage items inline: the result fragment runs before the calling script resumes, and a stage result can call `SetStage` again. `GetStage` reports the highest stage ever set, not the most recent one. `[documented: GECK, SetStage; GECK, GetStage]` This is the main reentrancy path the VM must support.

### Errors and limits

The decompilation reports unknown references, missing script locals, unknown functions, invalid variable types and expression failures as script warnings, and stops the affected run. An expression failure zeroes the script's data size, which prevents later runs until recompilation or reload. `[decomp lead: TRM, ScriptRunner::EvaluateLine]` `[hypothesis]`

The expression buffer is capped at 512 bytes; the decompilation's operand stack holds 32 entries and its operator stack 64. `[decomp lead: EX, CExpression::Eval]` These are implementation limits, not documented authoring limits.

## Conditions

A condition is a `CTDA` subrecord. fopdoc gives the layout:

| Field | Size | Meaning |
| --- | --- | --- |
| Type | `u8` plus 3 unused bytes | OR flag, run-on flag and use-global flag; comparison operator. |
| Comparison value | 4 bytes | A float, or a `GLOB` FormID when the use-global flag is set. |
| Function | 4 bytes | Function index. |
| Parameter #1 | 4 bytes | First function parameter. |
| Parameter #2 | 4 bytes | Second function parameter. |
| Run On | `u32` | Subject, target, reference, combat target or linked reference. |
| Reference | FormID | Reference the function runs on, or null. |

`[documented: fopdoc, CTDA]`

The function index is **opcode minus `0x1000`**. The public condition list and the public function table agree on all 250 entries: index 1 is `GetDistance` at `0x1001`, index 14 is `GetActorValue` at `0x100E`, and index 619 is `IsAlwaysHardcore` at `0x126B`. `[documented: fopdoc, CTDA — Function Indices; community FNV function dump]` `[decomp lead: CI, TESConditionItem::SetFunction, TESConditionItem::IsTrue]`

The on-disk comparison constants need a check. fopdoc lists equal/not-equal/greater/greater-equal/less/less-equal as `0x0000`/`0x2000`/`0x4000`/`0x6000`/`0x8000`/`0xA000`, while the decompilation reads a one-byte field with the operator in bits 5–7. `[documented: fopdoc, CTDA — Type Values]` `[decomp lead: CI, TESConditionItem::GetComparisonCondition]` `[hypothesis]` Do not write a parser from either reading until xEdit or the oracle settles the byte order.

Run-on values:

| Value | Subject |
| ---: | --- |
| 0 | Subject |
| 1 | Target |
| 2 | Reference |
| 3 | Combat target |
| 4 | Linked reference |

`[documented: fopdoc, CTDA — Run On Values]`

A condition list is AND by default. The OR flag combines an item with the next item; consecutive ORs form a group with precedence over AND. The GECK documents the resulting `(A AND (B OR C) AND D)` evaluation order. `[documented: GECK, Category:Conditions — AND/OR Precedence]`

Conditions appear on quests, quest stages, objectives, dialogue infos, packages, perks, effect items, terminals and camera paths. Stage conditions cannot use "Run on Target"; most reference functions are invalid on a quest stage because the stage has no reference. `[documented: GECK, Quest Stages Tab; GECK, Category:Conditions]` The quest and dialogue side is owned by [Quests, dialogue and conditions](quests-dialogue.md); do not duplicate its record rules here.

Coverage of the 250 condition functions by command domain:

| Domain | Base | FNV | Condition-capable |
| --- | ---: | ---: | ---: |
| Script VM, state and maths | 13 | 9 | 8 |
| Actors, values and body | 73 | 19 | 62 |
| Inventory and equipment | 31 | 7 | 12 |
| Animation, idle and movement | 14 | 0 | 3 |
| Combat and damage | 36 | 17 | 27 |
| AI, detection and packages | 35 | 2 | 13 |
| Quests and objectives | 14 | 7 | 7 |
| Dialogue and conversation | 21 | 1 | 10 |
| Factions, crime, ownership and reputation | 53 | 9 | 37 |
| Magic, effects and screen effects | 25 | 8 | 4 |
| Cells, worldspaces, weather, time and transforms | 63 | 13 | 38 |
| UI, messages, menus and controls | 31 | 29 | 6 |
| Audio and music | 6 | 6 | 0 |
| Save, load and settings | 6 | 3 | 0 |
| Perks, skills, challenges and progression | 14 | 16 | 7 |
| Form lists and form queries | 16 | 5 | 16 |
| Script-visible debug | 1 | 2 | 0 |
| Reserved slots | 21 | 0 | 0 |
| **Total** | **473** | **153** | **250** |

The condition-capable column is the count of commands in that domain that appear in the CTDA list. A command that is not condition-capable can still be called from a script. Domain assignment is editorial; only the opcode ranges and the CTDA list are format facts.

## Console

The console is a debugging surface, not a gameplay menu. Opening it hides the HUD, pauses the game, freezes the camera and shows a `--- |` prompt. It keeps a command history (up and down arrows) and its font, position, visible line count and colour come from the `[Menu]` INI section. `[documented: Fallout Wiki, Console Commands (Fallout: New Vegas); GECK, INI Settings — Menu]`

The console surface has three layers:

1. Hard-coded console meta commands that are not in the function table (`dof`, `usz`, `tag`, `reload`, `bat`, `rbat`, and similar).
2. The 205 console slots at `0x0100`–`0x01CC`.
3. Script functions at `0x1000`–`0x1271`, called with the selected reference as `this`.

`[decomp lead: MC, ConsoleManager::Idle]` `[documented: community FNV function dump]` `[hypothesis]` Whether every script function is reachable from the console is unconfirmed; the public console pages and the function table are separate lists.

The decompilation compiles each non-meta line as a script with the system-window compiler and the interface's current reference object, rather than dispatching a console-only interpreter. That is the likely reason console input can use script functions and aliases. `[decomp lead: MC, ConsoleManager::Idle]` `[hypothesis]`

### Reference and syntax

| Form | Meaning |
| --- | --- |
| `Command arg arg` | Run on the selected reference where the command requires one. |
| `Reference.Command arg arg` | Run on an explicit reference (`player.`, an EditorID, or a ref variable in a script). |
| `prid <FormID>` | Select a reference for later commands. |
| `set <variable> to <expression>` | Script-style assignment; works on selected reference, quest or global variables. |
| `setav`, `modav`, `forceav`, `getav` | Actor-value family; reference-scoped. |
| `setgs <setting> <value>` / `getgs <setting>` | Game setting, not an INI setting. |
| `setini "setting:category" <value>` / `getini "setting:category"` | INI value. |
| `saveini` | Write the INI files from current values. |
| `bat <file>` / `rbat [file]` | Run or record a batch file. `bat` tries the name and then the name with `.txt`. |
| `scof <file>` / `closefile` | Redirect or close console output. |
| `help` | List commands. |
| `clr` / `cls` | Clear the console output. |

`[documented: Fallout Wiki, Console Commands (Fallout: New Vegas); GECK, Console Functions]` `[decomp lead: MC, ConsoleManager::Idle — bat, rbat, clr, meta commands]`

A console command's arguments are whitespace-separated. FormIDs are hexadecimal; strings that contain spaces need the command's own quoting rules. Command names and aliases are case-insensitive. `[decomp lead: TC, ScriptCompiler::CompileLine]` `[hypothesis]` The exact quoting and escaping rules need an oracle check.

### Console meta commands

These are handled before the line reaches the script compiler. They are not in the 205-slot table.

| Command | Effect |
| --- | --- |
| `dof <distance>` | Set the camera far plane. |
| `usz <x> <y>` | Set the interface screen shape. |
| `clr`, `cls` | Clear output. |
| `tag` | Label the current weapon reference in the world. |
| `reload <menu>`, `reload strings`, `reload mainmenu` | Reload UI assets. |
| `delete <menu>` | Delete a menu. |
| `front`, `stack` | Print the menu stack. |
| `visible <menu>` | Print menu visibility. |
| `exit menus` | Pop the menu stack. |
| `set trait <tile> <trait> <value>` | Set a UI trait. |
| `depth` | Print interface depth. |
| `new fonts`, `old fonts` | Swap font sets. |
| `iso <flags>` | Isolate menu elements. |
| `restore menus` | Restore menu elements. |
| `use workbook` | Open the workbook path. |
| `dump textures` | Dump the texture list. |
| `bat <file>`, `rbat [file]` | Run or record a batch. |

`[decomp lead: MC, ConsoleManager::Idle]` `[hypothesis]` These names and behaviours are not in the public console pages and must be confirmed against the retail console.

### Console surface

The 205 console slots are enumerated in the inventory at the end of this page. The useful groupings are:

| Group | Examples | Surface |
| --- | --- | --- |
| Debug views and toggles | `TDT`, `TAI`, `tcai`, `tdetect`, `TGM`, `TCL`, `tfc`, `TM`, `TSCR` | Enable, disable or display a subsystem. |
| Inspection and dumps | `Show`, `sv`, `sqv`, `sq`, `sqs`, `sqt`, `inv`, `GetAVInfo`, `pai`, `dumps` | Print state. |
| Quests and dialogue | `SetStage`, `GetStage`, `ResetQuest`, `StartAllQuests`, `caqs`, `movetoqt`, `pdialog`, `ShowSubtitle`, `rdf` | Drive or inspect quest and dialogue state. |
| Cells, world and weather | `coc`, `coe`, `cow`, `SetFog`, `SetClipDist`, `SetSkyParam`, `fw`, `sw`, `rw`, `tmm`, `tfow` | Move, reload or change world state. |
| Rendering and effects | `RefreshShaders`, `SLP`, `SISG`, `SetHDRParam`, `SetGamma`, `smb`, `sisme`, `sgrb`, water colour commands | Change the renderer without a rebuild. |
| AI, combat and pathing | `TAI`, `tcai`, `tdetect`, `ToggleHighProcess`, `ToggleAiSchedules`, `CalcPathToPoint`, `dcp`, `fgs` | Drive AI and path debugging. |
| Actors, animation and face | `ShowAnim`, `HairTint`, `ModifyFaceGen`, `TestRaceSexTerminal`, `ToggleFootIK`, `ToggleRagdollAnim` | Actor inspection and pose debugging. |
| Inventory and equipment | `PlayerSpellBook`, `ShowInventory`, `DamageWeapon`, `GetWeaponHealth`, `EnableWeaponMod` | Inventory debugging. |
| Save, load and settings | `SaveGame`, `LoadGame`, `QuitGame`, `SaveIniFiles`, `SetGS`, `SetINI`, `GetINI`, `CopySaves` | Session and configuration. |
| Memory and performance | `OutputMemStats`, `RunMemoryPass`, `ResetMemContexts`, `ResetPerformanceTimers`, `BeginTrace` | Profiling and cleanup. |
| Menus and UI | `CloseAllMenus`, `SetTerminalMenuPos` | Menu control. |

The GECK console category documents 180 functions; the table has 205 slots, so the two lists are not identical. The console-only set is the 205-slot range. Script functions are also reachable from the console when a reference is selected; the reverse direction is not generally documented. `[documented: GECK, Category:Console Functions]` `[hypothesis]`

Using the console disables Steam achievements for the session. Opening it alone does not. `[documented: Fallout Wiki, Console Commands (Fallout: New Vegas)]`

## Debug toggles

Debug toggles are console commands. They change the running game, so a parity test must record their state and restore it.

| Toggle | Alias | Effect | Subsystem |
| --- | --- | --- | --- |
| `ToggleDebugText` | `TDT` | Show the debug text overlay. | Debug |
| `SetDebugText` | `sdt` | Select a debug text page. Public GECK pages say it is disabled in the released game. | Debug |
| `ToggleMenus` | `TM` | Hide all menus. | UI |
| `ToggleScripts` | `TSCR` | Stop or resume script processing. | Script |
| `ToggleAI` | `TAI` | Toggle actor AI. | AI |
| `ToggleCombatAI` | `tcai` | Toggle all combat AI. | AI |
| `ToggleDetection` | `tdetect` | Toggle player detection. | AI |
| `ToggleHighProcess`, `ToggleLowProcess`, `ToggleMiddleHighProcess`, `ToggleMiddleLowProcess` | — | Toggle a process-list tier. | AI |
| `ToggleAiSchedules` | `TAIS` | Toggle AI schedules. | AI |
| `ToggleNavMesh` | `TNM` | Show blocked navmesh. | AI |
| `TogglePathLine` | `TPL` | Show paths. | AI |
| `TogglePathingInfoFunction` | `TPI` | Show pathing information. | AI |
| `ToggleActorMover` | `tam` | Toggle movement through the pathing system. | AI |
| `ToggleGodMode` | `TGM` | Toggle god mode. | Actor |
| `ToggleCollision` | `TCL` | Toggle collision on the selected reference or the player. | Physics |
| `ToggleFlyCam` | `tfc` | Free camera. | Render |
| `ToggleBorders` | `TB` | Show cell borders. | World |
| `ToggleWireframe` | `TWF` | Wireframe world. | Render |
| `ToggleSky` | `TS` | Toggle sky. | Render |
| `ToggleTrees` | `TT` | Toggle trees. | Render |
| `ToggleLeaves` | `TLV` | Toggle leaves. | Render |
| `ToggleGrass` | `TG` | Toggle grass. | Render |
| `ToggleLODLand` | `TLL` | Toggle LOD land. | Render |
| `ToggleShadowVolumes` | `TSV` | Toggle shadow volumes. | Render |
| `ToggleWaterSystem` | `TWS` | Toggle the water system. | Render |
| `ToggleWaterRadius` | `TWR` | Toggle the water radius display. | Render |
| `ToggleOcclusion` | `tocc` | Toggle occlusion queries. | Render |
| `ToggleDecalRendering` | `TDR` | Toggle decal rendering. | Render |
| `ToggleDebugDecal` | `TDD` | Select decal debug view. | Render |
| `ToggleRefractionDebug` | `trd` | Toggle refraction debug texture. | Render |
| `ToggleHDRDebug` | `THD` | Toggle HDR debug textures. | Render |
| `ToggleDepthBias` | `tdb` | Toggle depth bias. | Render |
| `ToggleFullScreenMotionBlur` | `tfsmb` | Toggle full-screen motion blur. | Render |
| `ToggleFootIK`, `ToggleGrabIK`, `ToggleLookIK` | `tfik`, `tgik`, `tlik` | Toggle IK systems. | Animation |
| `ToggleRagdollAnim` | `tra` | Toggle ragdoll animation. | Animation |
| `ToggleCharControllerShape` | `TCCS` | Toggle character-controller shape display. | Physics |
| `ToggleEmotions` | `temo` | Toggle NPC facial emotions. | Actor |
| `ToggleConversations` | `TCONV` | Toggle conversation stats. | Dialogue |
| `ToggleMagicStats` | `TMS` | Toggle magic stats. | Magic |
| `ToggleCombatStats` | `TCS` | Toggle combat stats. | Combat |
| `ToggleFogOfWar` | `TFOW` | Toggle local-map fog of war. | UI |
| `ToggleFullHelp` | `TFH` | Toggle full help. | UI |
| `ToggleLiteBrite` | `tlb` | Lite-brite render mode. | Render |
| `ToggleProjectileDebug` | `TP` | Show projectile debug lines. | Combat |

`[documented: Fallout Wiki, Console Commands; GECK, Debug Text; GECK, ToggleDebugText]`

`ToggleDebugText` enables a set of pages cycled with Scroll Lock. The documented pages are: VATS, FPS, Actor, AITasks, Animation, Audio, BackgroundLoad, Combat, CombatStyle, Destruction, ExteriorLoader, Magic, MemHeaps, NPCAI, Obstacles, ParticleSystem, Pathing, Timing, Player, RenderedTexture, Renderer, SaveGame, ScriptProfiler and Texture. `[documented: GECK, Debug Text; GECK, ToggleDebugText]`

`SetDebugText` is listed in the function table and the Fallout Wiki, but the GECK category page says the function was disabled in the released game. Treat it as a hypothesis until the oracle shows otherwise. `[documented: GECK, Category:SetDebugText]` `[hypothesis]`

`BetaComment` writes a comment to the file named by `[General] sBetaCommentFile`. `[documented: community FNV function dump — BetaComment]`

INI settings that affect debug output:

| Setting | Section | Default | Effect |
| --- | --- | ---: | --- |
| `bAllowConsole` | `[Interface]` | 1 | Console availability; GECK's unused-settings page questions whether it is read. |
| `iConsoleVisibleLines` | `[Menu]` | 15–20 | Console line count. |
| `iConsoleHistorySize` | `[Menu]` | 50 | Remembered commands. |
| `iConsoleTextXPos`, `iConsoleTextYPos` | `[Menu]` | 30, 940 | Console text position. |
| `rDebugTextColor` | `[Menu]` | 255,251,233 | Console text colour. |
| `iDebugTextFont` | `[Menu]` | 3 | Debug text font. |
| `iDebugTextLeftRightOffset`, `iDebugTextTopBottomOffset` | `[Display]` | 10, 20 | Debug text offsets. |
| `bDebugSaveBuffer` | `[Debug]` | 0 | Save debugging. |
| `bDebugFaceGenCriticalSection`, `bDebugFaceGenMultithreading` | `[Debug]` | 0 | GECK's unused list marks both unused. |

`[documented: GECK, INI Settings; Fallout Wiki, Fallout.ini; GECK, Unused INI Settings]`

## Hooks by subsystem

Each command or block is a callback into an engine service. This table names the service, not its implementation. Detailed subsystem behaviour stays on the owning page.

| Subsystem | Script surface | Engine hook required | Owner |
| --- | --- | --- | --- |
| VM and runtime | `GetSecondsPassed`, `GetRandomPercent`, `GetGlobalValue`, `GetScriptVariable`, `GetSelf`, `GetActionRef`, `GetContainer`, `MenuMode`; every block | Script registry, local storage, form resolution, global values, RNG, frame clock, run lock, save serialisation | [Runtime](runtime.md#scripts) |
| Quests | `StartQuest`, `StopQuest`, `SetStage`, `GetStage`, `GetStageDone`, `GetQuestRunning`, `GetQuestVariable`, `CompleteQuest`, `ResetQuest`, `SetQuestDelay`, objectives; quest `GameMode`; stage result scripts | Quest state machine, stage-item table with conditions, objective table, journal state, quest delay clock | [Quests, dialogue and conditions](quests-dialogue.md) |
| Dialogue | `Say`, `SayTo`, `StartConversation`, `AddTopic`, `GetTalkedToPC`, `GetTalkedToPCParam`, `SetTalkingActivatorActor`, `GetDialogueEmotion`, `ShowDialogSubtitles`, `StartRadioConversation`; `SayToDone` | Topic and info selection, INFO condition evaluation, begin/end result scripts, speech challenge, voice and subtitle playback, conversation camera | [Quests, dialogue and conditions](quests-dialogue.md) |
| AI and packages | `EvaluatePackage`, `AddScriptPackage`, `RemoveScriptPackage`, `GetCurrentAIPackage`, `IsCurrentPackage`, `SetPackDuration`, `GetActorsInHigh`; `OnPackageStart`, `OnPackageDone`, `OnPackageChange`; `PACK` begin/end/change scripts | Package selection and stack, process-list tier membership, package event dispatch, schedule clock | [AI and navmesh](ai-navmesh.md#package-records-and-the-package-stack) |
| Detection and combat | `GetDetected`, `GetDetectionLevel`, `CreateDetectionEvent`, `StartCombat`, `StopCombat`, `KillActor`, `ResurrectActor`, `DamageObject`, `SetAlert`, `UseWeapon`, `FireWeapon`, VATS functions; `OnHit`, `OnHitWith`, `OnDeath`, `OnMurder`, `OnCombatEnd`, `OnStartCombat` | Detection state, combat manager, damage pipeline, death and ragdoll, VATS, hit events | [AI and navmesh](ai-navmesh.md#detection-alert-and-social-behaviour) |
| Actors and animation | Actor-value functions, `PlayGroup`, `LoopGroup`, `PlayIdle`, `IsAnimPlaying`, furniture and sitting functions; `OnLoad`, `OnDeath` | Actor-value owner, animation graph, furniture markers, skeleton and ragdoll | [Actors and animation](actors-animation.md) |
| Inventory and equipment | `AddItem`, `RemoveItem`, `GetItemCount`, `EquipItem`, `UnequipItem`, `GetEquipped`, `Drop`, `RemoveAllItems`; `OnAdd`, `OnEquip`, `OnUnequip`, `OnDrop`, `OnSell` | Inventory changes, equipment slots, container menus, item health, ownership | [Actors and animation](actors-animation.md) |
| Magic and effects | `AddSpell`, `RemoveSpell`, `Cast`, `Dispel`, `HasMagicEffect`, `CastImmediateOnSelf`; `ScriptEffectStart`, `ScriptEffectUpdate`, `ScriptEffectFinish` | Magic target and caster, active-effect list, effect locals, shader visuals | [Rendering and effects](rendering.md) |
| UI and input | `ShowMessage`, `ShowWarning`, `Show*Menu`, `EnablePlayerControls`, `DisablePlayerControls`, `GetMapMarkerVisible`, `AddNote`, `ShowQuestLog`; `MenuMode` | Menu stack, message queue, HUD, input gating, map and journal | [Runtime](runtime.md#menu-pause-gates) |
| World and streaming | `Enable`, `Disable`, `GetDisabled`, `MoveTo`, `SetPos`, `SetAngle`, `PlaceAtMe`, `MarkForDelete`, `SetWeather`, `ForceWeather`, `ResetInterior`, `SetOwnership`; `OnReset`, `OnOpen`, `OnClose`, `OnTrigger*`, `OnGrab`, `OnRelease`, `OnDestructionStageChange` | Reference enable state, transform, persistent-reference table, cell streaming, weather and time, ownership, trigger volumes | [World and streaming](world.md) |
| Audio | `PlaySound`, `PlaySound3D`, `StreamMusic`, `PlayMusic`, `PipboyRadio`, `FadeSFX` | 2D/3D sound, music director, radio, voice | No audio parity page yet; volume and INI settings are in [Settings and localisation](settings-localisation.md). |
| Save and load | `Autosave`, `ForceSave`, `GetDLCCount`, `IsDLCInstalled`; script-local persistence | Save writer, reference change records, quest state, script locals, effect locals | [Runtime](runtime.md) and [Acceptance](acceptance.md) |

FNV adds script clusters that each need a new hook beyond the base range:

| Cluster | Commands | Hook |
| --- | --- | --- |
| Reputation | `SetReputation`, `AddReputation`, `RemoveReputation`, `AddReputationExact`, `RemoveReputationExact`, `GetReputation`, `GetReputationPct`, `GetReputationThreshold` | Reputation manager and faction relation table |
| Challenges and casino | `ChallengeLocked`, `GetChallengeCompleted`, `UnlockChallenge`, `RemoveRecurringFromChallenge`, `GetCasinoWinningsLevel`, `SetCasinoWinningsLevel`, `SetCasinoCheatLevel`, `GetCasinoWinningStage` | Challenge tracker and casino minigame state |
| Hardcore | `IsHardcore`, `SetHardcore`, `IsAlwaysHardcore`, `DisableHardcoreTracking` | Hardcore mode and needs tracking |
| Extra menus | `ShowTraitMenu`, `ShowTraitSelectMenu`, `ShowRecipeMenu`, `ShowCaravanMenu`, slot machine, blackjack and roulette menus, `ShowBarberMenu`, `ShowPlasticSurgeonMenu` | New menu classes and their data |
| Weapon health and mods | `GetWeaponHealthPerc`, `SetWeaponHealthPerc`, `ModWeaponHealthPerc`, `EnableWeaponMod` | Weapon condition and mod slots |
| Screen splatter | `TriggerScreenSplatter`, `ClearScreenSplatter`, `SetScreenSplatterTexture`, `SetScreenSplatterFade` | Screen-space splatter renderer |
| DLC and loading | `GetDLCCount`, `IsDLCInstalled`, `EnableLoadingMenu`, `IsLoadingMenuEnabled` | DLC enumeration and loading-menu gate |
| Quest control | `ResetQuest`, `SetQuestDelay`, `ForceActiveQuest`, `GetQuestCompleted`, `AutoDisplayObjectives`, `ShowQuestStages`, `KillQuestUpdates` | Quest state extensions |

## Command inventory

The tables below are the coverage matrix. Each row is one table slot. `Ref` means the command requires a reference as `this`. `Cond` is the CTDA function index, or blank when the function is not a condition. Opcodes are table slots, not a promise that every slot is used by shipped content. Slots through `0x11D8` are the 473-slot base range; slots above it are the 153 FNV additions.

`[documented: community FNV function/event dump; fopdoc, CTDA — Function Indices]`

### Script VM, state and maths

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x100C` | `GetSecondsPassed` |  |  | 12 |
| `0x101F` | `GetButtonPressed` |  |  |  |
| `0x1024` | `MenuMode` |  | Integer | 36 |
| `0x1035` | `GetScriptVariable` |  | ObjectReferenceID, Variable Name | 53 |
| `0x104A` | `GetGlobalValue` |  | Global | 74 |
| `0x104D` | `GetRandomPercent` |  |  | 77 |
| `0x1069` | `IsActionRef` | yes | ObjectReferenceID |  |
| `0x10BA` | `ScriptEffectElapsedSeconds` |  |  |  |
| `0x10CD` | `GetActionRef (getAR)` | yes |  |  |
| `0x10CE` | `GetSelf (this)` | yes |  |  |
| `0x10CF` | `GetContainer` | yes |  |  |
| `0x10E7` | `SetInChargen` |  | Integer |  |
| `0x1135` | `IsXBox` |  |  | 309 |
| `0x11E1` | `GetPlayerName` |  |  |  |
| `0x120B` | `IsPS3` |  |  | 523 |
| `0x120C` | `IsWin32` |  |  | 524 |
| `0x121C` | `Sin` |  | Float, Int |  |
| `0x121D` | `Cos` |  | Float, Int |  |
| `0x121E` | `Tan` |  | Float, Int |  |
| `0x121F` | `Sqrt` |  | Float |  |
| `0x1220` | `Log` |  | Float, Float |  |
| `0x1221` | `Abs` |  | Float |  |

### Actors, values and body

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x1003` | `SetEssential` |  | Actor Base, Integer |  |
| `0x100E` | `GetActorValue (GetAV)` | yes | Actor Value | 14 |
| `0x100F` | `SetActorValue (SetAV)` | yes | Actor Value, Amount |  |
| `0x1010` | `ModActorValue (ModAV)` | yes | Actor Value, Amount |  |
| `0x1018` | `GetScale` | yes |  | 24 |
| `0x1027` | `GetDisease` | yes |  | 39 |
| `0x1028` | `GetVampire` | yes |  | 40 |
| `0x1029` | `GetClothingValue` | yes |  | 41 |
| `0x102D` | `GetDetected` | yes | Actor | 45 |
| `0x102E` | `GetDead` | yes |  | 46 |
| `0x1031` | `GetSleeping` | yes |  | 49 |
| `0x1050` | `GetLevel` | yes |  | 80 |
| `0x1051` | `GetArmorRating` | yes |  | 81 |
| `0x1054` | `GetDeadCount` |  | Actor Base | 84 |
| `0x106A` | `IsFacingUp` | yes |  | 106 |
| `0x106B` | `GetKnockedState` | yes |  | 107 |
| `0x106C` | `GetWeaponAnimType` | yes |  | 108 |
| `0x106D` | `IsWeaponSkillType` | yes | Actor Value | 109 |
| `0x107F` | `HasBeenEaten` | yes |  | 127 |
| `0x1080` | `GetFatiguePercentage (GetFatigue)` | yes |  | 128 |
| `0x108E` | `GetWalkSpeed (GetWalk)` | yes |  | 142 |
| `0x108F` | `GetCurrentAIProcedure` | yes |  | 143 |
| `0x10A4` | `SetSize (CSize)` | yes | Float |  |
| `0x10B9` | `IsSwimming` | yes |  | 185 |
| `0x10E2` | `GetSandman` | yes |  | 226 |
| `0x10E3` | `GetCannibal` | yes |  | 227 |
| `0x10EC` | `SetGhost` | yes | Integer |  |
| `0x10ED` | `GetIsGhost` | yes |  | 237 |
| `0x10F1` | `SetUnconscious` |  | Integer |  |
| `0x10F2` | `GetUnconscious` | yes |  | 242 |
| `0x10F3` | `SetRestrained` |  | Integer |  |
| `0x10F4` | `GetRestrained` | yes |  | 244 |
| `0x110E` | `ForceActorValue (ForceAV)` | yes | Actor Value, Amount |  |
| `0x1112` | `GetArmorRatingUpperBody` | yes |  | 274 |
| `0x1115` | `GetBaseActorValue (GetBaseAV)` | yes | Actor Value | 277 |
| `0x111C` | `SetActorFullName` | yes | Message |  |
| `0x111D` | `IsLeftUp` | yes |  | 285 |
| `0x111E` | `IsSneaking` | yes |  | 286 |
| `0x111F` | `IsRunning` | yes |  | 287 |
| `0x1120` | `GetFriendHit` | yes |  | 288 |
| `0x1130` | `IsWaterObject` | yes |  | 304 |
| `0x1132` | `IsActorUsingATorch` | yes |  | 306 |
| `0x1133` | `SetLevel` | yes | Integer, Integer, Integer, Integer |  |
| `0x1134` | `ResetFallDamageTimer` | yes |  |  |
| `0x1139` | `IsActorEvil` | yes |  | 313 |
| `0x113A` | `IsActorAVictim` | yes |  | 314 |
| `0x113C` | `SetScale` | yes | Float |  |
| `0x113D` | `ModScale` | yes | Float |  |
| `0x113E` | `GetIdleDoneOnce` |  |  | 318 |
| `0x1140` | `GetNoRumors` | yes |  | 320 |
| `0x1141` | `SetNoRumors` | yes | Integer |  |
| `0x1147` | `IsRidingHorse` | yes |  | 327 |
| `0x114C` | `IsInDangerousWater` | yes |  | 332 |
| `0x114F` | `DuplicateNPCStats` | yes | Actor |  |
| `0x1150` | `ResetHealth` | yes |  |  |
| `0x1151` | `SetIgnoreFriendlyHits (sifh)` | yes | Integer |  |
| `0x1152` | `GetIgnoreFriendlyHits (gifh)` | yes |  | 338 |
| `0x1153` | `IsPlayersLastRiddenHorse` | yes |  | 339 |
| `0x1156` | `SetRigidBodyMass` |  | Float |  |
| `0x1161` | `IsActor` | yes |  | 353 |
| `0x1162` | `IsEssential` | yes |  | 354 |
| `0x1169` | `GetTimeDead` | yes |  | 361 |
| `0x116A` | `GetPlayerHasLastRiddenHorse` |  |  | 362 |
| `0x116D` | `IsChild` | yes |  | 365 |
| `0x1172` | `IsTalkingActivatorActor` | yes | Actor | 370 |
| `0x1181` | `DamageActorValue (DamageAV)` | yes | Actor Value, Amount |  |
| `0x1182` | `RestoreActorValue (RestoreAV)` | yes | Actor Value, Amount |  |
| `0x1187` | `GetHitLocation` | yes |  | 391 |
| `0x118D` | `GetCauseofDeath` | yes |  | 397 |
| `0x118E` | `IsLimbGone` | yes | Integer | 398 |
| `0x1193` | `HasFriendDisposition` | yes |  | 403 |
| `0x1195` | `FriendDispositionBoost` | yes |  |  |
| `0x11AF` | `GetHealthPercentage` | yes |  | 431 |
| `0x11DA` | `GetIsAlignment` | yes | Alignment | 474 |
| `0x11DF` | `MatchFaceGeometry` | yes | Actor, Value |  |
| `0x11E4` | `AgeRace` | yes | Integer |  |
| `0x11E5` | `MatchRace` | yes | Actor |  |
| `0x11E6` | `SetPCYoung` |  | Integer |  |
| `0x11E7` | `SexChange` |  | Sex, Integer |  |
| `0x11E9` | `GetConcussed` | yes |  | 489 |
| `0x11EF` | `GetPermanentActorValue (GetPermAV)` | yes | Actor Value | 495 |
| `0x11F0` | `GetKillingBlowLimb` | yes |  | 496 |
| `0x11F7` | `GetRadiationLevel` | yes |  | 503 |
| `0x11FE` | `GetLastHitCritical` | yes |  | 510 |
| `0x1202` | `SetPCToddler` |  | Integer |  |
| `0x1211` | `AttachAshPile` | yes | Integer |  |
| `0x1226` | `IsGoreDisabled` |  |  | 550 |
| `0x1229` | `SetPCCanUsePowerArmor` |  | Integer |  |
| `0x124A` | `IsHardcore` | yes |  | 586 |
| `0x124B` | `SetHardcore` | yes | Integer |  |
| `0x1259` | `GetForceHitReaction` |  |  | 601 |
| `0x126B` | `IsAlwaysHardcore (behemoth)` | yes |  | 619 |

### Inventory and equipment

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x1002` | `AddItem` | yes | ObjectID, Count, Flag |  |
| `0x1025` | `PlaceAtMe` | yes | ObjectID, Count, Distance, Direction |  |
| `0x102F` | `GetItemCount` | yes | ObjectID | 47 |
| `0x1030` | `GetGold` | yes |  | 48 |
| `0x1052` | `RemoveItem` | yes | ObjectID, Count, Flag |  |
| `0x1057` | `Drop` | yes | ObjectID, Count |  |
| `0x1065` | `IsWeaponOut` | yes |  | 101 |
| `0x1066` | `IsTorchOut` | yes |  | 102 |
| `0x1067` | `IsShieldOut` | yes |  | 103 |
| `0x10A5` | `RemoveMe` | yes | Container |  |
| `0x10A6` | `DropMe` | yes |  |  |
| `0x10AD` | `RemoveAllItems` | yes | Container, Ownership Added, No Message Flag |  |
| `0x10B6` | `GetEquipped` | yes | ObjectID | 182 |
| `0x10EE` | `EquipItem (EquipObject)` | yes | ObjectID, Flag, MessageFlag |  |
| `0x10EF` | `UnequipItem (UnEquipObject)` | yes | ObjectID, Flag, MessageFlag |  |
| `0x1102` | `GetUsedItemLevel` |  |  | 258 |
| `0x1103` | `GetUsedItemActivate` |  |  | 259 |
| `0x1106` | `ModBarterGold` | yes | Integer |  |
| `0x1107` | `SetBarterGold` | yes | Integer |  |
| `0x1108` | `GetBarterGold` | yes |  | 264 |
| `0x114B` | `DuplicateAllItems` | yes | Container, Ownership Added |  |
| `0x1155` | `SetItemValue` | yes | Integer |  |
| `0x118F` | `IsWeaponInList` | yes | Form List | 399 |
| `0x11B7` | `SetMerchantContainer` | yes | ObjectReferenceID |  |
| `0x11B8` | `RemoveMerchantContainer` | yes |  |  |
| `0x11BC` | `AddItemHealthPercent` | yes | ObjectID, Count, Health Percent, Flag |  |
| `0x11BD` | `PlaceAtMeHealthPercent` | yes | ObjectID, Health Percent, Count, Distance, Direction |  |
| `0x11C5` | `SetPlayerTeammate` | yes | Integer |  |
| `0x11C6` | `GetPlayerTeammate` | yes |  | 454 |
| `0x11C8` | `OpenTeammateContainer` | yes | Integer |  |
| `0x11D1` | `PlaceLeveledActorAtMe` |  | ObjectID, LevelModifier, ForcedZone |  |
| `0x11ED` | `ResetInventory` | yes |  |  |
| `0x11F4` | `GetWeaponHealthPerc` | yes |  | 500 |
| `0x11F5` | `SetWeaponHealthPerc` | yes | Float |  |
| `0x11F6` | `ModWeaponHealthPerc` | yes | Float |  |
| `0x1228` | `SetMinimalUse` | yes | Integer |  |
| `0x1249` | `RemoveAllTypedItems` | yes | Container, Ownership Added, No Message Flag, Type, Holdout List |  |
| `0x125B` | `AddCardToPlayer (addcard)` | yes |  |  |

### Animation, idle and movement

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x1013` | `PlayGroup` | yes | Animation Group, Flags |  |
| `0x1014` | `LoopGroup` | yes | Animation Group, Integer, Flags |  |
| `0x1015` | `SkipAnim` | yes |  |  |
| `0x1064` | `PickIdle` | yes |  |  |
| `0x1070` | `IsIdlePlaying` | yes |  | 112 |
| `0x10D0` | `GetForceRun` | yes |  |  |
| `0x10D1` | `SetForceRun` | yes | Integer |  |
| `0x10D2` | `GetForceSneak` | yes |  |  |
| `0x10D3` | `SetForceSneak` | yes | Integer |  |
| `0x10DB` | `GetAnimAction` | yes |  | 219 |
| `0x1128` | `IsAnimPlaying` | yes | Animation Group |  |
| `0x1146` | `Reset3DState` |  |  |  |
| `0x1190` | `PlayIdle` | yes | String |  |
| `0x11C3` | `IsLastIdlePlayed` | yes | Idle Form | 451 |

### Combat and damage

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x1016` | `StartCombat` | yes | Actor |  |
| `0x1017` | `StopCombat` | yes |  |  |
| `0x103F` | `GetAttacked` | yes |  | 63 |
| `0x1042` | `GetShouldAttack` | yes | Actor | 66 |
| `0x105F` | `SendAssaultAlarm` |  | Actor, Faction |  |
| `0x1076` | `GetActorAggroRadiusViolated` | yes |  | 118 |
| `0x1078` | `SetEnemy` |  | Faction, Faction, Value, Value |  |
| `0x1079` | `SetAlly` |  | Faction, Faction, Value, Value |  |
| `0x107C` | `StartMisterSandMan` | yes | Actor |  |
| `0x107E` | `StartCannibal` | yes | Actor |  |
| `0x108B` | `KillActor (kill)` | yes | Actor, Integer, Integer |  |
| `0x108C` | `ResurrectActor (resurrect)` | yes | Integer |  |
| `0x10B1` | `SetCombatStyle (setcs)` | yes | Combat Style |  |
| `0x10DF` | `IsSpellTarget` | yes | Magic Item | 223 |
| `0x10E0` | `GetVATSMode` |  |  | 224 |
| `0x10E8` | `GetCombatTarget` | yes |  |  |
| `0x10E9` | `GetPackageTarget` | yes |  |  |
| `0x10EB` | `GetVatsTargetHeight` |  |  | 235 |
| `0x10F5` | `ForceFlee (Flee)` | yes | Cell, ObjectReferenceID |  |
| `0x1101` | `StopCombatAlarmOnActor (SCAOnActor)` | yes |  |  |
| `0x1105` | `ForceTakeCover (TakeCover)` | yes | Actor, Value |  |
| `0x1121` | `IsInCombat` | yes |  | 289 |
| `0x113F` | `KillAllActors (killall)` |  | Actor |  |
| `0x115C` | `SendTrespassAlarm` | yes | Actor |  |
| `0x116C` | `DamageObject (do)` | yes | Float |  |
| `0x116F` | `GetLastPlayerAction` |  |  | 367 |
| `0x1170` | `IsPlayerActionActive` |  | Integer | 368 |
| `0x118A` | `PushActorAway` | yes | ObjectReferenceID, Integer |  |
| `0x1198` | `GetVATSValue` |  | Integer, Integer | 408 |
| `0x1199` | `IsKiller` | yes | Actor | 409 |
| `0x119A` | `IsKillerObject` | yes | Form List | 410 |
| `0x119B` | `GetFactionCombatReaction` |  | Faction, Faction | 411 |
| `0x119C` | `UseWeapon` | yes | Weapon, Location, Target, NumAttacks, CrouchToReload, HoldFire, AlwaysHit, DoNoDamage, TargetLocation |  |
| `0x11A0` | `GetGroupMemberCount` | yes |  | 416 |
| `0x11A1` | `GetGroupTargetCount` | yes |  | 417 |
| `0x11AC` | `GetPlantedExplosive` | yes |  | 428 |
| `0x11DE` | `GetThreatRatio` | yes | Actor | 478 |
| `0x11E2` | `FireWeapon` | yes | Weapon |  |
| `0x11EB` | `SetVATSTarget` | yes | Integer |  |
| `0x1203` | `IsCombatTarget` | yes | Actor | 515 |
| `0x1206` | `GetVATSRightAreaFree` | yes | TESObjectREFR | 518 |
| `0x1207` | `GetVATSLeftAreaFree` | yes | TESObjectREFR | 519 |
| `0x1208` | `GetVATSBackAreaFree` | yes | TESObjectREFR | 520 |
| `0x1209` | `GetVATSFrontAreaFree` | yes | TESObjectREFR | 521 |
| `0x120D` | `GetVATSRightTargetVisible` | yes | TESObjectREFR | 525 |
| `0x120E` | `GetVATSLeftTargetVisible` | yes | TESObjectREFR | 526 |
| `0x120F` | `GetVATSBackTargetVisible` | yes | TESObjectREFR | 527 |
| `0x1210` | `GetVATSFrontTargetVisible` | yes | TESObjectREFR | 528 |
| `0x1212` | `SetCriticalStage` | yes | CriticalStage |  |
| `0x1213` | `IsInCriticalStage` | yes | CriticalStage | 531 |
| `0x122F` | `DisableAllMines` |  |  |  |
| `0x124D` | `DetonatePlacedExplosives (dpe)` | yes |  |  |
| `0x124E` | `GetOwnerLastTarget (golt)` | yes |  |  |

### AI, detection and packages

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x103D` | `GetAlarmed` | yes |  | 61 |
| `0x105A` | `SetAlert` | yes | Integer |  |
| `0x105B` | `GetIsAlerted` | yes |  | 91 |
| `0x105C` | `Look` | yes | ObjectReferenceID, Integer |  |
| `0x105D` | `StopLook` | yes |  |  |
| `0x105E` | `EvaluatePackage (evp)` | yes |  |  |
| `0x1068` | `CreateDetectionEvent` | yes | TESObjectREFR, Integer , Integer |  |
| `0x106E` | `GetCurrentAIPackage` | yes |  | 110 |
| `0x106F` | `IsWaiting` | yes |  | 111 |
| `0x1096` | `IsContinuingPackagePCNear` | yes |  | 150 |
| `0x1097` | `AddScriptPackage` | yes | Package |  |
| `0x1098` | `RemoveScriptPackage` | yes |  |  |
| `0x109F` | `GetSitting` | yes |  | 159 |
| `0x10A0` | `GetFurnitureMarkerID` | yes |  | 160 |
| `0x10A1` | `GetIsCurrentPackage` | yes | Package | 161 |
| `0x10A2` | `IsCurrentFurnitureRef` | yes | ObjectReferenceID | 162 |
| `0x10A3` | `IsCurrentFurnitureObj` | yes | Furniture | 163 |
| `0x10B4` | `GetDetectionLevel` | yes | Actor | 180 |
| `0x10B5` | `IsActorDetected` | yes |  |  |
| `0x10B7` | `Wait` | yes | Package |  |
| `0x10B8` | `StopWaiting` | yes | Package |  |
| `0x1122` | `SetPackDuration (SPDur)` | yes | Float |  |
| `0x112A` | `EnableLinkedPathPoints` | yes |  |  |
| `0x112B` | `DisableLinkedPathPoints` | yes |  |  |
| `0x112E` | `ToggleActorsAI` | yes |  |  |
| `0x112F` | `IsActorsAIOff` | yes |  |  |
| `0x1159` | `SetAllReachable` |  | Integer |  |
| `0x115A` | `SetAllVisible` |  | Integer |  |
| `0x115B` | `SetNoAvoidance` |  | Integer |  |
| `0x115D` | `SetSceneIsComplex` |  | Integer |  |
| `0x118B` | `SetActorsAI` | yes | Integer |  |
| `0x11A9` | `DisableAllActors (DisAA)` | yes |  |  |
| `0x11BF` | `DisableNavMesh` |  | String |  |
| `0x11C0` | `EnableNavMesh` |  | String |  |
| `0x11C7` | `GetPlayerTeammateCount` |  |  | 455 |
| `0x11FA` | `ResetAI` | yes |  |  |
| `0x122D` | `GetActorsInHigh` |  |  | 557 |

### Quests and objectives

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x1036` | `StartQuest` |  | Quest |  |
| `0x1037` | `StopQuest` |  | Quest |  |
| `0x1038` | `GetQuestRunning (GetQR)` |  | Quest | 56 |
| `0x1039` | `SetStage` |  | Quest, Stage |  |
| `0x103A` | `GetStage` |  | Quest | 58 |
| `0x103B` | `GetStageDone` |  | Quest, Stage | 59 |
| `0x104F` | `GetQuestVariable` |  | Quest, Variable Name | 79 |
| `0x1071` | `CompleteQuest` |  | Quest |  |
| `0x110D` | `SetQuestObject` |  | Object, Integer |  |
| `0x11A2` | `SetObjectiveCompleted` |  | Quest, ObjectiveIndex, State |  |
| `0x11A3` | `SetObjectiveDisplayed` |  | Quest, ObjectiveIndex, State |  |
| `0x11A4` | `GetObjectiveCompleted` |  | Quest, ObjectiveIndex | 420 |
| `0x11A5` | `GetObjectiveDisplayed` |  | Quest, ObjectiveIndex | 421 |
| `0x11AD` | `CompleteAllObjectives` |  | Quest |  |
| `0x11DB` | `ResetQuest` |  | Quest |  |
| `0x11DC` | `SetQuestDelay` |  | Quest, Float |  |
| `0x11DD` | `ForceActiveQuest` |  | Quest |  |
| `0x1222` | `GetQuestCompleted (GetQC)` |  | Quest | 546 |
| `0x1225` | `AutoDisplayObjectives` |  | Integer |  |
| `0x122A` | `ShowQuestStages (SQS)` |  | Quest |  |
| `0x1231` | `KillQuestUpdates (KQU)` |  |  |  |

### Dialogue and conversation

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x1032` | `GetTalkedToPC` | yes |  | 50 |
| `0x1033` | `Say` | yes | Topic, Integer, Actor Base, Integer, Integer |  |
| `0x1034` | `SayTo` | yes | Actor, Topic, Integer, Integer |  |
| `0x104C` | `GetDisposition` | yes | Actor | 76 |
| `0x1053` | `ModDisposition` | yes | Actor, Value |  |
| `0x1056` | `StartConversation` | yes | TESObjectREFR, Topic, TESObjectREFR, TESObjectREFR, Integer, Integer |  |
| `0x1058` | `AddTopic` |  | Topic |  |
| `0x108D` | `IsTalking` | yes |  | 141 |
| `0x10AC` | `GetTalkedToPCParam` |  | Actor | 172 |
| `0x10E1` | `GetPersuasionNumber` |  |  | 225 |
| `0x10FF` | `GetOffersServicesNow` | yes |  | 255 |
| `0x113B` | `GetTotalPersuasionNumber` |  |  | 315 |
| `0x1164` | `ShowDialogSubtitles` |  | Integer |  |
| `0x1171` | `SetTalkingActivatorActor` | yes | Actor |  |
| `0x1184` | `SetDisposition (SetDisp)` | yes | Actor, Value |  |
| `0x11AE` | `IsActorTalkingThroughActivator` | yes |  | 430 |
| `0x11B3` | `GetDialogueEmotion` | yes |  | 435 |
| `0x11B4` | `GetDialogueEmotionValue` | yes |  | 436 |
| `0x11D4` | `GetBroadcastState` | yes |  |  |
| `0x11D5` | `SetBroadcastState` | yes | Integer |  |
| `0x11D6` | `StartRadioConversation` | yes | Topic |  |
| `0x1248` | `SetSecuritronExpression (setsecexp)` |  | ObjectReferenceID, String, String |  |

### Factions, crime, ownership and reputation

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x102A` | `SameFaction` | yes | Actor | 42 |
| `0x102B` | `SameRace` | yes | Actor | 43 |
| `0x102C` | `SameSex` | yes | Actor | 44 |
| `0x103C` | `GetFactionRankDifference` | yes | Faction, Actor | 60 |
| `0x1047` | `GetInFaction` | yes | Faction | 71 |
| `0x1049` | `GetFactionRank` | yes | Faction | 73 |
| `0x1074` | `GetMinorCrimeCount` | yes |  | 116 |
| `0x1075` | `GetMajorCrimeCount` | yes |  | 117 |
| `0x1077` | `GetCrimeKnown` | yes | Crime Type, Criminal, Victim |  |
| `0x107A` | `GetCrime` | yes | Actor, Crime Type | 122 |
| `0x107B` | `IsGreetingPlayer` | yes |  | 123 |
| `0x107D` | `IsGuard` | yes |  | 125 |
| `0x1081` | `GetPCIsClass` |  | Class | 129 |
| `0x1082` | `GetPCIsRace` |  | Race | 130 |
| `0x1083` | `GetPCIsSex` |  | Sex | 131 |
| `0x1084` | `GetPCInFaction` |  | Faction | 132 |
| `0x1085` | `SameFactionAsPC` | yes |  | 133 |
| `0x1086` | `SameRaceAsPC` | yes |  | 134 |
| `0x1087` | `SameSexAsPC` | yes |  | 135 |
| `0x1089` | `SetFactionRank` | yes | Faction, Value |  |
| `0x108A` | `ModFactionRank` | yes | Faction, Value |  |
| `0x1090` | `GetTrespassWarningLevel` | yes |  | 144 |
| `0x1091` | `IsTrespassing` | yes |  | 145 |
| `0x1092` | `IsInMyOwnedCell` | yes |  | 146 |
| `0x10A7` | `GetFactionReaction` |  | Faction, Faction |  |
| `0x10A8` | `SetFactionReaction` |  | Faction, Faction, Value |  |
| `0x10A9` | `ModFactionReaction` |  | Faction, Faction, Value |  |
| `0x10AB` | `IgnoreCrime` | yes | Integer |  |
| `0x10B0` | `IsPCAMurderer` |  |  | 176 |
| `0x10BE` | `GetAmountSoldStolen` |  |  | 190 |
| `0x10BF` | `ModAmountSoldStolen` |  | Integer |  |
| `0x10C0` | `GetIgnoreCrime` |  |  | 192 |
| `0x10C1` | `GetPCExpelled` |  | Faction | 193 |
| `0x10C2` | `SetPCExpelled` |  | Faction, Value |  |
| `0x10C3` | `GetPCFactionMurder` |  | Faction | 195 |
| `0x10C4` | `SetPCFactionMurder` |  | Faction, Value |  |
| `0x10C5` | `GetPCEnemyofFaction` |  | Faction | 197 |
| `0x10C6` | `SetPCEnemyofFaction` |  | Faction, Value |  |
| `0x10C7` | `GetPCFactionAttack` |  | Faction | 199 |
| `0x10C8` | `SetPCFactionAttack` |  | Faction, Value |  |
| `0x1116` | `IsOwner` | yes | Owner | 278 |
| `0x1117` | `SetOwnership` | yes | Owner |  |
| `0x1118` | `IsCellOwner` | yes | Cell, Owner | 280 |
| `0x1119` | `SetCellOwnership` |  | Cell, Owner |  |
| `0x111A` | `IsHorseStolen` | yes |  | 282 |
| `0x117F` | `AddToFaction (Addfac)` | yes | Faction, Value |  |
| `0x1180` | `RemoveFromFaction (Removefac)` | yes | Faction |  |
| `0x118C` | `ClearOwnership` | yes |  |  |
| `0x11C2` | `GetFactionRelation` | yes | Actor | 450 |
| `0x11C9` | `ClearFactionPlayerEnemyFlag` |  | Faction |  |
| `0x11CA` | `ClearActorsFactionsPlayerEnemyFlag` | yes |  |  |
| `0x11CB` | `GetActorCrimePlayerEnemy` | yes |  | 459 |
| `0x11CC` | `GetActorFactionPlayerEnemy` | yes |  | 460 |
| `0x1214` | `RemoveFromAllFactions` | yes |  |  |
| `0x1238` | `SetReputation` |  | Reputation, Int, Float |  |
| `0x1239` | `AddReputation` |  | Reputation, Int, Int |  |
| `0x123A` | `RemoveReputation` |  | Reputation, Int, Int |  |
| `0x123B` | `AddReputationExact` |  | Reputation, Int, Float |  |
| `0x123C` | `RemoveReputationExact` |  | Reputation, Int, Float |  |
| `0x123D` | `GetReputation` |  | Reputation, Int | 573 |
| `0x123E` | `GetReputationPct` |  | Reputation, Int | 574 |
| `0x123F` | `GetReputationThreshold` |  | Reputation, Int | 575 |

### Magic, effects and screen effects

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x101C` | `AddSpell` | yes | Spell Item |  |
| `0x101D` | `RemoveSpell` | yes | Spell Item |  |
| `0x101E` | `Cast` | yes | Magic Item, ObjectReferenceID |  |
| `0x1099` | `CanHaveFlames` | yes |  | 153 |
| `0x109A` | `HasFlames` | yes |  | 154 |
| `0x109B` | `AddFlames` | yes |  |  |
| `0x109C` | `RemoveFlames` | yes |  |  |
| `0x10B3` | `SelectPlayerSpell (spspell)` |  | Spell Item |  |
| `0x10D6` | `HasMagicEffect` | yes | Magic Effect | 214 |
| `0x1123` | `PlayMagicShaderVisuals (PMS)` | yes | Effect Shader ID, Time |  |
| `0x1124` | `PlayMagicEffectVisuals (PME)` | yes | Magic Effect, Time |  |
| `0x1125` | `StopMagicShaderVisuals (SMS)` | yes | Effect Shader ID |  |
| `0x1126` | `StopMagicEffectVisuals (SME)` | yes | Magic Effect |  |
| `0x1129` | `SetActorAlpha (SAA)` | yes | Float |  |
| `0x1142` | `Dispel` | yes | Magic Item |  |
| `0x1144` | `TriggerHitShader (ths)` |  | Float |  |
| `0x1148` | `DispelAllSpells` | yes |  |  |
| `0x1154` | `SetActorRefraction (sar)` | yes | Float |  |
| `0x1163` | `PreloadMagicEffect` | yes | Magic Effect |  |
| `0x1191` | `ApplyImageSpaceModifier (imod)` |  | Imagespace Modifier ID, Float |  |
| `0x1192` | `RemoveImageSpaceModifier (rimod)` |  | Imagespace Modifier ID, Float |  |
| `0x1196` | `SetCellImageSpace` |  | Cell, ImageSpace |  |
| `0x119D` | `EvaluateSpellConditions (esc)` | yes |  |  |
| `0x119E` | `ToggleMotionBlur (tmb)` |  |  |  |
| `0x11A6` | `SetImageSpace` |  | ImageSpace |  |
| `0x11D9` | `CastImmediateOnSelf (cios)` | yes | Magic Item |  |
| `0x1205` | `TriggerScreenBlood (tsb)` |  | Integer |  |
| `0x122B` | `GetSpellUsageNum` | yes | Magic Item | 555 |
| `0x1232` | `IsImageSpaceActive` |  | Imagespace Modifier ID |  |
| `0x1240` | `TriggerScreenSplatter (tssp)` |  | Integer, Float, Float, Float |  |
| `0x1241` | `ClearScreenSplatter (cssp)` |  |  |  |
| `0x1242` | `SetScreenSplatterTexture (sspt)` |  | String, Int |  |
| `0x1243` | `SetScreenSplatterFade (sspf)` |  | Float, Int |  |

### Cells, worldspaces, weather, time and transforms

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x1001` | `GetDistance` | yes | ObjectReferenceID | 1 |
| `0x1004` | `Rotate` | yes | Axis, Speed |  |
| `0x1005` | `GetLocked` | yes |  | 5 |
| `0x1006` | `GetPos` | yes | Axis | 6 |
| `0x1007` | `SetPos` | yes | Axis, Float |  |
| `0x1008` | `GetAngle` | yes | Axis | 8 |
| `0x1009` | `SetAngle` | yes | Axis, Float |  |
| `0x100A` | `GetStartingPos` | yes | Axis | 10 |
| `0x100B` | `GetStartingAngle` | yes | Axis | 11 |
| `0x100D` | `Activate` | yes | ObjectReferenceID, Integer |  |
| `0x1011` | `SetAtStart` | yes |  |  |
| `0x1012` | `GetCurrentTime` |  |  | 18 |
| `0x1019` | `IsMoving` | yes |  | 25 |
| `0x101A` | `IsTurning` | yes |  | 26 |
| `0x101B` | `GetLineOfSight (GetLOS)` | yes | ObjectReferenceID | 27 |
| `0x1020` | `GetInSameCell` | yes | ObjectReferenceID | 32 |
| `0x1021` | `Enable` | yes | Integer |  |
| `0x1022` | `Disable` | yes | Integer |  |
| `0x1023` | `GetDisabled` | yes |  | 35 |
| `0x103E` | `IsRaining` |  |  | 62 |
| `0x1041` | `GetLockLevel` | yes |  | 65 |
| `0x1043` | `GetInCell` | yes | Cell | 67 |
| `0x104B` | `IsSnowing` |  |  | 75 |
| `0x1063` | `GetHeadingAngle` | yes | ObjectReferenceID | 99 |
| `0x1072` | `Lock` | yes | Integer, Integer |  |
| `0x1073` | `UnLock` | yes | Integer |  |
| `0x1093` | `GetWindSpeed` |  |  | 147 |
| `0x1094` | `GetCurrentWeatherPercent (getweatherpct)` |  |  | 148 |
| `0x1095` | `GetIsCurrentWeather (getweather)` |  | Weather ID | 149 |
| `0x109D` | `GetOpenState` | yes |  | 157 |
| `0x109E` | `MoveToMarker (MoveTo)` | yes | ObjectReferenceID, Float, Float, Float |  |
| `0x10AA` | `GetDayOfWeek` |  |  | 170 |
| `0x10BB` | `SetCellPublicFlag (setpublic)` |  | Cell, Flag |  |
| `0x10CB` | `GetDestroyed` | yes |  | 203 |
| `0x10CC` | `SetDestroyed` | yes | Integer |  |
| `0x10D7` | `GetDefaultOpen` | yes |  | 215 |
| `0x10D8` | `SetDefaultOpen` | yes | Integer |  |
| `0x10DD` | `SetOpenState` | yes | Integer |  |
| `0x10E6` | `GetInCellParam` |  | Cell, ObjectReferenceID | 230 |
| `0x1104` | `SetWeather (sw)` |  | Weather ID, Integer |  |
| `0x1109` | `IsTimePassing` |  |  | 265 |
| `0x110A` | `IsPleasant` |  |  | 266 |
| `0x110B` | `IsCloudy` |  |  | 267 |
| `0x110C` | `TrapUpdate` |  |  |  |
| `0x1113` | `GetParentRef` | yes |  |  |
| `0x111B` | `SetCellFullName` |  | Cell, Message |  |
| `0x1127` | `ResetInterior` |  | Cell |  |
| `0x112C` | `IsInInterior` | yes |  | 300 |
| `0x112D` | `ForceWeather (fw)` |  | Weather ID, Integer |  |
| `0x1136` | `GetInWorldspace` | yes | WorldSpace | 310 |
| `0x1158` | `ReleaseWeatherOverride (rwo)` |  |  |  |
| `0x1166` | `IsPlayerMovingIntoNewSpace` |  |  | 358 |
| `0x116B` | `GetLinkedRef` | yes |  |  |
| `0x1186` | `SetGlobalTimeMultiplier (sgtm)` |  | Float, Integer |  |
| `0x1189` | `PurgeCellBuffers (pcb)` |  |  |  |
| `0x119F` | `Exists` | yes | ObjectReferenceID | 415 |
| `0x11BA` | `EnterTrigger` | yes | ObjectReferenceID |  |
| `0x11BB` | `MarkForDelete` | yes |  |  |
| `0x11BE` | `GetInZone` | yes | EncounterZone | 446 |
| `0x11CF` | `GetPlayerGrabbedRef` |  |  |  |
| `0x11D0` | `IsPlayerGrabbedRef` |  | TESObjectREFR | 464 |
| `0x11D7` | `GetDestructionStage` | yes |  | 471 |
| `0x11D8` | `ClearDestruction` | yes |  |  |
| `0x11EA` | `SetZoneRespawns` |  | EncounterZone, Integer |  |
| `0x11F3` | `TriggerLODApocalypse` |  |  |  |
| `0x120A` | `GetIsLockBroken` | yes |  | 522 |
| `0x122E` | `HasLoaded3D` |  |  | 558 |
| `0x1230` | `SetLastExtDoorActivated` |  | ObjectReferenceID |  |
| `0x1237` | `RemapWaterType` |  | Form, Form |  |
| `0x1246` | `SetCameraFOV (FOV)` |  | Float, Float |  |
| `0x124F` | `MoveToMarkerWithFade (MoveToFade)` | yes | ObjectReferenceID, Float, Float, Float |  |
| `0x1260` | `IsPlayerInRegion` |  | Region |  |
| `0x1263` | `PlaceAtReticle` |  | ObjectID, Count, MinDistance, MaxDistance |  |
| `0x1264` | `PlayerInRegion` |  | Region | 612 |
| `0x1265` | `ObjectUnderReticle` |  | MinDistance, MaxDistance |  |
| `0x1269` | `SwapTextureOnRef (SwapTexture)` |  | ObjectReferenceID, String, String |  |

### UI, messages, menus and controls

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x1055` | `ShowMap` |  | Map Marker, Integer |  |
| `0x1059` | `ShowMessage` |  | Message |  |
| `0x1060` | `EnablePlayerControls` |  | Integer, Integer, Integer, Integer, Integer, Integer, Integer |  |
| `0x1061` | `DisablePlayerControls` |  | Integer, Integer, Integer, Integer, Integer, Integer, Integer |  |
| `0x1062` | `GetPlayerControlsDisabled` |  | Integer, Integer, Integer, Integer, Integer, Integer, Integer | 98 |
| `0x10AE` | `WakeUpPC` |  | Integer |  |
| `0x10AF` | `IsPCSleeping` |  |  | 175 |
| `0x10BC` | `GetPCSleepHours` |  |  |  |
| `0x10BD` | `SetPCSleepHours` |  | Integer |  |
| `0x10D9` | `ShowClassMenu` |  |  |  |
| `0x10DA` | `ShowRaceMenu` |  |  |  |
| `0x10DC` | `ShowNameMenu` |  |  |  |
| `0x10EA` | `ShowSpellMaking` |  |  |  |
| `0x1111` | `EnableFastTravel (EnableFast)` |  | Integer, Integer |  |
| `0x1114` | `PlayBink` |  | String, Integer, Integer, Integer, Integer |  |
| `0x1143` | `WhichServiceMenu` |  |  | 323 |
| `0x114E` | `SetShowQuestItems` |  | Integer |  |
| `0x1173` | `ShowBarterMenu (sbm)` | yes | Integer |  |
| `0x1178` | `ShowHackingMiniGame (shmg)` |  |  |  |
| `0x1179` | `ShowSurgeryMenu (ssmg)` |  |  |  |
| `0x117A` | `ShowRepairMenu (srm)` |  |  |  |
| `0x117C` | `AddNote (AN)` |  | Note |  |
| `0x117D` | `RemoveNote (RN)` |  | Note |  |
| `0x117E` | `GetHasNote (GetN)` |  | Note | 382 |
| `0x1183` | `TriggerHUDShudder (hudsh)` |  | Float, Float, Float, Float |  |
| `0x1185` | `ShowComputersInterface (sci)` |  |  |  |
| `0x1188` | `IsPC1stPerson (pc1st)` |  |  | 392 |
| `0x1197` | `ShowChargenMenu (scgm)` |  |  |  |
| `0x11B2` | `ShowChargenMenuParams (scgmp)` |  | Integer, Integer, Integer |  |
| `0x11B9` | `ShowWarning` |  | String |  |
| `0x11D3` | `ShowLockpickMenu (slpm)` |  | Integer |  |
| `0x11E3` | `ShowTutorialMenu` |  | Message |  |
| `0x11E8` | `ShowSPECIALBookMenu (ssbm)` |  |  |  |
| `0x11EC` | `GetMapMarkerVisible` | yes |  | 492 |
| `0x11EE` | `ShowSPECIALBookMenuParams (ssbmp)` |  | Integer |  |
| `0x11F1` | `ShowBarberMenu` |  |  |  |
| `0x11F2` | `ShowPlasticSurgeonMenu` |  |  |  |
| `0x11F8` | `ShowAllMapMarkers (tmm)` |  | Integer, Integer, Integer |  |
| `0x11F9` | `ShowChargenMenuModValues (scgmod)` |  | Integer, Integer, Integer |  |
| `0x11FB` | `SetRumble` |  | Float, Float, Float |  |
| `0x1200` | `SetLocationSpecificLoadScreensOnly` |  | Integer |  |
| `0x1201` | `ResetPipboyManager` |  |  |  |
| `0x1223` | `ForceTerminalBack` |  |  |  |
| `0x1244` | `ShowLoveTesterMenu (sltm)` |  |  |  |
| `0x1245` | `ShowLoveTesterMenuParams (sltmp)` |  | Integer |  |
| `0x1247` | `ShowTraitSelectMenu (stsm)` |  |  |  |
| `0x1250` | `ShowRecipeMenu (craft)` | yes | Form |  |
| `0x1251` | `ShowSlotMachineMenu (sslm)` |  |  |  |
| `0x1252` | `ShowSlotMachineMenuParams (sslmp)` |  | Casino, Min Bet, Max Bet, Max Winnings |  |
| `0x1253` | `ShowBlackJackMenu (sbjm)` |  |  |  |
| `0x1254` | `ShowBlackJackMenuParams (sbjmp)` |  | Casino, Min Bet, Max Bet, Max Winnings |  |
| `0x1255` | `ShowRouletteMenu (srm)` |  |  |  |
| `0x1256` | `ShowRouletteMenuParams (srmp)` |  | Casino, Min Bet, Max Bet, Max Winnings |  |
| `0x1257` | `IsCodeRedeemed` |  | String |  |
| `0x1258` | `RedeemCode` |  | String |  |
| `0x125A` | `ShowCaravanMenu (crvn)` | yes | Caravan Deck, AI TYPE, BET PERCENTAGE |  |
| `0x1267` | `RevokeCode` |  | String |  |
| `0x1268` | `ShowTraitMenu (traitmenu)` |  |  |  |
| `0x1270` | `EnableLoadingMenu` |  | Integer |  |
| `0x1271` | `IsLoadingMenuEnabled (LoadMenuCheck)` |  |  |  |

### Audio and music

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x1026` | `PlaySound` |  | Sound, Integer |  |
| `0x104E` | `StreamMusic` |  | String |  |
| `0x10B2` | `PlaySound3D` |  | Sound |  |
| `0x11A7` | `PipboyRadio (prad)` |  | String, ObjectReferenceID |  |
| `0x11B0` | `SetAudioMultithreading (SAM)` |  | Integer |  |
| `0x11C4` | `SetNPCRadio (snr)` |  | Integer, ObjectReferenceID |  |
| `0x11FC` | `SetNoActivationSound` |  | Sound |  |
| `0x11FD` | `ClearNoActivationSound` |  |  |  |
| `0x11FF` | `PlayMusic` |  | Music |  |
| `0x1224` | `PipBoyRadioOff` |  |  |  |
| `0x1227` | `FadeSFX (FSFX)` |  | Float |  |
| `0x122C` | `ForceRadioStationUpdate (FRSU)` |  |  |  |

### Save, load and settings

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x1100` | `GetGameSetting (GetGS)` |  | String |  |
| `0x114D` | `EssentialDeathReload` |  | String |  |
| `0x115E` | `Autosave` |  |  |  |
| `0x115F` | `StartMasterFileSeekData` |  |  |  |
| `0x1160` | `DumpMasterFileSeekData` |  |  |  |
| `0x11B5` | `ExitGame (exit)` |  |  |  |
| `0x1217` | `ForceSave` |  |  |  |
| `0x126E` | `GetDLCCount (dlccount)` |  |  |  |
| `0x126F` | `IsDLCInstalled (hasdlc)` |  | String |  |

### Perks, skills, challenges and progression

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x10D4` | `AdvancePCSkill (AdvSkill)` |  | Actor Value, Amount |  |
| `0x10D5` | `AdvancePCLevel (AdvLevel)` |  |  |  |
| `0x10F0` | `SetClass` | yes | Class |  |
| `0x110F` | `ModPCSkill (ModPCS)` |  | Actor Value, Amount |  |
| `0x1110` | `ModPCAttribute (ModPCA)` |  | Actor Value, Amount |  |
| `0x1137` | `ModPCMiscStat (ModPCMS)` |  | Miscellaneous Stat, Integer |  |
| `0x1138` | `GetPCMiscStat (GetPCMS)` |  | Miscellaneous Stat | 312 |
| `0x114A` | `AddAchievement` |  | Integer |  |
| `0x1176` | `AddPerk` | yes | Perk, Alt |  |
| `0x1177` | `RewardXP` |  | Integer |  |
| `0x11A8` | `RemovePerk` | yes | Perk, Alt |  |
| `0x11C1` | `HasPerk` | yes | Perk, Alt | 449 |
| `0x11CD` | `SetPlayerTagSkill` |  | Actor Value, Amount |  |
| `0x11CE` | `IsPlayerTagSkill` |  | Actor Value | 462 |
| `0x1204` | `RewardKarma` |  | Integer |  |
| `0x1215` | `GetXPForNextLevel` |  |  | 533 |
| `0x1218` | `SetSPECIALPoints` |  | Integer |  |
| `0x1219` | `AddSPECIALPoints` |  | Integer |  |
| `0x121A` | `SetTagSkills` |  | Integer, Integer |  |
| `0x121B` | `AddTagSkills` |  | Integer |  |
| `0x125C` | `GetCasinoWinningsLevel` |  | Casino |  |
| `0x125D` | `SetCasinoWinningsLevel` |  | Casino, Winning Level |  |
| `0x125E` | `UnlockChallenge` |  | Challenge |  |
| `0x125F` | `ChallengeLocked` |  | Challenge | 607 |
| `0x1261` | `SetCasinoCheatLevel (casinocheat)` |  | Integer |  |
| `0x1262` | `GetCasinoWinningStage` |  | Casino | 610 |
| `0x1266` | `GetChallengeCompleted` |  | Challenge | 614 |
| `0x126A` | `DisableHardcoreTracking (babby)` |  |  |  |
| `0x126C` | `RemoveRecurringFromChallenge (rrfc)` |  | Challenge |  |
| `0x126D` | `ResetXP (resetxp)` | yes |  |  |

### Form lists and form queries

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x1040` | `GetIsCreature` | yes |  | 64 |
| `0x1044` | `GetIsClass` | yes | Class | 68 |
| `0x1045` | `GetIsRace` | yes | Race | 69 |
| `0x1046` | `GetIsSex` | yes | Sex | 70 |
| `0x1048` | `GetIsID` | yes | ObjectID | 72 |
| `0x1088` | `GetIsReference` | yes | ObjectReferenceID | 136 |
| `0x10E4` | `GetIsClassDefault` |  | Class | 228 |
| `0x10E5` | `GetClassDefaultMatch` |  |  | 229 |
| `0x10F6` | `GetIsUsedItem` |  | ObjectID | 246 |
| `0x10F7` | `GetIsUsedItemType` |  | Form Type | 247 |
| `0x10FE` | `GetIsPlayableRace` | yes |  | 254 |
| `0x1174` | `IsInList` | yes | Form List | 372 |
| `0x11AA` | `GetIsFormType` | yes | String |  |
| `0x11AB` | `GetIsVoiceType` | yes | VoiceType | 427 |
| `0x11B1` | `GetIsObjectType` | yes | Form Type | 433 |
| `0x11B6` | `GetIsCreatureType` | yes | Integer | 438 |
| `0x11E0` | `GetIsUsedItemEquipType` | yes | EquipType | 480 |
| `0x1233` | `AddFormToFormList` |  | Form List, Any Form |  |
| `0x1234` | `AddNPCToLeveledList` |  | Leveled Character, NPC or Leveled Character, Level |  |
| `0x1235` | `AddCreatureToLeveledList` |  | Leveled Creature, Creature or Leveled Creature, Level |  |
| `0x1236` | `AddItemToLeveledList` |  | Leveled Item, Object ID, Level, Count, Health Percent |  |

### Script-visible debug

| Opcode | Command | Ref | Arguments | Cond |
| --- | --- | :---: | --- | ---: |
| `0x1157` | `ShowViewerStrings (svs)` | yes |  |  |
| `0x1216` | `ShowLockpickMenuDebug (slpmd)` |  | Integer |  |
| `0x124C` | `ToggleDemigodMode (TDM)` |  |  |  |

### Reserved and unused slots

| Opcode | Table entry | Note |
| --- | --- | --- |
| `0x1000` | `UnusedFunction0` | Reserved; no command behaviour. |
| `0x10C9` | `UnusedFunction21` | Reserved; no command behaviour. |
| `0x10CA` | `UnusedFunction22` | Reserved; no command behaviour. |
| `0x10DE` | `UnusedFunction26` | Reserved; no command behaviour. |
| `0x10F8` | `UnusedFunction9` | Reserved; no command behaviour. |
| `0x10F9` | `UnusedFunction10` | Reserved; no command behaviour. |
| `0x10FA` | `UnusedFunction11` | Reserved; no command behaviour. |
| `0x10FB` | `UnusedFunction12` | Reserved; no command behaviour. |
| `0x10FC` | `UnusedFunction13` | Reserved; no command behaviour. |
| `0x10FD` | `UnusedFunction14` | Reserved; no command behaviour. |
| `0x1131` | `UnusedFunction15` | Reserved; no command behaviour. |
| `0x1145` | `FunctionUnused16` | Reserved; no command behaviour. |
| `0x1149` | `UnusedFunction17` | Reserved; no command behaviour. |
| `0x1165` | `UnusedFunction27` | Reserved; no command behaviour. |
| `0x1167` | `UnusedFunction28` | Reserved; no command behaviour. |
| `0x1168` | `UnusedFunction29` | Reserved; no command behaviour. |
| `0x116E` | `UnusedFunction1` | Reserved; no command behaviour. |
| `0x1175` | `UnusedFunction18` | Reserved; no command behaviour. |
| `0x117B` | `FunctionUnused19` | Reserved; no command behaviour. |
| `0x1194` | `FunctionUnused20` | Reserved; no command behaviour. |
| `0x11D2` | `UnusedFunction` | Reserved; no command behaviour. |

### Console command slots

The console range is `0x0100`–`0x01CC`. Command groups are listed in the console section above.

| ID | Command | Ref | Arguments |
| --- | --- | :---: | --- |
| `0x100` | `Show (TST)` |  | Float |
| `0x101` | `ShowVars (SV)` | yes |  |
| `0x102` | `ShowQuestVars (SQV)` |  | Quest |
| `0x103` | `ShowQuests (SQ)` |  |  |
| `0x104` | `ToggleCombatStats (TCS)` |  |  |
| `0x105` | `ToggleSafeZone (TSZ)` |  |  |
| `0x106` | `ToggleAI (TAI)` |  | Actor |
| `0x107` | `ToggleCollisionGeometry (TCG)` |  |  |
| `0x108` | `ToggleMaterialGeometry (TMG)` |  |  |
| `0x109` | `ToggleBorders (TB)` |  |  |
| `0x10A` | `ToggleSky (TS)` |  |  |
| `0x10B` | `ToggleLeaves (TLV)` |  |  |
| `0x10C` | `ToggleWireframe (TWF)` |  |  |
| `0x10D` | `ToggleCollision (TCL)` |  |  |
| `0x10E` | `ToggleDebugText (TDT)` |  |  |
| `0x10F` | `ToggleMenus (TM)` |  |  |
| `0x110` | `TogglePrimitives (TPR)` |  |  |
| `0x111` | `ShowScenegraph (SSG)` |  |  |
| `0x112` | `ShowScenegraph (SFSG)` |  |  |
| `0x113` | `ToggleMagicStats (TMS)` |  |  |
| `0x114` | `ShowAnim (SA)` | yes |  |
| `0x115` | `Show1stPerson (S1ST)` |  |  |
| `0x116` | `Help` |  | String, Integer |
| `0x117` | `ToggleNavMesh (TNM)` |  | Integer |
| `0x118` | `TogglePathLine (TPL)` |  | String |
| `0x119` | `PickRefByID (PRID)` |  | ObjectReferenceID |
| `0x11A` | `SetLightingPasses (SLP)` |  | String |
| `0x11B` | `ToggleLODLand (TLL)` |  | String |
| `0x11C` | `SetLODObjectDistance (SLOD)` |  | Float, Float |
| `0x11D` | `SetTerminalMenuPos (STMP)` |  | Float, Float, Float, Float |
| `0x11E` | `MovePipboyKnob (MPK)` |  | Integer, Float |
| `0x11F` | `HighlightBodyPart (HBP)` | yes | Float, Float, Float, Float |
| `0x120` | `HighlightAdditionalReference (HAR)` | yes | Float, Float, Float, Float |
| `0x121` | `DeactivateAllHighlights (DAH)` | yes | Float, Float, Float, Float |
| `0x122` | `ToggleGrassUpdate (TGU)` |  |  |
| `0x123` | `CenterOnCell (COC)` |  | String |
| `0x124` | `SetGameSetting (SetGS)` |  | String, String |
| `0x125` | `SetINISetting (SetINI)` |  | String, String |
| `0x126` | `GetINISetting (GetINI)` |  | String |
| `0x127` | `CenterOnExterior (COE)` |  | Integer, Integer |
| `0x128` | `CalcPathToPoint (P2P)` | yes |  |
| `0x129` | `CalcLowPathToPoint (LP2P)` | yes | Integer, Integer, Integer |
| `0x12A` | `SetFog` |  | Integer, Integer |
| `0x12B` | `SetClipDist` |  | Float |
| `0x12C` | `ToggleShadowVolumes (TSV)` |  |  |
| `0x12D` | `SetImageSpaceGlow (SISG)` |  | Integer, Float, Float, Float |
| `0x12E` | `ToggleDetection (TDETECT)` |  |  |
| `0x12F` | `ToggleHighProcess (THIGHPROCESS)` |  |  |
| `0x130` | `ToggleLowProcess (TLOWPROCESS)` |  |  |
| `0x131` | `ToggleMiddleLowProcess (TMLOWPROCESS)` |  |  |
| `0x132` | `ToggleMiddleHighProcess (TMHIGHPROCESS)` |  |  |
| `0x133` | `ToggleAiSchedules (TAIS)` |  |  |
| `0x134` | `SpeakSound` | yes | Filename, Emotion, EmotionValue |
| `0x135` | `BetaComment (BC)` |  | String |
| `0x136` | `ToggleCellNode (TCN)` |  | Integer |
| `0x137` | `ToggleTrees (TT)` |  |  |
| `0x138` | `Verbose (VERBOSE)` |  |  |
| `0x139` | `ToggleGodMode (TGM)` |  |  |
| `0x13A` | `RefreshShaders (RS)` |  |  |
| `0x13B` | `ToggleScripts (TSCR)` |  |  |
| `0x13C` | `ToggleConversations (TCONV)` |  |  |
| `0x13D` | `ToggleFullHelp (TFH)` |  |  |
| `0x13E` | `ShowQuestLog (SQL)` |  | Integer |
| `0x13F` | `ShowFullQuestLog (SFQL)` |  | Quest |
| `0x140` | `DumpTexturePalette (DTP)` |  | String |
| `0x141` | `DumpModelMap (DMM)` |  | String |
| `0x142` | `CenterOnWorld (COW)` |  | WorldSpace, Cell X, Cell Y |
| `0x143` | `ToggleGrass (TG)` |  |  |
| `0x144` | `AddFaceAnimNote (AFAN)` | yes | String |
| `0x145` | `RefreshINI (REFINI)` |  |  |
| `0x146` | `ToggleEmotions (temo)` |  |  |
| `0x147` | `AddDecal` |  |  |
| `0x148` | `TestCode` |  | Float |
| `0x149` | `PlayerSpellBook (psb)` |  |  |
| `0x14A` | `PrintAiList (pai)` |  |  |
| `0x14B` | `ShowQuestTargets (SQT)` |  |  |
| `0x14C` | `HairTint` |  | Integer, Integer, Integer |
| `0x14D` | `SaveGame (save)` |  | String, Integer |
| `0x14E` | `LoadGame (load)` |  | String, Integer |
| `0x14F` | `TestAllCells (TAC)` |  | Integer |
| `0x150` | `RenderTestCell (rtc)` |  |  |
| `0x151` | `RenderTestHere (rth)` |  |  |
| `0x152` | `SaveWorld` |  | String |
| `0x153` | `ReloadCurrentClimate (rcc)` |  |  |
| `0x154` | `ReloadCurrentWeather (rcw)` |  |  |
| `0x155` | `TestSeenData (tsd)` |  |  |
| `0x156` | `TestLocalMap (tlm)` |  | Integer |
| `0x157` | `MoveToQuestTarget (movetoqt)` |  | Integer |
| `0x158` | `PrintNPCDialog (pdialog)` |  |  |
| `0x159` | `ShowSubtitle` |  | Integer |
| `0x15A` | `ShowRenderPasses (srp)` |  |  |
| `0x15B` | `FreezeRenderAccumulation (fra)` |  |  |
| `0x15C` | `ToggleOcclusion (tocc)` |  |  |
| `0x15D` | `OutputMemContexts (omc)` |  | String |
| `0x15E` | `OutputMemStats (oms)` |  | String |
| `0x15F` | `ToggleDetectionStats (tds)` |  | Actor |
| `0x160` | `SetTargetRefraction (str)` |  | Float |
| `0x161` | `SetTargetRefractionFire (strf)` |  | Float, Int |
| `0x162` | `ToggleRefractionDebug (trd)` |  |  |
| `0x163` | `ToggleCharControllerShape (TCCS)` |  |  |
| `0x164` | `ShowHeadTrackTarget (SHeadT)` | yes |  |
| `0x165` | `SetSkyParam (SSP)` |  | Float, Float |
| `0x166` | `SetHDRParam (SHP)` |  | Float, Float, Float, Float, Float, Float |
| `0x167` | `ShowPivot (SP)` | yes |  |
| `0x168` | `PrintHDRParam (PHP)` |  |  |
| `0x169` | `ToggleHDRDebug (THD)` |  |  |
| `0x16A` | `RevertWorld (rw)` |  |  |
| `0x16B` | `OutputArchiveProfile (oap)` |  | String |
| `0x16C` | `QuitGame (qqq)` |  |  |
| `0x16D` | `SaveIniFiles (saveini)` |  |  |
| `0x16E` | `SetDebugText (sdt)` |  | String, Integer |
| `0x16F` | `ToggleLiteBrite (tlb)` |  |  |
| `0x170` | `RunMemoryPass (rmp)` |  | Integer |
| `0x171` | `ResetMemContexts (rmc)` |  |  |
| `0x172` | `ToggleWaterSystem (TWS)` |  |  |
| `0x173` | `ToggleWaterRadius (TWR)` |  |  |
| `0x174` | `ShowWhoDetectsPlayer (SWDP)` |  |  |
| `0x175` | `ToggleCombatAI (tcai)` |  |  |
| `0x176` | `ToggleFlyCam (tfc)` |  | Integer |
| `0x177` | `ModWaterShader (mws)` |  | String, Float |
| `0x178` | `WaterShallowColor (shallow)` |  | Integer, Integer, Integer |
| `0x179` | `WaterDeepColor (deep)` |  | Integer, Integer, Integer |
| `0x17A` | `WaterReflectionColor (refl)` |  | Integer, Integer, Integer |
| `0x17B` | `BeginTrace (bt)` |  |  |
| `0x17C` | `RunCellTest (rct)` |  | Integer |
| `0x17D` | `StartAllQuests (saq)` |  |  |
| `0x17E` | `CompleteAllQuestStages (caqs)` |  |  |
| `0x17F` | `FlushNonPersistActors (Flush)` |  | Integer |
| `0x180` | `ToggleFogOfWar (TFOW)` |  |  |
| `0x181` | `OutputLocalMapPictures (OLMP)` |  |  |
| `0x182` | `SetGamma (sg)` |  | Float |
| `0x183` | `WasteMemory (wm)` |  | Float |
| `0x184` | `ClearAdaptedLight (cal)` |  |  |
| `0x185` | `ToggleCastShadows (tsh)` |  | Integer |
| `0x186` | `SetHudGlowConstants (shgc)` |  | Float, Float, Float, Float |
| `0x187` | `CloseFile` |  | String |
| `0x188` | `SetTreeMipmapBias (stmb)` |  | Float, Float |
| `0x189` | `SendSherlockDebugText (ssdt)` |  | String |
| `0x18A` | `DumpMenuPackingInfo (dpmi)` |  |  |
| `0x18B` | `DamageWeapon` | yes | Float |
| `0x18C` | `GetWeaponHealth` | yes |  |
| `0x18D` | `OutputMemStats (omsfw)` |  | String |
| `0x18E` | `PlayExplosion` |  |  |
| `0x18F` | `SetMaxAniso` |  | Float |
| `0x190` | `SetDepthOfFieldRange (sdofr)` |  | Float |
| `0x191` | `SetTargetDOF (stdof)` |  |  |
| `0x192` | `ToggleFullScreenMotionBlur (tfsmb)` |  |  |
| `0x193` | `SetMotionBlur (smb)` |  | Float |
| `0x194` | `ToggleFootIK (tfik)` |  |  |
| `0x195` | `SetVel` | yes | Axis, Float |
| `0x196` | `DebugCombatPlan (dcp)` | yes |  |
| `0x197` | `SetCombatActionCost (scc)` |  | String, Float |
| `0x198` | `ToggleCombatDebug (tcd)` |  | String |
| `0x199` | `ForceGroupStrategy (fgs)` | yes | String |
| `0x19A` | `TogglePathingInfoFunction (TPI)` |  |  |
| `0x19B` | `ShowInventory (inv)` | yes |  |
| `0x19C` | `ResetPerformanceTimers (rpt)` |  |  |
| `0x19D` | `ToggleDebugDecal (TDD)` |  | Integer |
| `0x19E` | `ToggleDecalRendering (TDR)` |  |  |
| `0x19F` | `SetImageSpaceModifiersEnable (sisme)` |  | Integer |
| `0x1A0` | `SetUFOCamSpeedMult (sucsm)` |  | Float |
| `0x1A1` | `DeleteReference (zap)` | yes |  |
| `0x1A2` | `ToggleTestLight (TTL)` |  | Float, Float |
| `0x1A3` | `PlaceLocationMarker (plm)` |  | X, Y, Z, Name, Color |
| `0x1A4` | `ClearLocationMarkers (clm)` |  |  |
| `0x1A5` | `ToggleMultiboundCheck (mbc)` |  |  |
| `0x1A6` | `ToggleGrabIK (tgik)` |  |  |
| `0x1A7` | `ToggleLookIK (tlik)` |  |  |
| `0x1A8` | `ToggleRagdollAnim (tra)` |  |  |
| `0x1A9` | `AddOcclusionPlane (AOP)` |  | Float, Float |
| `0x1AA` | `SetGlobalRadialBlur (sgrb)` |  | Float, Float, Float, Float, Float |
| `0x1AB` | `OutputTextureUseMap (OTUM)` |  | String |
| `0x1AC` | `ToggleVATSLight (TVL)` |  |  |
| `0x1AD` | `ClearScreenBlood (csb)` |  |  |
| `0x1AE` | `ScreenBloodTest (tsbTEST)` |  |  |
| `0x1AF` | `ResetDialogueFlags (rdf)` |  |  |
| `0x1B0` | `ResetAllTerminals (rat)` |  |  |
| `0x1B1` | `GetActorValueInfo (GetAVInfo)` | yes | Actor Value |
| `0x1B2` | `CloseAllMenus (cam)` |  |  |
| `0x1B3` | `ToggleBoundVisGeom (tbvg)` |  |  |
| `0x1B4` | `DebugMilesPS3 (dm3)` |  |  |
| `0x1B5` | `SetConsoleOuputFile (scof)` |  | String |
| `0x1B6` | `TestRaceSexTerimnal (trst)` |  |  |
| `0x1B7` | `IgnoreRenderPass (irp)` |  | Integer, Integer |
| `0x1B8` | `PlayVATSCameras (pvc)` |  | String |
| `0x1B9` | `SetTargetFalloff (stfo)` |  | Float, Float, Float, Float |
| `0x1BA` | `ToggleActorMover (tam)` |  |  |
| `0x1BB` | `CopySaves (CopySaves)` |  | String |
| `0x1BC` | `DrawSkeleton (das)` |  | Integer, Integer, Integer |
| `0x1BD` | `ToggleEOFImageSpace (teofis)` |  |  |
| `0x1BE` | `ForceFileCache (ffc)` |  |  |
| `0x1BF` | `DumpNiUpdates (dnu)` |  |  |
| `0x1C0` | `TestDegrade` |  | Integer |
| `0x1C1` | `ToggleDepthBias (tdb)` |  |  |
| `0x1C2` | `ToggleSPURenderBatch (tSPURB)` |  |  |
| `0x1C3` | `ToggleSPUTransformUpdate (tSPUTU)` |  |  |
| `0x1C4` | `ModifyFaceGen (mfg)` |  | String, Integer, Integer |
| `0x1C5` | `ForceRSXCrash (fRSX)` |  |  |
| `0x1C6` | `SetEmitterParticleMax` |  | Integer |
| `0x1C7` | `SetMPSParticleMax` |  | Integer |
| `0x1C8` | `SetTaskThreadSleep` |  | Integer |
| `0x1C9` | `SetTaskThreadUpdateSleep` |  | Integer |
| `0x1CA` | `EvalActorTextures (EAT)` |  |  |
| `0x1CB` | `EnableWeaponMod` | yes | Weapon, Mod Slot |
| `0x1CC` | `ToggleProjectileDebug (TP)` |  |  |

## Candidate checks before design

Each item is a question to settle against the retail oracle or a public format note before a design choice depends on it.

1. Does the retail executable's function table end its base range at `0x11D8` and begin FNV additions at `0x11D9`, as the public dump's 473 + 153 split suggests? `[hypothesis]`
2. Are command names and aliases case-insensitive, and which alias wins when two names collide? `[hypothesis]`
3. Can an authored script call the console range `0x0100`–`0x01CC`, or is that range console-only? The compiler's name search includes the console table, but execution from a script is unconfirmed. `[decomp lead: TC, ScriptCompiler_GetFunction]` `[hypothesis]`
4. Does the retail console compile each line as a script, as the decompilation reports, and what reference does it bind when no reference is selected? `[decomp lead: MC, ConsoleManager::Idle]` `[hypothesis]`
5. Does `SetDebugText` work in the released game? The function table and the Fallout Wiki list it; the GECK category page says it is disabled. `[documented: GECK, Category:SetDebugText]` `[hypothesis]`
6. Is the `CTDA` comparison operator stored in bits 5–7 of the first byte, in the second byte, or in a 16-bit field? fopdoc and the decompilation disagree. `[documented: fopdoc, CTDA]` `[decomp lead: CI, TESConditionItem::GetComparisonCondition]` `[hypothesis]`
7. What is the exact quest-delay rounding, and is the first run after `StartQuest` immediate or delayed? `[hypothesis]`
8. Does `GetSecondsPassed` reset when a quest script is restarted, and is it per script or per block? Public documentation says per script; the buffer is a decompilation lead. `[documented: GECK, GetSecondsPassed]` `[decomp lead: TS, Script::Run]`
9. Do effect locals survive a cell unload and reload? Public notes report resets; the save model is not traced. `[documented: GECK, Effect Script]` `[hypothesis]`
10. Are result fragments allowed to declare variables? The compiler's dialogue mode may accept them, while the GECK warns that they overwrite quest variables. `[documented: GECK, Category:Dialogue]` `[hypothesis]`
11. Does `&&` / `||` short-circuit in retail? The decompilation evaluates both operands in postfix. `[decomp lead: EX, CExpression::Eval]` `[hypothesis]`
12. What are the real source limits: maximum script size, maximum expression length, maximum locals and maximum references? The 512-byte expression cap is a decompilation lead. `[decomp lead: EX, CExpression::Eval]` `[hypothesis]`

## Open decisions

- **Base versus FNV range.** The 473/153 split is the cleanest explanation of the ticket count and the public dump, but it is still an inference. Confirm it before using opcode ranges as a compatibility boundary.
- **One table or two.** Conditions and script functions share an opcode index, but console slots are a separate range. The compiler appears to accept console names in authored scripts; whether the retail VM executes those opcodes from a script is unresolved.
- **Condition encoding.** The comparison-operator byte order must be settled by xEdit or the oracle before a parser is written.
- **Result fragments.** The exact compiler mode and allowed declarations for dialogue, stage, package, terminal, patrol and perk fragments are not documented as one rule.
- **Quest page link.** `quests-dialogue.md` was not present on `origin/main` when this page was written. The link resolves when that parity page lands; until then, the quest and dialogue record rules have no owning parity page.
- **Debug text.** `SetDebugText` is either a working page selector or a disabled leftover. The public sources conflict.
- **Console meta commands.** The `dof`, `usz`, `tag`, `reload`, `set trait`, `depth`, `new fonts`, `old fonts`, `iso`, `restore menus`, `use workbook` and `dump textures` surface is decompilation-only. It needs a retail check before it is treated as a parity surface.
- **Save model.** Script locals, quest delay, stage state and effect locals are save-baked, but the save format and the exact persistence boundaries are not mapped on this page.
- **Script extender boundary.** `while`/`loop`, `let`, arrays, strings, user-defined functions and event handlers are out of scope. Do not let their presence in a decompilation or a modded setup widen the base-language contract.

## Sources

Public documentation:

- fopdoc, [SCPT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SCPT.html), [Script subrecords](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/Script.html), [SCHR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/SCHR.html), [CTDA](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html), [QUST](https://tes5edit.github.io/fopdoc/FalloutNV/Records/QUST.html), [INFO](https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html), [PACK](https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html), [TERM](https://tes5edit.github.io/fopdoc/FalloutNV/Records/TERM.html), [REFR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html), [PERK](https://tes5edit.github.io/fopdoc/FalloutNV/Records/PERK.html).
- GECK Wiki, [Scripting for Beginners](https://geckwiki.com/index.php/Scripting_for_Beginners), [Begin](https://geckwiki.com/index.php/Begin), [GameMode](https://geckwiki.com/index.php/GameMode), [MenuMode](https://geckwiki.com/index.php/MenuMode), [Category:Conditions](https://geckwiki.com/index.php/Category:Conditions), [Category:Condition Functions](https://geckwiki.com/index.php/Category:Condition_Functions), [Category:Console Functions](https://geckwiki.com/index.php/Category:Console_Functions), [Console Functions](https://geckwiki.com/index.php/Console_Functions), [Quest Stages Tab](https://geckwiki.com/index.php/Quest_Stages_Tab), [Quest Data Tab](https://geckwiki.com/index.php/Quest_Data_Tab), [SetQuestDelay](https://geckwiki.com/index.php/SetQuestDelay), [SetStage](https://geckwiki.com/index.php/SetStage), [GetStage](https://geckwiki.com/index.php/GetStage), [GetSecondsPassed](https://geckwiki.com/index.php/GetSecondsPassed), [Effect Script](https://geckwiki.com/index.php/Effect_Script), [ResetQuest](https://geckwiki.com/index.php/ResetQuest), [Category:Packages](https://geckwiki.com/index.php/Category:Packages), [Category:Dialogue](https://geckwiki.com/index.php/Category:Dialogue), [OnActivate](https://geckwiki.com/index.php/OnActivate), [AddItem](https://geckwiki.com/index.php/AddItem), [OnDeath](https://geckwiki.com/index.php/OnDeath), [OnPackageDone](https://geckwiki.com/index.php/OnPackageDone), [OnPackageChange](https://geckwiki.com/index.php/OnPackageChange), [Debug Text](https://geckwiki.com/index.php/Debug_Text), [ToggleDebugText](https://geckwiki.com/index.php/ToggleDebugText), [Category:SetDebugText](https://geckwiki.com/index.php/Category:SetDebugText), [INI Settings](https://geckwiki.com/index.php/INI_Settings), [Unused INI Settings](https://geckwiki.com/index.php/Unused_INI_Settings).
- Fallout Wiki, [Console Commands (Fallout: New Vegas)](https://fallout.wiki/wiki/Console_Commands_%28Fallout:_New_Vegas%29), [Fallout.ini](https://fallout.wiki/wiki/Fallout.ini).
- UESP, [Oblivion SCPT](https://en.uesp.net/wiki/Oblivion_Mod:Mod_File_Format/SCPT), [Result scripts](https://cs.uesp.net/wiki/Result_scripts), [Magic effect scripts](https://cs.uesp.net/wiki/Magic_effect_scripts).
- Community function and event dump, [Fallout: New Vegas Commands / Functions](https://mod.gib.me/fonv/functions.html).

Decompilation leads (relative unit names only; non-authoritative):

- `fallout_shared/tesscript.cpp` — `Script::Run`, `Script::GetReferencedObject`, `Script::SetCompileData`, script local creation.
- `fallout_shared/tesscriptrunmanager.cpp` — `ScriptRunner::GetNextLine`, `ScriptRunner::EvaluateLine`, `ScriptRunManager::Run`.
- `fallout_shared/tesscriptcompiler.cpp` — compiler name lookup, opcode tables, expression output.
- `fallout_shared/expression.cpp` — infix-to-postfix conversion, operand and operator stacks.
- `fallout_shared/tesconditionitem.cpp` — condition load, function normalization, run-on selection, comparison.
- `fallout_shared/tesconditionfunctions.cpp` — condition function callbacks.
- `fallout_shared/tesscriptfunctions.cpp` — command callbacks and parameter extraction.
- `fallout/interface/menuconsole.cpp` — console input, meta commands, batch recording, per-line compilation.
- `include/Script.h`, `include/ScriptHeaderData.h`, `include/SCRIPT_OUTPUT.h`, `include/ScriptFunctionInfo.h`, `include/COMPILER_NAME.h`, `include/ExpressionOperator.h` — layouts and enums.

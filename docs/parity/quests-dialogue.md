# Quests, dialogue and conditions

Research ticket #180. A hypothesis map of the quest, dialogue, condition, challenge and achievement systems, and the base-game and official-add-on quest graph.

The local decompilation is an information aid for finding how something was done, not authority. Its codebase cleanliness and structure can be inaccurate or assumed. This page uses it only to get close to a behaviour; every lead must be confirmed against the retail oracle and public documentation. Its code, identifiers, comments, structure and assets are never copied. Nothing here is established original behaviour unless tagged `[documented]` or `[observed]`.

No retail runtime trace was made for this page. The data facts come from one read-only static pass over the shipped plugin headers and subrecords on 2026-12-09. A count proves what ships, not what the runtime does with it. Decompilation-derived ordering, constants and behaviour are `[decomp lead]` hypotheses with a named probe.

## Sources and tags

- `[documented]` — owned by GECK, fopdoc, the Fallout Wiki or a public format note.
- `[observed]` — a static data fact from the shipped plugins, or reproduced in the retail game. This page has no new oracle captures.
- `[decomp lead]` — a **hypothesis** from the local decompilation. The cited unit and entry point locate a lead. Never authority, evidence, copied code or a design requirement.
- `[hypothesis]` — unconfirmed and not tied to a decompilation lead.

Decompilation-lead shorthand used below:

| Key | Unit |
| --- | --- |
| `QST` | `fallout_shared/tesquest.cpp`, `tesqueststage.cpp` |
| `TOP` | `fallout_shared/testopic.cpp` |
| `INF` | `fallout_shared/testopicinfo.cpp` |
| `CND` | `fallout_shared/tescondition.cpp`, `tesconditionitem.cpp` |
| `CHL` | `fallout_shared/teschallenge.cpp` |
| `DLG` | `fallout/interface/menus/dialogmenu.cpp` |
| `HP` | `fallout/ai/highprocess.cpp` |
| `ACT` | `fallout/ai/actor.cpp` |
| `H` | `include/TESQuest.h`, `TESQuestStageItem.h`, `BGSQuestObjective.h`, `TESTopic.h`, `TESTopicInfo.h`, `TESResponse.h`, `TESChallenge.h`, `ChallengeProgress.h` |

Record layouts live in [Formats and DLC](formats-dlc.md) and [docs/formats/](../formats/). The condition evaluator, script VM, embedded result fragments and console surface live in [Scripting, conditions and console](scripting.md). Content totals and the verification matrix live in [Content inventory](content-inventory.md). The oracle, state schema and tolerances live in [Acceptance](acceptance.md). The dialogue menu and controls live in [UI and input](ui-input.md). This page links to those homes instead of restating them.

## Answer

A Fallout: New Vegas quest is not one object. It is a `QUST` definition that owns stages, objectives, targets, conditions and a quest script, plus a runtime state that records whether the quest is running, completed or failed, which stages are done, which objectives are displayed or complete, and the quest script's locals. `[documented: fopdoc QUST; GECK Quest Data Tab]` Quests are records and conditions, not scenes: transitions are driven by scripts, result fragments, dialogue results and the condition gates those scripts read.

Dialogue has three layers. A `DIAL` topic is the menu entry or conversation branch. An `INFO` is a candidate line that carries conditions, flags, links, a prompt, a speaker and one or more responses. A response is the spoken line with its emotion, sound and speaker/listener idles. `[documented: fopdoc DIAL, INFO; GECK Category:Dialogue]` Matching is ordered and prunes candidates by quest state, conditions, say-once history, previous-topic links and repeat rules before a line is spoken.

Challenges are in-game counters with stat hooks and save state. Achievements are platform awards triggered by a script command. They are not the same system: a challenge can call the achievement command from its completion script, but most challenges do not, and an achievement has no Pip-Boy record. `[documented: fopdoc CHAL; GECK AddAchievement; Fallout Wiki, Assemble Your Crew]`

The shipped scale is large but bounded. The base game and the nine official add-on and pre-order plugins contain 642 raw `QUST` records (640 unique after two Old World Blues overrides): 513 with a display name, 129 without. Only 210 unique `QUST` records match a published player-visible quest; the public quest list has 253 rows because some unmarked activities share a record or have no `QUST`. The same plugins contain 21,560 dialogue topics, 28,933 infos and 37,447 responses, 184 challenges and 75 achievements. `[observed: static plugin scan]` Totals and per-add-on counts live in [Content inventory](content-inventory.md#headline-counts); this page adds the graph, the state split and the behaviour leads.

## Quest model

### Record and flags

`QUST` carries the editor ID, optional quest script, name, icons, general data, quest conditions, stage collection and objective collection. `[documented: fopdoc QUST]` The general data is a flag byte, a priority byte and a float quest delay. The known flags are:

| Bit | Meaning |
| --- | --- |
| `0x01` | Start Game Enabled |
| `0x04` | Allow Repeated Conversation Topics |
| `0x08` | Allow Repeated Stages |

`0x02` and `0x10` are unnamed in the public field note. `[documented: fopdoc QUST]`

A stage has a 16-bit index in the public field note, while the GECK limits editor-created stages to 0–255. Each stage has one or more stage items. Each item has a log entry, conditions, a result script, the complete/fail flags and an optional next quest. An objective has a 32-bit index, display text and zero or more targets; each target is a placed reference with its own conditions and a compass flag. `[documented: fopdoc QUST; GECK Quest Stages Tab]`

The static scan finds 361 Start Game Enabled quests, 118 with Allow Repeated Conversation Topics and 48 with Allow Repeated Stages. 481 quests use a zero delay and 161 override it. The most common overrides are 0.1 s (53), 1 s (26), 0.5 s (19), 0.01 s (14), 3 s (9), 2 s (6) and 0.001 s (5). `[observed: static plugin scan]` The very small delays are timer drivers, not story pacing; treat them as scripted timers when mapping the graph.

### Stages

`SetStage` marks the stage done, starts the quest if it is not running, and evaluates every stage item with that index. An item whose conditions pass runs its result script. An item whose complete flag is set moves the quest to the completed list; an item whose fail flag is set fails it. The stage log entry is documentation only and is never displayed in game. A completed quest can still be running until `StopQuest`. `[documented: GECK SetStage; GECK Quest Stages Tab; GECK Quest scripts]`

`GetStage` returns the highest stage ever done, not the last stage set. If stages 10, 30 and 75 are done, a later `SetStage 10` still returns 75. `GetStageDone` checks one stage. `[documented: GECK GetStage]` This is the observable form of the runtime's stage mask. The decompilation stores the highest done stage in one byte and narrows the setter to an 8-bit index. `[decomp lead: QST/SetStageDone, UpdateStageMask]` **Hypothesis.** The on-disk field is 16-bit per the public note, but the runtime mask and setter are 8-bit, so the editor's 0–255 limit may be a GECK rule rather than a format rule. A probe that calls `SetStage` with 255, 256 and -1 would settle the boundary.

The scan finds 1,423 stage entries, 205 stages flagged complete and 170 flagged fail. Only 26 conditions attach to stage entries, and those conditions are mostly quest-variable and item-count checks; platform checks appear in a handful of entries. `[observed: static plugin scan]`

Result scripts run immediately after the stage is set, and a result script may call `SetStage` again. The public note says recursive stages are allowed, at least 250 deep in a test. `[documented: GECK SetStage]` Do not defer the script to the next frame.

### Objectives and targets

An objective's text is what the Pip-Boy shows. Each objective has zero or more targets; the target list is what the compass and HUD use. `[documented: GECK Quest Objectives Tab]` The runtime objective state has four values: dormant, displayed, completed, and completed but still displayed. `[decomp lead: H/BGSQuestObjective; QST/GetTargetsAndObjectives]` **Hypothesis.** The four states are the public `GetObjectiveDisplayed` / `GetObjectiveCompleted` pair plus the "completed but kept visible" case; a probe that displays, completes and re-displays one objective should confirm the fourth state.

The scan finds 1,479 objectives and 1,958 target references. 333 objectives have no target; the rest have 1–9, with one target being the common case. Target flag `0x01` means the compass marker ignores locks. `[observed: static plugin scan]` `[documented: fopdoc QUST]` Only objectives that are displayed contribute targets. The runtime filters the target list again by each target's conditions and validates it when the active quest changes. `[decomp lead: QST/GetTargetsAndObjectives, ValidateTargetList]` **Hypothesis.** A target whose condition turns false disappears from the compass without changing the objective state; the next validation pass removes it. A probe that displays an objective and then disables its only target would confirm it.

Target conditions are the main visibility gate in the shipped data. The scan finds 1,736 target conditions against 26 stage conditions and no objective-level conditions. The most common target functions are `GetInCell` (438), `GetQuestVariable` (310), `GetInWorldspace` (216), `GetDead` (169), `GetDisabled` (110), `GetDeadCount` (92), `GetScriptVariable` (84), `GetHasNote` (78), `GetItemCount` (64) and `PlayerInRegion` (52). `[observed: static plugin scan]` This is a design fact: the target list is a conditional view of the world, not a static waypoint list.

### Quest scripts and timing

A quest with a `SCRI` runs that script while the quest is running. The script processing delay defaults to 5 seconds; 0 reverts to the default, and 0.1 s is the documented minimum. `SetQuestDelay` changes it at runtime. `[documented: GECK Quest scripts]` The scan finds 466 quests with a script (301 in the base game) and the delay distribution above. [Scripting](scripting.md#quest-timing) owns the VM cadence and the delay rule.

A quest can be running, completed or failed independently. Completing it only moves it in the Pip-Boy; it keeps running until stopped. A stopped quest keeps its script variables. `[documented: GECK Quest scripts]`

### Save-visible quest state

The save has to carry at least: running/enabled, completed/failed, the highest stage, each stage's done bit and log date, each stage item's log date, the quest script locals, and each objective's index and state. `[decomp lead: QST/SaveGame, LoadGame; H/TESQuest, BGSQuestObjective]` **Hypothesis.** The save does not store the whole stage list; it stores the done flag per stage plus the item log dates, then rebuilds the stage objects from the plugin. A save round-trip after setting a low stage and a high stage, then a second low stage, would confirm whether `GetStage` survives as the high-water mark.

The acceptance state schema already defines the engine-neutral checkpoint: quests keyed by FormID with running, completed, failed, highest stage, stage bitset and script variables. `[documented: Acceptance](acceptance.md)` Use that schema; do not invent a second quest state shape.

## Condition gates

A condition is a `CTDA` subrecord: a comparison operator, a comparison value (literal or global), a function index, two parameters, a run-on code and a reference. `[documented: fopdoc CTDA]` Conditions are evaluated left to right with AND by default. The OR bit groups consecutive ORs with the preceding item, so `A AND B OR C AND D` evaluates as `A AND (B OR C) AND D`, not `(A AND B) OR (C AND D)`. `[documented: GECK Category:Conditions]`

The run-on code chooses the reference the function runs on: subject, target, a fixed reference, the combat target, or the linked reference. `Use Global` swaps the comparison literal for a global form. `[documented: fopdoc CTDA; GECK Category:Conditions]` The evaluator also substitutes the target's current extra target when one is set. `[decomp lead: CND/IsTrue]` **Hypothesis.** This substitution is why some dialogue conditions react to a script-set conversation target rather than the actor form; a probe that changes the target's extra target mid-conversation would confirm it.

The gate owners that matter here are:

| Owner | What the condition gates |
| --- | --- |
| Quest | Whether the quest's topic groups and dialogue are available, and whether its start/run conditions hold |
| Stage item | Whether that item's result script runs when the stage is set |
| Objective target | Whether the target appears on the compass and in the HUD |
| `INFO` | Whether the line is a candidate for the current speaker and listener |
| Package, perk, idle, effect | Their own selection or application, outside this page |

`[documented: GECK Category:Conditions; fopdoc QUST, INFO]`

The scan finds 2,084 conditions on quest records: 322 quest-level, 26 stage-level, 1,736 target-level and none at objective level. It finds 69,332 conditions on infos, about 2.4 per info. `[observed: static plugin scan]` Dialogue is therefore the most condition-dense subsystem in the shipped data. Quest-level conditions lean on speaker identity and voice type (`GetIsVoiceType`, `GetInFaction`, `GetIsID`) plus a few world-state checks; target conditions lean on cell, worldspace, quest variable and dead/disabled state. `[observed: static plugin scan]`

A failed condition can be more than false. The evaluator distinguishes a definite false from a deferred or disposition failure, and the dialogue matcher keeps a deferred fallback line for later. `[decomp lead: CND/IsTrue; TOP/FindMatchingTopicInfo]` **Hypothesis.** A disposition failure hides the line without consuming it, while a deferred line is returned only if no ordinary line matches. A probe with a disposition-gated line and a neutral fallback would confirm which line is spoken and whether the gated line is retried.

[Scripting, conditions and console](scripting.md#conditions) owns the function table, the comparison semantics, the deferred flag and the VM. This page only maps where those gates sit.

## Dialogue model

### Topics, infos and responses

The three record types are easy to conflate:

| Record | Role | Key fields |
| --- | --- | --- |
| `DIAL` | Topic: the menu entry or conversation branch | type, flags, priority, quest links, shared infos, full name |
| `INFO` | Candidate line under a topic | type, next speaker, flags, quest, previous info, topic links, prompt, speaker, actor value/perk, difficulty, conditions, responses, begin/end result scripts |
| Response | Spoken line | emotion, emotion value, response number, sound, response text, speaker and listener idles |

`[documented: fopdoc DIAL, INFO; GECK Category:Dialogue]`

`DIAL` has eight types: topic, conversation, combat, persuasion, detection, service, miscellaneous and radio. The info has the same type list plus a next-speaker code (target, self, either). `[documented: fopdoc DIAL, INFO]` The scan finds 21,560 topics: topic 19,408, conversation 1,730, radio 224, combat 124, detection 58, service 9, miscellaneous 4 and persuasion 3. It finds 28,933 infos: topic 21,867, conversation 2,604, combat 2,300, detection 1,349, radio 769, miscellaneous 39, service 5 and persuasion 0. `[observed: static plugin scan]` The totals match [Content inventory](content-inventory.md#headline-counts); the type split is new here.

Info flags are heavily used. The scan counts 9,831 Goodbye, 8,001 Random, 4,436 Say Once, 1,143 Random End, 765 Run Immediately, 194 Say Once a Day, 80 Info Refusal, 33 Low Intelligence, 22 High Intelligence, 6 Always Darken and 3 Speech Challenge infos. `[observed: static plugin scan]` The flag values are public. `[documented: fopdoc INFO]`

The response data is also public: emotion type and value, response number, sound and a use-emotion-animation flag. The emotion values are neutral, anger, disgust, fear, sad, happy, surprise and pained. `[documented: fopdoc INFO]` The scan finds 37,447 responses; 37,435 set the emotion-animation flag and 12 clear it. Neutral is 28,644 responses, followed by anger 2,661, happy 2,158, disgust 973, surprise 949, sad 863, fear 773 and pained 426. `[observed: static plugin scan]`

#### Topic text, prompt and links

The topic text is the player's choice. If the info has a prompt, the prompt replaces the topic text in the menu. `[documented: GECK Category:Dialogue; GECK Quest and Dialogue Tutorial]` The base game uses three special topics: `GREETING` starts a player conversation, `HELLO` starts an NPC-to-NPC conversation and `GOODBYE` ends one. `[documented: GECK Quest and Dialogue Tutorial]`

Top-level infos are the default menu entries. Priority orders them. Choices are topic links from one info to another, and Link From lets many topics lead into one info. `[documented: GECK Category:Dialogue]` A topic can be added to the player's known list by script or by the Add Topic field in the Topics tab; the info's choice links control navigation after a line. `[documented: GECK Category:Dialogue; fopdoc INFO]`

#### Speech challenges are rare

Only three infos set the Speech Challenge flag. All three are Hard (`DNAM` 4), all three also set Say Once, and all three name an actor value (`KNAM`). `[observed: static plugin scan]` This is a parity trap: most skill-gated dialogue in the shipped game is an ordinary condition on the info, not the old dice-roll speech challenge. Implement the condition-gated choice path first; the dice-roll path has only three shipped users. `[hypothesis]` A probe that opens a `[Speech 50]` choice and a flagged challenge would show which one rolls.

### Matching

The public pieces are the topic type, top-level flag, priority, info conditions, previous-info link, choice links, say-once flags and random stack. `[documented: GECK Category:Dialogue; fopdoc INFO]` The exact order is not public. The decompilation suggests this order:

1. Walk the topic's quest groups in order. A group is eligible only if its quest is enabled and the quest's conditions pass.
2. For each group, build the info order from the stored array and the info links, inserting linked infos at their requested positions.
3. Reject an info whose Say Once flag is set and whose said-once state is already set.
4. Reject an info whose Say Once a Day flag is set and whose per-actor record is still inside the timer.
5. Evaluate the info's conditions. A deferred result is remembered as a fallback; a disposition failure hides the line.
6. Apply the previous-topic and link-from rules. A line can require a particular previous topic, or accept any previous topic.
7. Reject a line already used in this conversation, or a line from the same quest and topic when the quest does not allow repeated topics.
8. Collect Random infos in a stack until a Random End or a non-random line. Choose one from the stack.
9. Return the first valid non-random line, otherwise the deferred fallback.

`[decomp lead: TOP/FindMatchingTopicInfo, GetMatchingInfo; INF/IsInfoValidForDialogue]` **Hypothesis.** This order is the core of dialogue parity. The public docs confirm each rule in isolation but not their precedence. A matrix probe with two eligible infos that differ only in say-once, previous-topic and random state can settle the order without reading the decompilation.

The response list is ordered separately. The previous-info chain (`PNAM`) and the response number determine the order; the first response is the default, and the others are alternatives. `[documented: GECK Category:Dialogue; fopdoc INFO]` A `Run Immediately` info runs its begin result when the conversation is generated, not when the line is spoken. `[documented: GECK Category:Dialogue]`

### Conversation history

History is layered, and the layers do not have the same lifetime:

| Layer | Scope | Lifetime | Evidence |
| --- | --- | --- | --- |
| Said-once flag | The `INFO` form | Save and form change | `[decomp lead: INF/SaidOnce, LoadGameLegacy]` **Hypothesis.** One flag per info, not per actor. |
| Say-once-a-day record | The speaker actor | In-game date and hour, expires after `fSayOncePerDayInfoTimer` (12 hours) | `[documented: GECK Category:Dialogue]` `[decomp lead: INF; MobileObject topic-info list]` **Hypothesis.** A list of (info, date, hour) entries on the actor. |
| Conversation history | The current conversation | Until the conversation ends | `[decomp lead: TOP/FindMatchingTopicInfo; HP/DialogueItem]` **Hypothesis.** A per-conversation list of spoken infos and quest/topic pairs. |
| Player read state | The menu | Session or save, not established | `[decomp lead: DLG; MenuTopic read flag]` **Hypothesis.** The menu shades a line after it has been read. |
| Quest repeat flags | The `QUST` form | Save | `[documented: fopdoc QUST]` |

The GECK says Say Once means "only said once by any given actor", which implies per-actor state, while the decompilation has a per-info said-once flag. `[documented: GECK Category:Dialogue]` `[decomp lead: INF/SaidOnce]` **Hypothesis.** The per-info flag is the save-visible "has any actor said this" bit, and the per-actor rule is enforced by the conversation history and the once-a-day list, not by that bit. This is a high-value probe: two different actors, one info, save and reload between speakers.

Say Once a Day uses `fSayOncePerDayInfoTimer` to decide when the record expires. The GECK states 12 hours. `[documented: GECK Category:Dialogue]` The runtime compares the stored date and hour plus the timer against the current game date and hour. `[decomp lead: INF/UpdateTopicInfoSayOnce]` **Hypothesis.** Advancing the clock past the timer makes the line eligible again without a save. A probe that speaks, waits 11 and 13 game hours and speaks again would confirm the boundary.

Info Refusal keeps a prompt highlighted after it has been used; Always Darken shades it as if used. Both are presentation flags, not history state. `[documented: fopdoc INFO; GECK Category:Dialogue]`

### Camera and look

The dialogue menu runs a small state machine: zoom in, play speech, load speech, idle, optional service fade, zoom out. `[decomp lead: DLG/UpdateDialog]` **Hypothesis.** The states are presentation-only; the conversation's logical state is the current info and its response, not the camera state. A probe that pauses during each transition and reads the current info would confirm it.

The public game settings give the timing and depth of field:

| Setting | Default | Role |
| --- | ---: | --- |
| `fDialogZoomInSeconds` | 1.5 | Zoom-in duration |
| `fDialogSpeechDelaySeconds` | 2.0 | Delay before speech |
| `fDialogZoomOutSeconds` | 0.5 | Zoom-out duration |
| `fDialogFocalDepthRange` | 300.0 | Depth-of-field range |
| `fDialogFocalDepthStrength` | 0.65 | Depth-of-field strength |

`[documented: GECK Complete List of GameSettings]` The menu drives the player's focus toward the speaker, updates the camera each frame, and restores focus on close. `[decomp lead: DLG/UpdateDialog, DialogMenu_Close]` **Hypothesis.** The camera target is the speaking actor, not the listener; a two-actor conversation still frames the speaker. A probe with the player and an NPC both speaking would confirm the target.

The look constraints are INI settings:

| Setting | Default |
| --- | ---: |
| `fDlgFocus` | 3.2 |
| `fDlgLookDegStart` | 13.0 |
| `fDlgLookDegStop` | 0.2 |
| `fDlgHeadingDegStart` | 13.0 |
| `fDlgHeadingDegStop` | 0.2 |
| `fDlgLookAdj` | -5.0 |
| `fDlgLookMult` | 2.0 |

`[documented: Fallout.ini (Gamebryo); STEP default INI list]` The public descriptions call these "unknown" beyond their names, so the mapping from "degrees" to the camera or head turn is a hypothesis, not a documented rule. `[hypothesis]` The dialogue head exaggeration settings default to 2.0 for pitch, roll and yaw. `[documented: Fallout.ini (Gamebryo)]`

NPC head tracking is owned by [Actors and animation](actors-animation.md#head-tracking). Two dialogue-specific switches matter here: a dialogue package can set its own FOV and a no-head-track flag, and the actor base's "No Rotating to Head-track" flag suppresses body rotation while still allowing the look. `[documented: GECK Packages; GECK Animation Tab]` `[decomp lead: ACT/HandleHeadTracking; HP dialogue package]` **Hypothesis.** The no-head-track flag disables the look IK too, while the base no-rotate flag only disables the body turn. A probe with each flag set separately would confirm it.

## Dialogue results and scripts

An `INFO` can carry a begin result fragment and an end result fragment. The begin runs when the actor starts the line; the end runs when the line finishes. `[documented: GECK Category:Dialogue; fopdoc INFO]` The result script is the normal place to set stages, display objectives, add topics, remove items or start another conversation. [Scripting](scripting.md#dialogue-and-conversation) owns the fragment scope and the implied reference.

A Goodbye info ends the conversation when it completes. A Run Immediately info runs its begin result when the conversation is generated. A Say Once or Say Once a Day info is pruned before it can speak again. `[documented: GECK Category:Dialogue]`

The speech-challenge path is separate from the normal condition path. A flagged info displays a percentage chance, rolls against the actor value or perk in `KNAM`, and on success runs the line; on failure it applies the failure result and records the failed attempt. `[decomp lead: DLG/HandleSelection; INF/IsSpeechChallenge]` **Hypothesis.** The roll is a single random check, not a skill check plus a disposition check; the exact menu transition after failure is a presentation detail to confirm. The three shipped users are too few to establish the formula from data alone. A probe that saves before a challenge and reloads until success would measure the distribution.

## Challenges

### Record

`CHAL` carries a name, icon, description, optional script, data, and two form values whose meaning depends on the type. The data is a type, threshold, flags, interval, two 16-bit values and one 32-bit value. The flags are Start Disabled (`0x01`), Recurring (`0x02`) and Show Zero Progress (`0x04`). `[documented: fopdoc CHAL]`

The 15 types and their shipped counts are:

| Type | Meaning | Count |
| ---: | --- | ---: |
| 0 | Kill from a form list | 25 |
| 1 | Kill a specific FormID | 4 |
| 2 | Kill any in a category | 10 |
| 3 | Hit an enemy | 18 |
| 4 | Discover a map marker | 8 |
| 5 | Use an item | 3 |
| 6 | Acquire an item | 0 |
| 7 | Use a skill | 0 |
| 8 | Do damage | 20 |
| 9 | Use an item from a list | 2 |
| 10 | Acquire an item from a list | 2 |
| 11 | Miscellaneous stat | 41 |
| 12 | Craft using an item | 1 |
| 13 | Scripted challenge | 50 |

`[documented: fopdoc CHAL]` `[observed: static plugin scan]` The base game has 105 challenges; Dead Money 19, Honest Hearts 7, Old World Blues 21, Lonesome Road 11 and Gun Runners' Arsenal 21. `[observed: static plugin scan]` Those totals match [Content inventory](content-inventory.md#perks-traits-challenges-recipes-leveled-lists-and-encounters).

The type mix is the useful part. The base game is mostly miscellaneous-stat (41), damage (18), kill-list (16) and hit (16) challenges. The four story add-ons are overwhelmingly scripted: 50 of their 58 challenges are type 13, with a few discover, kill, acquire, use and craft entries. Gun Runners' Arsenal mixes kill-list, kill-specific, kill-category, hit and damage. `[observed: static plugin scan]` Do not assume the generic stat hooks cover the DLC: most of their progress is driven by scripts.

### Progress and completion

The runtime keeps a current progress value and a completion count per challenge, plus unlocked, completed and removed-recurring state. `[decomp lead: H/TESChallenge, ChallengeProgress]` **Hypothesis.** The two integers are the save-visible progress, not a derived value; the completion count is what a recurring challenge increments. A save after one completion and a partial second run would confirm both.

Progress is added to the challenge, then compared with the threshold. At or above the threshold the runtime runs the challenge's effect script, increments the miscellaneous stat for challenges completed, shows the completion message when the challenge has a name and description, and marks the challenge completed. A recurring challenge resets its progress, increments its completion count and carries the excess into the next run. Below the threshold, progress is reported at the configured interval; a zero interval falls back to 100. `[decomp lead: CHL/UpdateChallengeProgress]` **Hypothesis.** The interval is presentation-only and does not change the stored progress. A probe that increments by 1, 49 and 51 against a threshold of 50 would show the message cadence.

A challenge that starts disabled is skipped until `UnlockChallenge` runs. A completed non-recurring challenge is skipped forever. `[decomp lead: CHL/UpdateChallengeProgress; CHL/UnlockChallenge]` **Hypothesis.** `ChallengeLocked` and `GetChallengeCompleted` are the script-visible gates for the same state. A probe that unlocks a locked challenge and then increments it would confirm that unlocking does not add progress.

The hook sources are the type table: kill events, hit events, marker discovery, item use and acquisition, skill use, damage, miscellaneous stat changes, crafting and scripted increments. The script and condition functions are `IncrementScriptedChallenge`, `UnlockChallenge`, `GetChallengeCompleted` and `ChallengeLocked`. `[documented: GECK Challenge; Scripting](scripting.md#perks-skills-challenges-and-progression)`

### Save state

A challenge's save state is the current progress, the completion count and the unlock/completed/recurring flags. `[decomp lead: CHL/SaveGame, LoadGame; H/ChallengeProgress]` **Hypothesis.** The challenge definition is immutable; only the two integers and the flags change. A save round-trip after a partial run and after a recurring completion would confirm that the definition is not re-copied.

## Achievements

There are 75 achievements: 50 in the base game and 5 in each of Dead Money, Honest Hearts, Old World Blues, Lonesome Road and Gun Runners' Arsenal. The numeric order is 1–50 for the base game, 51–55 for Dead Money, 56–60 for Honest Hearts, 61–65 for Old World Blues, 66–70 for Lonesome Road and 71–75 for Gun Runners' Arsenal. `[documented: GECK AddAchievement; Fallout Wiki, Achievements]`

The only trigger is the `AddAchievement N` script command. A challenge script is the common caller: the Dead Money challenge "Assemble Your Crew" runs `AddAchievement 51` and then awards 100 XP. `[documented: Fallout Wiki, Assemble Your Crew]` The platform layer is Steamworks on PC, Xbox LIVE on Xbox 360 and PSN on PS3. Using the console disables achievements for that session on PC; loading a save made with the console does not disable them. `[documented: Fallout Wiki, Achievements]`

Achievements are not Pip-Boy records and are not part of the save's quest or challenge state. The runtime queues an award and flushes it to the platform; the queue holds an integer award ID, rejects IDs above 100 and formats the platform name as `A00`–`A99`. `[decomp lead: platform award queue]` **Hypothesis.** The numeric ID is the same 1–75 order as the public list, and the platform name is a zero-padded decimal. A probe that triggers one base and one add-on achievement and reads the platform state would confirm the mapping.

OpenFNV needs a local achievement store because it has no Steamworks, Xbox LIVE or PSN. The store needs the unlocked set, the award order or timestamp, once-only semantics and a queue that can be flushed after a load. It should sit behind a platform adapter, not inside the quest or challenge model. `[hypothesis]`

Two `QUST` records are named as achievement trackers (`AchievementQuest` in the base game and `NVDLC04Achievements` in Lonesome Road). They are ordinary quests that hold script state; they are not the platform achievement store. `[observed: static plugin scan]`

## The quest graph

### Node classes and counts

A `QUST` record is a graph node only if something can start it or read its state. The 642 raw records split additively into three classes. Two Old World Blues records (`Generic` and `GenericFeralGhoul`) override base-game records, so the unique node count is 640; the ledger and classification below count raw records unless stated otherwise.

- **Published player-visible quests.** 210 unique records match a published quest ID. The public list has 253 rows; the difference is unmarked activities that share a FormID, have no `QUST`, or are gameplay activities rather than quests. These are the nodes with public arc edges.
- **Named internal quests.** 303 records have a display name but no published quest row. They are dialogue controllers, radio/bark controllers, timers, encounter drivers, ending drivers, support scripts, test/debug records and pre-order setup.
- **Unnamed internal quests.** 129 records have no display name. They are the same kinds of controller without a label.

A useful cross-cut is the add-on setup group: Gun Runners' Arsenal has one setup quest and the four pre-order packs have one or two each. They are included in the named-internal count and have no stages or objectives.

The per-plugin ledger is:

| Plugin | `QUST` | Named | Published | Unnamed | Staged | Objective | Scripted | Stages | Objectives | Targets | Conditions | `NAM0` |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Base game | 436 | 372 | 149 | 64 | 154 | 125 | 301 | 1,028 | 1,045 | 1,469 | 1,501 | 3 |
| Dead Money | 57 | 39 | 11 | 18 | 18 | 16 | 48 | 114 | 215 | 98 | 111 | 3 |
| Honest Hearts | 55 | 40 | 22 | 15 | 25 | 23 | 44 | 102 | 77 | 138 | 130 | 0 |
| Old World Blues | 64 | 41 | 19 | 23 | 22 | 21 | 47 | 120 | 110 | 194 | 261 | 0 |
| Lonesome Road | 24 | 19 | 9 | 5 | 10 | 9 | 20 | 59 | 32 | 59 | 81 | 3 |
| Gun Runners' Arsenal | 1 | 1 | 0 | 0 | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| Four pre-order packs | 5 | 1 | 0 | 4 | 0 | 0 | 5 | 0 | 0 | 0 | 0 | 0 |
| **Total** | **642** | **513** | **210** | **129** | **154** | **125** | **466** | **1,423** | **1,479** | **1,958** | **2,084** | **9** |

`[observed: static plugin scan]` "Published" counts unique `QUST` IDs, not public rows. The 432 raw non-published records (430 unique) are not failures or cut content; most are the dialogue and timer scaffolding the published quests run on.

A rough classification of the 432 raw non-published records is 205 dialogue/radio/bark controllers, 123 other support or scene records, 34 timers, 21 encounter drivers, 21 support/controller scripts, 8 ending drivers, 7 FX/visual records, 6 test/debug records, 5 pre-order records and 2 achievement trackers. `[hypothesis: classification by editor ID and display-name keywords]` The classification is a navigation aid, not a claim about intended use.

### Edges

Only nine stage entries carry a next-quest link. Those links are the hard graph edges:

| From | Stage | To |
| --- | ---: | --- |
| Ain't That a Kick in the Head | 200 | They Went That-a-Way |
| They Went That-a-Way | 100 | Ring-a-Ding-Ding! |
| For the Republic, Part 2 | 100 | Eureka! (battle controller) |
| Sierra Madre Grand Opening! | 100 | MQ01 Master Quest |
| MQ01 Master Quest | 100 | Trigger the Gala Event |
| Trigger the Gala Event | 100 | Heist of the Centuries |
| The Reunion | 100 | The Silo |
| The Silo | 100 | The Job |
| The Job | 100 | The End |

`[observed: static plugin scan]` The nine links are a skeleton, not the graph. Most quest transitions are stage result scripts calling `StartQuest`, `SetStage` or `CompleteQuest` on another quest, and most gates are conditions on quest state.

The condition layer is much larger than the `NAM0` layer. The scan finds 14,081 `CTDA` references in quest, info, dialogue, package and perk records whose first parameter resolves to a `QUST`, across 716 distinct target quests. `[observed: static plugin scan]` That count is a reference count, not a transition count: a dialogue line that checks `GetQuestCompleted` is not an edge in the story graph, but it is a dependency the implementation must resolve. Treat it as the "reads quest state" graph, separate from the "starts or advances a quest" graph.

### Arc map

The public arc structure is:

- **Tutorial → main.** Ain't That a Kick in the Head → They Went That-a-Way → Ring-a-Ding-Ding! Both opening links are `NAM0` edges; later arc transitions are mostly scripted.
- **Four faction arcs.** Independent/Yes Man (Wild Card), Mr. House (The House Always Wins), NCR (Things That Go Boom → Kings' Gambit → For the Republic, Part 2 → You'll Know It When It Happens → Eureka!) and Caesar's Legion (Render Unto Caesar → Et Tumor, Brute? → Arizona Killer → Veni, Vidi, Vici). The arcs converge on the same end-state quests and mutually fail. `[documented: Fallout Wiki, Quests]`
- **DLC chains.** Dead Money: Sierra Madre Grand Opening! → MQ01 Master Quest → Trigger the Gala Event → Heist of the Centuries. Honest Hearts: Happy Trails Expedition → Arrival at Zion → … → ending. Old World Blues: Midnight Science Fiction Feature! → Welcome to the Big Empty → … → ending. Lonesome Road: The Reunion → The Silo → The Job → … → The End. `[documented: Fallout Wiki, Quests]` `[observed: static plugin scan]`
- **Side quests.** 80 published side quests, mostly leaves keyed to a location or faction. They can read main-arc state but rarely advance it.
- **Unmarked activities.** 81 public rows, 69 of which resolve to a `QUST`; the rest are activities driven by activators, scripts or shared records. They belong in the graph as player-visible content even when they have no dedicated quest record. `[documented: Fallout Wiki, Quests]` `[observed: static plugin scan]`

The full published node list is in [Appendix A](#appendix-a-published-quest-graph). The 432 internal records are intentionally not transcribed; they are identified by the ledger and the classification above.

## Candidate checks before design

Each probe is small and produces one expected value.

1. **Stage high-water mark.** Set stages 10, 30 and 10 in that order. `GetStage` returns 30 and `GetStageDone 10` is true. Confirms the stage mask and the difference between the two getters.
2. **Stage item conditions.** Give one stage two items, one with a false condition. Only the passing item's result runs. Confirms per-item gating.
3. **Complete versus fail.** Set a stage with the complete flag; read the quest state, then `StopQuest`. The quest is completed but still running until stopped. Confirms the independent state.
4. **Next quest.** Complete a stage with a `NAM0` link from the table above. The next quest becomes active and the old one completes. Confirms the next-quest behaviour.
5. **Target condition.** Display an objective whose only target has a false condition, then make it true. The target appears and disappears from the compass without changing the objective state. Confirms the conditional target list.
6. **Quest save round-trip.** Save after a low and a high stage, reload, then set the low stage again. The high-water mark survives. Confirms the saved stage mask and log dates.
7. **Dialogue first valid.** Put two infos under one topic; the first condition is false, the second true. The second speaks. Confirms the ordered match and that a false first line does not block.
8. **Say Once scope.** Let actor A say an info, then actor B try it, then save and reload. Record who can say it. Confirms whether the flag is per info or per actor.
9. **Say Once a Day.** Speak, advance 11 game hours, speak again, advance 2 more, speak again. Confirms the 12-hour timer and the saved date/hour record.
10. **Repeat flags.** Repeat the same topic on a quest without and with Allow Repeated Conversation Topics. Confirms the quest flag's effect on the per-conversation history.
11. **Random stack.** Put three Random infos and a Random End under one topic. Repeat and record the distribution and whether the stack drains. Confirms the random selection rule.
12. **Camera timing.** Start a conversation and sample the camera state at 0.5, 1.5, 2.0 and 2.5 s. Confirms the zoom-in, speech-delay and zoom-out values.
13. **Head look.** Set the no-head-track package flag and the base no-rotate flag separately. Record body turn and look IK in each case. Confirms the split.
14. **Challenge threshold.** Increment a 50-point challenge by 1, 49 and 51. Record the message cadence, the completion message and the stat increment. Confirms the interval and completion path.
15. **Recurring challenge.** Complete a recurring challenge with excess progress. The progress resets, the completion count increments and the excess carries. Confirms the recurring path.
16. **Achievement queue.** Trigger one base and one add-on achievement in one session, then reload. Confirms the local queue, the once-only rule and the numeric mapping.

## Open decisions

- Is the quest's saved stage state a bitset, a highest-stage byte plus done flags, or both? The public `GetStage` semantics require a high-water mark; the public `GetStageDone` requires per-stage flags.
- Should `GetStage` be clamped to 8-bit stage indices, or can a mod use a larger index? The public editor says 0–255; the decompilation's setter is 8-bit. `[hypothesis]`
- What is the canonical objective state enum, and does "completed but displayed" survive a save? `[hypothesis]`
- Does the target list come from the active quest only, or from every displayed objective? The decompilation filters by the player's objective list; confirm with two active quests. `[hypothesis]`
- What is the exact dialogue match order when two infos differ only in previous-topic, say-once and random state? This is the highest-value dialogue probe. `[hypothesis]`
- Is Say Once per info or per actor? The GECK wording and the decompilation's flag disagree. `[hypothesis]`
- Is the Say Once a Day timer game time or real time, and does it advance while the game is paused? `[hypothesis]`
- Does the per-conversation history survive a save mid-conversation, and is it rebuilt from the said-once flags? `[hypothesis]`
- Is the random stack seeded by the global dialogue RNG, and does a reload reproduce the same pick? `[hypothesis]`
- Do the three flagged speech challenges use the same formula as the condition-gated skill choices? `[hypothesis]`
- Which camera target wins in a multi-actor conversation, and does the player's look constraint apply to the listener as well as the speaker? `[hypothesis]`
- Do the `fDlg*` values map to degrees, radians or a normalized fraction? The public notes call them unknown. `[hypothesis]`
- Which challenge hooks are event-driven and which poll a stat each frame? The type table implies both; the DLC's scripted challenges add a third path. `[hypothesis]`
- Should OpenFNV expose a local achievement store in the save, a profile file, or both? The original has no local achievement state, only the platform. `[hypothesis]`
- Should console use disable achievements in OpenFNV? This is an original platform policy, not a game rule. `[hypothesis]`

## Sources

### Decompilation leads

Paths are relative to the decompilation root. They locate a behaviour only; none is a name to copy into code.

- `src/fallout_shared/tesquest.cpp` — quest stage setter, stage mask, objective list, target validation, save/load.
- `src/fallout_shared/tesqueststage.cpp` — stage item load, result script, complete/fail and next quest.
- `src/fallout_shared/testopic.cpp` — topic info order, matching, previous-topic links, random stack, conversation history.
- `src/fallout_shared/testopicinfo.cpp` — info validity, said-once, say-once-a-day, flags, response list.
- `src/fallout_shared/tescondition.cpp`, `tesconditionitem.cpp` — condition list evaluation, OR grouping, run-on, deferred and disposition failure.
- `src/fallout_shared/teschallenge.cpp` — challenge progress, threshold, recurring, message and script effect.
- `src/fallout/interface/menus/dialogmenu.cpp` — camera state machine, speech challenge, close and focus restore.
- `src/fallout/ai/highprocess.cpp` — dialogue item playback, response advance, say-to topic/info.
- `src/fallout/ai/actor.cpp` — head tracking, look target, no-rotate handling.
- `include/TESQuest.h`, `TESQuestStageItem.h`, `BGSQuestObjective.h`, `TESTopic.h`, `TESTopicInfo.h`, `TESResponse.h`, `TESChallenge.h`, `ChallengeProgress.h` — layout and state leads.

### Public documentation

- fopdoc, Fallout: New Vegas records: [`QUST`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/QUST.html), [`DIAL`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/DIAL.html), [`INFO`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html), [`CTDA`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html), [`CHAL`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CHAL.html), [`SCPT`](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SCPT.html).
- GECK Wiki: [Quest Data Tab](https://geckwiki.com/index.php/Quest_Data_Tab), [Quest Stages Tab](https://web.archive.org/web/20181221030004id_/https://geckwiki.com/index.php/Quest_Stages_Tab), [Quest Objectives Tab](https://geckwiki.com/index.php/Quest_Objectives_Tab), [Category:Dialogue](https://web.archive.org/web/20181221030642id_/https://geckwiki.com/index.php/Category:Dialogue), [Category:Conditions](https://web.archive.org/web/20181221030249id_/https://geckwiki.com/index.php/Category:Conditions), [Quest scripts](https://web.archive.org/web/20230525010426id_/https://geckwiki.com/index.php/Quest_scripts), [SetStage](https://web.archive.org/web/20190919104328id_/https://geckwiki.com/index.php/SetStage), [GetStage](https://web.archive.org/web/20190919104335id_/https://geckwiki.com/index.php/GetStage), [Challenge](https://geckwiki.com/index.php/Challenge), [AddAchievement](https://geckwiki.com/index.php/AddAchievement), [Complete List of GameSettings](https://geckwiki.com/index.php?title=Complete_List_of_GameSettings).
- GECK Wiki: [Quest and Dialogue Tutorial](https://geckwiki.com/index.php/Quest_and_Dialogue_Tutorial), [Quest Functions](https://geckwiki.com/index.php/Category:Quest_Functions), [Condition Functions](https://geckwiki.com/index.php/Category:Condition_Functions).
- Fallout Wiki: [Fallout: New Vegas quests](https://fallout.fandom.com/wiki/Fallout:_New_Vegas_quests), [Achievements and trophies](https://fallout.fandom.com/wiki/Fallout:_New_Vegas_achievements_and_trophies), [Assemble Your Crew (challenge)](https://fallout.wiki/wiki/Assemble_Your_Crew_(challenge)).
- [Fallout.ini (Gamebryo)](https://fallout.fandom.com/wiki/Fallout.ini_(Gamebryo)) — `fDlg*` and dialogue head-exaggeration defaults. [STEP default INI list](https://stepmodifications.org/forum/topic/14866-fallout-new-vegas-default-values-for-all-valid-ini-settings/) — the full default values.
- xEdit, [Fallout: New Vegas save definitions](https://github.com/TES5Edit/TES5Edit/blob/fd1e3602/Core/wbDefinitionsFNVSaves.pas) — quest, stage, objective and extra-data save structure.
- [Acceptance](acceptance.md) — oracle, state schema and tolerances. [Content inventory](content-inventory.md) — counts and verification matrix. [Scripting, conditions and console](scripting.md) — VM, condition evaluation, result fragments and command surface. [Actors and animation](actors-animation.md#head-tracking) — head tracking and look IK. [Formats and DLC](formats-dlc.md) — record layouts. [UI and input](ui-input.md) — dialogue menu and controls.

## Appendix A: published quest graph

This appendix lists the 253 published quest rows from the Fallout Wiki quest list, grouped by add-on and arc. Base-game IDs are full FormIDs. Add-on IDs use `xx` for the add-on's load-order byte and a six-digit local ID; the public Old World Blues rows sometimes print the high byte as well, which is stripped here. `—` means the public row has no `QUST` ID, shares a row with another activity, or is an unmarked activity rather than a quest record. `[documented: Fallout Wiki, Quests]`

### Tutorial quests

| Quest | ID |
| --- | --- |
| Ain't That a Kick in the Head | `0x00104c1c` |
| Back in the Saddle | `0x0010a214` |
| By a Campfire on the Trail | `0x0015d912` |

### Main quests

| Quest | ID |
| --- | --- |
| They Went That-a-Way | `0x000842dd` |
| Ring-a-Ding-Ding! | `0x0011345d` |

### Independent / Yes Man

| Quest | ID |
| --- | --- |
| Wild Card: Ace in the Hole | `0x00165c37` |
| Wild Card: Change in Management | `0x00157321` |
| Wild Card: You and What Army? | `0x0016a161` |
| Wild Card: Side Bets | `0x00157322` |
| Wild Card: Finishing Touches | `0x0015827d` |
| You'll Know It When It Happens | `0x00131f08` |
| No Gods, No Masters | `0x00154233` |

### Mr. House

| Quest | ID |
| --- | --- |
| The House Always Wins I | `0x00147885` |
| The House Always Wins II | `0x00147886` |
| The House Always Wins III | `0x00147887` |
| The House Always Wins IV | `0x00147888` |
| The House Always Wins V | `0x00147889` |
| The House Always Wins VI | `0x0014788a` |
| The House Always Wins VII | `0x001599cd` |
| The House Always Wins VIII | `0x0014788b` |
| All or Nothing | `0x00154234` |

### New California Republic

| Quest | ID |
| --- | --- |
| Things That Go Boom | `0x00116b41` |
| Kings' Gambit | `0x0011f95b` |
| For the Republic, Part 2 | `0x00136166` |
| You'll Know It When It Happens | `0x00131f08` |
| Eureka! | `0x00133075` |

### Caesar's Legion

| Quest | ID |
| --- | --- |
| Render Unto Caesar | `0x00129d14` |
| Et Tumor, Brute? | `0x001252d6` |
| Arizona Killer | `0x00131f09` |
| Veni, Vidi, Vici | `0x00137ab9` |

### Side quests

| Quest | ID |
| --- | --- |
| A Valuable Lesson | `0x00105998` |
| Aba Daba Honeymoon | `0x00140c3b` |
| Ant Misbehavin' | `0x001083de` |
| Anywhere I Wander | `0x0011f935` |
| Back in Your Own Backyard | `0x00129445` |
| Beyond the Beef | `0x0010d2c6` |
| Beware the Wrath of Caesar! | `0x00167f0f` |
| Birds of a Feather | `0x00124123` |
| Bitter Springs Infirmary Blues | `0x00139b8d` |
| Bleed Me Dry | `0x001348db` |
| Booted | `0x00131e7c` |
| Boulder City Showdown | `0x0010e908` |
| Bye Bye Love | `0x00110a65` |
| Caesar's Favor | `0x00163427` |
| Caesar's Hire | `0x00163429` |
| Can You Find it in Your Heart? | `0x00144122` |
| Classic Inspiration | `0x00112577` |
| Climb Ev'ry Mountain | `0x00133046` |
| Cold, Cold Heart | `0x001349b5` |
| Come Fly With Me | `0x00080664` |
| Crazy, Crazy, Crazy | `0x00166b87` |
| Cry Me a River | `0x00140c3c` |
| Debt Collector | `0x0010e1dc` |
| Don't Make a Beggar of Me | `0x000e37e7` |
| Don't Tread on the Bear! | `0x00167f0e` |
| ED-E My Love | `0x001572e8` |
| Emergency Radio | `0x0015fb7c` |
| Eye for an Eye | `0x00134498` |
| Eyesight to the Blind | `0x001638f0` |
| Flags of Our Foul-Ups | `0x0010431c` |
| For Auld Lang Syne | `0x00157e60` |
| G.I. Blues | `0x0010e196` |
| Ghost Town Gunfight | `0x00104eae` |
| Guess Who I Saw Today | `0x0013f405` |
| Hard Luck Blues | `0x00159fa0` |
| Heartache by the Number | `0x0015da16` |
| High Times | `0x0010e1da` |
| How Little We Know | `0x00110a63` |
| I Could Make You Care | `0x00145f85` |
| I Don't Hurt Anymore | `0x0015e480` |
| I Forgot to Remember to Forget | `0x001349a7` |
| I Fought the Law | `0x0008d0e3` |
| I Hear You Knocking | `0x001268bd` |
| I Put a Spell on You | `0x000e790f` |
| Keep Your Eyes on the Prize | `0x00144124` |
| Left My Heart | `0x00135f63` |
| Medical Mystery | `0x001214ab` |
| My Kind of Town | `0x000da115` |
| No, Not Much | `0x00133045` |
| Nothin' But a Hound Dog | `0x001176b8` |
| Oh My Papa | `0x00140c3a` |
| One for My Baby | `0x00151403` |
| Pheeble Will | `0x0011f86a` |
| Pressing Matters | `0x0014ef5f` |
| Restoring Hope | `0x001214aa` |
| Return to Sender | `0x0014f3b1` |
| Run Goodsprings Run | `0x0015ec5b` |
| Someone to Watch Over Me | `0x000f2429` |
| Still in the Dark | `0x0015d79d` |
| Sunshine Boogie | `0x0015ecc9` |
| Talent Pool | `0x00116504` |
| Tend to Your Business | `0x001633f2` |
| That Lucky Old Sun | `0x000e282d` |
| The Coyotes | `0x000f8892` |
| The Finger of Suspicion | `0x001271ea` |
| The House Has Gone Bust! | `0x00165ac2` |
| The Legend of the Star | `0x000e8f7d` |
| The Moon Comes Over the Tower | `0x0011a0c5` |
| The White Wash | `0x000f0629` |
| There Stands the Grass | `0x000efb3b` |
| Three-Card Bounty | `0x000f81bd` |
| Unfriendly Persuasion | `0x00148a34` |
| Volare! | `0x000ff5df` |
| Wang Dang Atomic Tango | `0x0010e1db` |
| We Are Legion | `0x00125e7e` |
| We Will All Go Together | `0x0014050c` |
| Wheel of Fortune | `0x0014050d` |
| Why Can't We Be Friends? | `0x0013e5af` |
| You Can Depend on Me | `0x000edb37` |
| Young Hearts | `0x0015cb8b` |

### Unmarked activities

| Quest | ID |
| --- | --- |
| A Bit of Slap and Tickle | `0x000f8b79` |
| A Final Plan for Esteban | `0x000e7363` |
| A Pair of Dead Desperados, I | `0x000e2892` |
| A Pair of Dead Desperados, II | `0x000e2892` |
| A Team of Moronic Mercenaries | `0x000e8d24` |
| A Trusted Aide | `0x0011f9cf` |
| Access Powers | `0x000e7533` |
| All Fired Up! | — |
| An Ear to the Ground | `0x00126d49` |
| Andy and Charlie | `0x0008d750` |
| Arachnophobia | `0x00144519` |
| Arizona Scavenger | `0x00140a97` |
| Barton the Fink | `0x0015834f` |
| Bear Necessities | `0x000fed44` |
| Big Winner, ... | `0x00145f88` |
| Bounty Killer | `0x000f7eac` |
| Brotherhood Bond | `0x000e327c` |
| Caching in at the Cove | `0x00140a97` |
| Caesar's Foe | `0x00163428` |
| Cajoling a Cudgel | — |
| Claws Mended | `0x001406a5` |
| Claws Out | `0x001406a5` |
| Dealing with Contreras | `0x000e7363` |
| Defacing the Humble Stone | `0x0010c6e9` |
| Democracy Inaction | `0x00008875` |
| Eddie's Emissary | `0x000cef3a` |
| Exhumin' Nature | `0x00104c66` |
| Fight Night | `0x0015f18a` |
| Flogging a Dead Corpse | `0x0010e195` |
| Friend of the Followers | `0x0010e195` |
| Gland for Some Home Cooking | `0x000e7363` |
| Harder, Better, Faster, Stronger | `0x001474cb` |
| Hat's Entertainment | `0x0010e195` |
| Help for Halford | `0x0013f400` |
| Hidden Valley computer virus | `0x000e327c` |
| Highway to the Danger Zone | `0x000fed44` |
| Honorary Rocketeer | `0x000e7533` |
| I Love Bananas | `0x000e6a83` |
| Iron and Stealing | `0x000fed44` |
| Keith's Caravan Charade | `0x000f95b9` |
| Laurifer Gladiator | `0x0011f9cf` |
| Lenk's Bad Debts | `0x0010d228` |
| Lily and Leo | `0x0013e510` |
| Long-Term Care | `0x0010e195` |
| Malleable Mini Boomer Minds | `0x000fed44` |
| Maud's Muggers | — |
| Meeting an Equal | — |
| Missing a Few Missiles | `0x000fed44` |
| Most Wanted | `0x0015f4ff` |
| Not Worth a Hill of Corn and Beans | `0x000e7363` |
| Old School Ghoul | `0x000e61a5` |
| Papers, Please | `0x0010e195` |
| Pistol Packing | `0x0010a6fc` |
| Playing on the Old Joana | `0x0010c721` |
| Powder to the People | `0x0011f9cf` |
| Power to the People | `0x001406a5` |
| Razzle Dazzle! | `0x0010c721` |
| Reach for the Sky, Mister! | `0x0010e195` |
| Rest and Resupply | `0x000f7eac` |
| Ringo's Caravan Rules | `0x00104c66` |
| Rotface's Loose Lips | — |
| Saving (or Savaging) Sergeant Teddy | `0x0011f9cf` |
| Short-Term Treatment | `0x0010e195` |
| Silus Treatment | `0x000e7913` |
| Smooth-Talking Criminal | `0x0010e195` |
| The Star Showdown | `0x001019a6` |
| Strategic Nuclear Moose | — |
| Straus Calls | `0x000ce959` |
| Strip Search | — |
| Suits You, Sarah | `0x00117ac4` |
| Tags of Our Fallen | — |
| The Screams of Brahmin | `0x0008d750` |
| Thought for the Day | `0x000e5f34` |
| Tourist Traipse | `0x001290c2` |
| Trudy's Radio Repair | `0x00104c66` |
| Useless Baubles or Fancy Trinkets? | `0x0011a9f1` |
| We Must Stop Beating Like This | `0x0015ffec` |
| We Must Stop Meeting Like This | `0x0015ffec` |
| Wind-Brahmin Wrangler | `0x0015ffee` |
| You Gotta Break Out a Few Eggs | `0x001406a5` |
| You Make Me Feel Like a Woman | `0x001467b4` |

### Dead Money

| Quest | ID |
| --- | --- |
| Sierra Madre Grand Opening! | `xx005229` |
| Find Collar 8: "Dog" | `xx0139df` |
| Find Collar 12: Christine | `xx0139e1` |
| Find Collar 14: Dean Domino | `xx139fe0` |
| Fires in the Sky | `xx013a3f` |
| Strike Up the Band | `xx013a40` |
| Mixed Signals | `xx013a04` |
| Trigger the Gala Event | `xx000fc0` |
| Put the Beast Down | `xx013a03` |
| Curtain Call at the Tampico | `xx013a43` |
| Last Luxuries | `xx013a44` |
| Heist of the Centuries | `xx000fc1` |

### Honest Hearts

| Quest | ID |
| --- | --- |
| Happy Trails Expedition | `xx008891` |
| Arrival at Zion | `xx008893` |
| Roadside Attraction | `xx00f6ee` |
| Gone Fishin' | `xx00f6ef` |
| Tourist Trap | `xx00f6f0` |
| Deliverer of Sorrows | `xx00f708` |
| The Grand Staircase | `xx008894` |
| The Advance Scouts | `xx00c7c0` |
| The Treacherous Road | `xx00c7c1` |
| River Monsters | `xx00c7c2` |
| Gathering Storms | `xx00f304` |
| Crush the White Legs | `xx008a36` |
| Flight from Zion | `xx008a37` |
| Chaos in Zion | `xx00ae9c` |
| Departing Paradise | `xx010c25` |
| A Family Affair | `xx010c82` |
| Bighorners of the Eastern Virgin | `xx00a3b9` |
| Civilized Man's Burden | `xx010c83` |
| Prisoners of War | `xx00b4d3` |
| Retake the Bridge | `xx00b4d1` |
| Rite of Passage | `xx0094c3` |
| Sanctity of the Dead | `xx00b4d2` |

### Old World Blues

| Quest | ID |
| --- | --- |
| Midnight Science Fiction Feature! | `xx002fca` |
| Welcome to the Big Empty | `xx002fcb` |
| X-2: Strange Transmissions! | `xx002fcd` |
| X-8: High School Horror! | `xx002fce` |
| X-13: Attack of the Infiltrator! | `xx002fcf` |
| Old World Blues | `xx002fcc` |
| A Brain's Best Friend | `xx014bf8` |
| All My Friends Have Off Switches | `xx0112e3` |
| Coming Out of Her Shell | `xx014c2c` |
| Field Research | `xx0112d6` |
| He Came... And Went | `xx014c2d` |
| Influencing People | `xx0112e5` |
| On the Same Wavelength | `xx014c63` |
| Picking Your Brains | `xx0121e3` |
| Project X-13 | `xx006d8d` |
| Sonic Emitter Upgrade | `xx0166e2` |
| What's in a Name? | `xx014cfb` |
| When Visitors Attack! | `xx014cfe` |
| X-8 Data Retrieval Test | `xx00dd5c` |

### Lonesome Road

| Quest | ID |
| --- | --- |
| The Reunion | `xx003603` |
| The Silo | `xx003617` |
| The Job | `xx00360f` |
| The Launch | `xx0039e3` |
| The Divide | `xx003610` |
| The Tunnelers | `xx003613` |
| The Courier | `xx003616` |
| The End | `xx003615` |
| The Apocalypse | `xx00bf03` |

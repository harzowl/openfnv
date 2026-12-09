# UI and input

Research ticket #183. A hypothesis map of the original Fallout: New Vegas interface: the XML tile system, the menu stack and pause gates, the HUD, reticle and compass, every shipped menu, the Pip-Boy pages, the minigames, notifications, and the input pipeline from DirectInput to a menu button.

The local decompilation is an information aid for finding how something was done, not authority. Its codebase cleanliness and structure can be inaccurate or assumed. This page uses it only to get close to a behaviour; every lead must be confirmed against the retail oracle and public documentation. Its code, identifiers, comments, structure and assets are never copied. Nothing here is established original behaviour unless tagged `[documented]` or `[observed]`.

No retail runtime trace or capture was made for this page. Every ordering, constant and gate tagged `[decomp lead]` is a **hypothesis** that still needs a retail oracle check. The shipped menu files and INI files were read for names, classes, tile kinds and defaults; that is game-data evidence, not a runtime observation.

## Sources and tags

- `[documented]` — owned by GECK, the official manual or public format documentation.
- `[observed]` — read from the retail install's shipped files, or reproduced in the retail game. This page has no new runtime captures, so shipped-file facts carry this tag.
- `[decomp lead]` — a **hypothesis** from the local decompilation. The cited unit and function are only an information aid. Never authority, evidence, copied code or a design requirement.
- `[hypothesis]` — unconfirmed and not tied to a decompilation lead.

The decompilation-lead shorthand used below:

| Key | Unit |
| --- | --- |
| `IM` | `fallout/interface/interfacemanager.cpp` |
| `IF` | `fallout/interface/interface.cpp` |
| `MM` | `fallout/interface/menumanager.cpp` |
| `HUD` | `fallout/interface/menus/hudmainmenu.cpp` |
| `HK` | `fallout/interface/hotkeyswheel.cpp` |
| `M` | `fallout/misc/main.cpp` |

Primary public sources:

- GECK Wiki, [Tutorial: Understanding XML](https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML) — tile object model, traits, `src` forms, operators, menu traits.
- GECK Wiki, [Hardcoded UI Shortcuts](https://geckwiki.com/index.php?title=Hardcoded_UI_Shortcuts) — `&` entities, system colours, menu class IDs, stacking values.
- GECK Wiki, [MenuMode](https://geckwiki.com/index.php/MenuMode) — menu taxonomy, main-four behaviour, pause-menu script rule.
- GECK Wiki, [Terminal](https://geckwiki.com/index.php/Terminal) — terminal page shape and menu items.
- GECK Wiki, [GetHUDVisibilityFlags](https://geckwiki.com/index.php?title=GetHUDVisibilityFlags) — HUD part bit flags.
- GECK Wiki, [GetPipBoyMode](https://geckwiki.com/index.php?title=GetPipBoyMode) — Pip-Boy open/close states.
- GECK Wiki, [GetLockPickMenuValue](https://geckwiki.com/index.php?title=GetLockPickMenuValue) — pick angle, lock level and skill exposed by the lockpick menu.
- GECK Wiki, [GetRecipeMenuCategory](https://geckwiki.com/index.php?title=GetRecipeMenuCategory) — recipe menu is typed by workstation.
- GECK Wiki, [GetDefaultMessageTime](https://geckwiki.com/index.php?title=GetDefaultMessageTime) and [GetNumQueuedCornerMessages](https://geckwiki.com/index.php?title=GetNumQueuedCornerMessages) — message timing and corner-message queue.
- GECK Wiki, [DisablePlayerControls](https://geckwiki.com/index.php?title=DisablePlayerControls) — the seven control groups a script can lock.
- GECK Wiki, [ShowTutorialMenu](https://geckwiki.com/index.php?title=ShowTutorialMenu) — tutorial menu is a VDSG-styled message box.
- GECK Wiki, [UIO Extra XML Operators](https://geckwiki.com/index.php?title=UIO_Extra_XML_Operators) — operators added by a plugin, not by the original parser.
- Official manual, [Fallout: New Vegas](https://cdn.steamstatic.com/steam/apps/22380/manuals/fnv_gfw_manual-10-steam.pdf) — gameplay, Pip-Boy, container, barter, casino and Caravan controls.
- Fallout Wiki, [Pip-Boy 3000](https://fallout.fandom.com/wiki/Pip-Boy_3000) — tabs, pause behaviour and hotkey count.
- Fallout Wiki, [Fallout: New Vegas (PC)](https://fallout.fandom.com/wiki/Fallout:_New_Vegas_(PC)) and [(Xbox 360)](https://fallout.fandom.com/wiki/Fallout:_New_Vegas_(Xbox_360)) — default bindings.
- Fallout Wiki, [Hacking](https://fallout.wiki/wiki/Hacking_(Fallout:_New_Vegas)), [Lock](https://fallout.wiki/wiki/Lock_(Fallout:_New_Vegas)), [Blackjack](https://fallout.wiki/wiki/Blackjack), [Roulette](https://fallout.wiki/wiki/Roulette_(Fallout:_New_Vegas)), [Slot Machine](https://fallout.wiki/wiki/Slot_Machine_(Fallout:_New_Vegas)), [Caravan](https://fallout.wiki/wiki/Caravan_(game)).
- Fallout Wiki, [Level](https://fallout.wiki/wiki/Level_(Fallout:_New_Vegas)), [Skills](https://fallout.wiki/wiki/Fallout:_New_Vegas_skills), [Perks](https://fallout.wiki/wiki/Fallout:_New_Vegas_perks) — level-up and character-build rules.
- Shipped data: the 121 `.xml` files under `menus\` in the retail archives, the shipped INI defaults and the user preferences file.

The archive inventory and the font/atlas formats belong to [Formats and DLC](formats-dlc.md#ui-xml-and-atlas-index). INI precedence and the settings surface belong to [Settings and localisation](settings-localisation.md#25-interface-and-input). Comparison tolerances and the oracle belong to [Acceptance](acceptance.md#controls).

## The shipped interface

`[observed]` The retail archives hold 121 `.xml` entries under `menus\`, including the test `generic\test_menu.xml`; [Formats and DLC](formats-dlc.md#ui-xml-and-atlas-index) records 120 menu XML files. 49 of them contain a `<menu>` root; the other 72 are prefabs, fragments or the shared `globals.xml`. Four Caravan screens are fragments included by one menu file, not menus of their own.

`[observed]` The files are grouped by owner: `main` (HUD and the three Pip-Boy pages), `options` (title, pause, load, save, credits), `chargen`, `dialog`, `generic`, and loose service menus at the top level. `prefabs` holds reusable tiles.

`[documented]` A menu file's root declares a `<class>`, a `<stackingtype>` and optionally a `<menufade>`. The class selects the code that updates the menu and handles its input. A class with no matching code opens but does not update or accept input. The stacking type decides whether a click can pass through the menu. The fade is the open/close duration in seconds; a fading menu does not update or accept input.

`[observed]` The shipped XML uses only two stack values: `&no_click_past;` (38 menu roots) and `&does_not_stack;` (4: the HUD, the safe zone, the quick-key wheel and the breath meter). The unused `&click_past;` (101) and `&mixed_menu;` (103) appear only in the public shortcut table; the test page declares none. The inventory, map, stats, repair and item-mod pages declare no stacking type because they are pages of the main-four container.

`[decomp lead: MM/MenuSystem::ResizeMenuByClassArray, MM/MenuSystem::MenuManager_CreateMenuByClass]` `[hypothesis]` The menu-class array has 84 slots, matching class IDs 1001 through 1084. The class constructor table implements 37 of them. The rest of the range is reserved but has no constructor in the original.

### XML and tile model

`[documented]` An element is one of four things, by tag. `menu`, `rect`, `image`, `text`, `nif`, `radial`, `hotrect` (and `window` for mods) is a tile, named by its `name` attribute. `include` inserts another file at that point. `template` stores content to be copied later and is not a tile. Everything else is a trait of the tile it sits in.

`[observed]` The shipped files use 49 `menu`, 406 `rect`, 659 `image`, 399 `text`, 261 `hotrect`, 8 `radial`, 4 `nif` and 85 `template` elements. No shipped file uses `window`.

`[documented]` An `include` names a file under `menus\prefabs\`, not a whole menu. A prefab can be several top-level elements; the included content is inserted where the `include` sits. A `template` is copied by code, usually a list row.

`[documented]` Traits are evaluated top to bottom. If one tile has two traits of the same name, the last one wins. A missing trait takes the type's default, usually zero or an empty string. Changing a trait with a script re-evaluates every trait that copies it.

`[documented]` Position and size traits are `<x>`, `<y>`, `<width>` and `<height>`. `<locus>` makes children relative to the tile instead of the screen. Rendering traits are `<visible>`, `<alpha>` (0–255), `<depth>` (higher draws on top; children default above parents), `<clips>` and `<clipwindow>`, and `<systemcolor>`.

`[documented]` Input traits are `<target>` (the tile reacts to the pointer), `<clicked>` (set to 1 for one frame after a click), `<clicksound>`, `<mouseoversound>` and `<mouseover>` (set to 1 while the pointer is on the tile). A hidden tile cannot be clicked or moused over but can still be changed by script.

`[documented]` Image traits are `<filename>` (relative to the texture root), `<zoom>` (percent; 0 hides, -1 stretches), `<filewidth>` and `<fileheight>` (written by the engine), `<tile>` (repeat the texture), `<cropx>`, `<cropy>` and `<texatlas>`. Text traits are `<string>`, `<red>`, `<green>`, `<blue>`, `<font>` (a `[Fonts]` slot, default 1), `<justify>` (`&left;`, `&center;`, `&right;`), `<wrapwidth>` and `<wraplines>`. `<id>` maps a tile to a menu class's own element index. `<user#>` and names beginning with `_` are custom traits read by code or script.

`[observed]` The shipped files also carry controller and platform traits that are not in the public schema: `_PCButton_*`, `_xbox_button`, `xbuttona` through `xbuttonrs`, `xenon`, `user0` (set to 1 on PS3), and named custom state such as `_CurrentTab`, `_number_of_items`, `_filename_1`, `_hotkeynumber` and `_Heading`.

`[documented]` `&` shortcuts are case-insensitive hardcoded values. `&true;` is 1, `&false;` is 0, `&hudmain;` is system colour 1, `&hudalt;` is 2, `&terminal;` is 3, `&pipboy;` is 4, `&mainmenu;` is 5 and `&system;` is 6. `&xbox;` and `&xenon;` are 1 while a controller is connected. `&widescreen;` is 1 on a widescreen resolution. The controller button shortcuts `&xbuttona;` to `&xbuttonrs;` are 9 to 18. `&pipboymenu;` is menu ID 112.

`[documented]` Operators act on the trait that contains them. `copy` starts from a literal or a source; `add`, `sub`, `mul`, `div` and `mod` combine; `rand` returns an integer in `0..n`; `min` and `max` clamp; `and`, `or`, `not`, `lt`, `lte`, `gt`, `gte`, `eq` and `neq` compare; `onlyif` and `onlyifnot` condition the previous value. `src` can name a tile, or use `me()`, `parent()`, `sibling(name)`, `child(name)`, `screen()` or `globals()`. `io()` is the script bridge: `SetUIFloat` and `SetUIString` write the trait, and the XML reads it.

`[observed]` The shipped files use `copy` 4,295 times, `sub` 1,118, `add` 979, `div` 427, `onlyif` 356, `eq` 220, `mul` 197, `onlyifnot` 97, `and` 73, `gt` 69, `max` 61, `min` 60, `not` 54, `or` 51, `lt` 24, `gte` 13, `lte` 7, `rand` 6, `neq` 5 and `mod` 4. No shipped file uses the trigonometric, logarithmic or bitwise operators that UIO adds. Implementing those as vanilla would be a parity error.

`[documented]` The engine writes back `clicked`, `mouseover`, `filewidth`, `fileheight` and the `_Heading` of compass icons. Script can write any `io()` trait. `GetUIFloat`, `GetUIString`, `SetUIFloat`, `SetUIString`, `DumpTileInfo` and `InjectUIXML` are the script-facing names.

`[hypothesis]` The original parser is more lenient than XML. The shipped files use undeclared entities, fragments, mismatched end tags, a cut-short start tag and a missing quote. Reproducing the original's recovery rules is part of the menu language, not a one-file parser. The format evidence is on [Formats and DLC](formats-dlc.md#ui-xml-and-atlas-index); this page does not repeat it.

## Menu stack and pause gates

**Status: hypothesis.** The stack model below is a decompilation lead. Public documentation fixes only the menu IDs, the menu-mode taxonomy and the pause-menu script rule.

`[documented]` `MenuMode` without a parameter runs whenever the game is not in GameMode. With a parameter it selects a type: 1 is the main four (stats, inventory, map/data and the pages that share the Pip-Boy frame), 2 is any other menu, 3 is the console and 4 is the title-screen main menu added by JIP LN. A specific menu uses its class ID, for example 1002 inventory, 1003 stats, 1004 HUD, 1009 dialogue, 1012 wait/sleep, 1013 pause, 1014 lockpick, 1023 map, 1027 level-up, 1035 repair, 1053 barter, 1055 hacking, 1057 terminal, 1061 item mod, 1077 recipe, 1083 Caravan.

`[documented]` Effect scripts never run their `MenuMode` block while the pause menu is open. The title screen has no menu code of its own; the vanilla title screen reports the HUD, loading and pause IDs, which is why 1004, 1007 and 1013 are all true there.

`[decomp lead: IM/InterfaceManager::PushMenuStackEntry, IM/InterfaceManager::RemoveFromStack, IM/InterfaceManager::GetTopEnterStackEntry]` `[hypothesis]` The menu stack is a fixed array of ten IDs. Index 0 is the bottom entry; a push appends at the first zero slot; a full stack drops the push with a warning. The top is the last non-zero entry. Popping removes every matching entry and shifts the rest down; a pop that empties the stack returns the game to GameMode. Console ID 3 is special: it is moved to index 0 and the old bottom entry is rotated up.

`[decomp lead: IM/InterfaceManager::PushMenuStackEntry]` `[hypothesis]` The first push switches the interface's current mode away from 1 and enables the menu background blend. A message menu (1001) pushed as the first entry does not enable the blend. A message pushed on top of the main four (entry 1) does enable it.

`[decomp lead: IF/Interface::IsInMenuMode]` `[hypothesis]` The interface treats current mode 1 as gameplay and every other mode as menu. This is a different axis from `MenuMode`'s script taxonomy and must not be collapsed into it.

`[decomp lead: IF/Interface::IsTopMenuID, IF/Interface::IsMenuIDVisible]` `[hypothesis]` The main four is a virtual top. When the top entry is the main-four marker (1), the visible page — inventory 1002, stats 1003, map 1023, repair 1035 or item mod 1061 — is treated as the top for input and for script queries. Lockpick 1014 is grouped with the Pip-Boy pages in one visibility branch but is not part of the main four.

### Pause gates

`[decomp lead: IF/Interface::IsGamePaused]` `[hypothesis]` The explicit "is the game paused" query returns true only while the loading menu is visible. This is not the whole pause model; it is a separate query used by systems such as water.

`[decomp lead: M/Main::OnIdle and the gates listed on Runtime]` `[hypothesis]` The simulation passes — scene graph, calendar, actors, scripts, grid cell — run only when the interface is not in menu mode and the paused flag is clear ([Runtime](runtime.md#observable-order)). On that model every open menu stops game time, not only the loading screen. Public observation agrees that opening a menu pauses the world; the Pip-Boy is explicitly a pause screen.

`[documented]` A menu's `menufade` blocks both update and input until the fade completes. This is the only public pause gate that belongs to the menu file itself.

`[documented]` `DisablePlayerControls` can lock seven groups independently: movement (which also disables object activation and parts of the HUD), Pip-Boy (which also disables Wait), fighting, point of view, looking, rollover text and sneaking. `EnablePlayerControls` clears them. A script that locks the Pip-Boy keeps the menu shut even when Tab is pressed.

`[hypothesis]` The console is a menu for input purposes but is not a pause screen. The public console documentation says the console pauses the game; the decompilation's mode check treats it as menu mode. The retail behaviour needs one oracle check with a running clock.

### Pause by menu

| Menu | Pauses the world? | Evidence |
| --- | --- | --- |
| Pip-Boy pages (1002, 1003, 1023, 1035, 1061) | Yes | `[documented: Fallout Wiki, Pip-Boy 3000]` |
| Dialogue (1009) | Yes, by the general menu gate | `[decomp lead]` `[hypothesis]` |
| Container, barter, repair, repair services, recipe, item mod | Yes, by the general menu gate | `[decomp lead]` `[hypothesis]` |
| Lockpick, terminal, hacking, quantity, book, sleep/wait, level-up, chargen, traits, surgery | Yes, by the general menu gate | `[decomp lead]` `[hypothesis]` |
| VATS (1056) | Yes, with its own slowed playback mode | `[decomp lead: HUD/HUDMainMenu_UpdateVisibilityState]` `[hypothesis]` |
| Casino and Caravan minigames | Yes, by the general menu gate | `[decomp lead]` `[hypothesis]` |
| Pause menu (1013) | Yes | `[documented: MenuMode note for effect scripts]` |
| Loading (1007) | Yes | `[decomp lead: IF/Interface::IsGamePaused]` `[hypothesis]` |
| Message (1001) | Yes when modal; a corner message is not a menu | `[hypothesis]` |
| HUD (1004) | No | `[documented: always-on HUD]` |

The per-menu pause set is the largest open parity question on this page. A mod that makes menus real-time toggles the pause state per menu type, which suggests the original does not expose one global switch. `[hypothesis]` The exact set still needs a retail clock check for each menu.

## Input pipeline

### Keyboard and mouse

`[documented]` The keyboard is read by DirectInput scan code, not by Windows virtual-key code. The public scancode table runs `0x01` Escape through `0x58` F12, then navigation keys `0xC7`–`0xD3`, and mouse buttons and wheel as `0x100`–`0x109`.

`[documented]` The default PC bindings:

| Action | Keyboard | Mouse |
| --- | --- | --- |
| Forward / back / strafe left / strafe right | W / S / A / D | — |
| Attack | — | Left |
| Aim or block | Left Alt | Right |
| Activate | E | — |
| Ready or reload (hold to holster) | R | — |
| Sneak | Left Ctrl | — |
| Run | Left Shift | — |
| Always run | Caps Lock | — |
| Auto move | Q | — |
| Jump | Space | — |
| Change view | F | Wheel |
| Pip-Boy (hold for light) | Tab | — |
| Wait | T | — |
| V.A.T.S. (hold to scan) | V | — |
| Hotkeys | 1, 3–8 | — |
| Ammo swap | 2 | — |
| Quick save / quick load | F5 / F9 | — |
| Grab | Z | — |
| Pause | Esc | — |
| Console | `~` | — |

`[documented]` The Gamebryo binding line in the user preferences is one line per control in `[Controls]`, of the form `Name=XXXXXXXX`. `[hypothesis]` The eight hex digits read as a zero byte, a keyboard scancode, a mouse button and a controller button, with `FF` meaning "none"; the sample `Forward=0011FF13` pairs W (`0x11`) with controller button `0x13`, and `Use=00FF0011` pairs the left mouse button with controller button `0x11`. The order of the mouse and controller bytes needs one clean-install check.

`[documented]` Default bindings live in the user preferences; the shipped `Fallout_default.ini` `[Controls]` section holds only `bAlwaysRunByDefault`, `bBackground Mouse` and `bBackground Keyboard`. An implementation cannot read defaults from the install INI.

`[documented]` `[Interface]` fixes key repeat: `fKeyRepeatTime=500` ms before the first repeat and `fKeyRepeatInterval=50` ms between repeats. `[decomp lead: IM/InterfaceManager::GetShouldKeyBeRepeated]` `[hypothesis]` The repeat uses those two settings, a scale factor divides the interval for faster list scrolling, and only the arrow keys, Delete and the four navigation directions are repeatable. A fresh key press resets the repeat timer.

`[decomp lead: IM/KeyboardHandler::HandleKeyEvent]` `[hypothesis]` Before a menu sees a key, the interface translates it into an internal command. Escape is not forwarded as a menu command unless the start menu is loading the main menu. Enter becomes an accept command. Arrow keys, Home, End, Page Up, Page Down and Delete become high-bit commands, and only the arrows and Delete are marked repeatable. Backspace and the printable keys pass through to the active text field.

`[observed]` Mouse acceleration and sensitivity are user preferences: `fForegroundMouseAccelBase`, `fForegroundMouseAccelTop`, `fForegroundMouseBase`, `fForegroundMouseMult`, `fMouseSensitivity`, `bInvertYValues`, `fXenonVertLookSpeed` and `fXenonHorizLookSpeed`. `bBackground Mouse=0` and `bBackground Keyboard=1` decide whether the game reads devices while its window is not foreground.

### Controllers

`[documented]` The default Xbox 360 map:

| Button | Action |
| --- | --- |
| Left stick (click toggles sneak) | Move |
| Right stick (click grabs) | Look, camera, grab |
| A | Activate |
| B | Back; Pip-Boy; hold for light |
| X | Draw, reload, hold to holster |
| Y | Jump |
| Left bumper | First/third person; hold to adjust camera |
| Right bumper | V.A.T.S.; hold to scan |
| Left trigger | Aim or block |
| Right trigger | Attack |
| D-pad | Hotkeys; up changes ammo type |
| Back | Wait |
| Start | Pause |

`[documented]` The PlayStation 3 map is the same set on the Sony pad: Cross activates, Circle is Pip-Boy, Square is ready/reload, Triangle jumps, R1 attacks, L1 aims, R2 is V.A.T.S., L2 changes view, Select waits and Start pauses.

`[decomp lead: M/InputManager::Controls_SetDeviceRange, M/InputManager::Controls_SetDeviceDeadzone]` `[hypothesis]` DirectInput devices are opened with a -100 to 100 axis range and a 10 percent deadzone (`0.1` scaled by 10,000 into the device property). This is the stick deadzone for movement and look, not the menu deadzone.

`[decomp lead: IM/InterfaceManager::SetDeadZoneAbs, IM/InterfaceManager::GetDeadZoneAbs]` `[hypothesis]` Menu navigation has its own stick deadzone and a separate mouse deadzone. `iXenonMenuStickDeadZone` initialises to 20,000; its scale is not established. `fXenonMenuStickSpeed`, `fXenonMenuStickSpeedMaxMod`, `fXenonMenuStickSpeedPlayerRotMod` and `fXenonMenuDpadRepeatSpeed` tune menu cursor speed and D-pad repeat. None of these appears in the shipped INI, so they are code defaults or console settings.

`[hypothesis]` The menu deadzone is probably applied radially to the stick vector, then the remaining magnitude drives cursor speed. A square deadzone, a per-axis deadzone or a different scale would change menu feel and must be checked against the retail game.

`[documented]` `bDisable360Controller=1` in the user preferences disables the pad. `bGamePadRumble=1` enables vibration.

### Hotkeys

`[documented]` The player has seven hotkey slots on PC. Keys 1 and 3 through 8 select them; 2 is reserved for ammo swap. Holding a number key while clicking an inventory item assigns it. The Pip-Boy shows the assigned item's icon and count.

`[documented]` The same seven slots are the D-pad on console. The HUD draws a wheel while a hotkey is being assigned, and the item under the pointer is assigned on click. Menu changes while the wheel is open do not cancel the assignment.

`[decomp lead: HK/HotkeyWheelDisplay, IM/InterfaceManager::GetShouldKeyBeRepeated]` `[hypothesis]` The wheel has eight tile slots, one per D-pad direction and face-button combination, and stores the last highlighted index. On PC the ammo-swap slot is not assignable, which leaves seven usable slots. Holding an arrow key while the wheel is open moves the highlight; the assignment happens on the click or accept command.

## HUD, reticle and compass

`[documented]` The HUD is the `HUDMainMenu` menu (1004). The menu object is persistent, does not block clicks and is shown only in the gameplay HUD modes. Its parts are the action points, hit points, radiation meter, enemy health, quest reminder, region/location, reticle, sneak meter, messages, info/rollover, subtitles, hotkeys, XP meter, breath meter, explosive positioning, crippled-limb indicator and hardcore status. The public HUD visibility flags assign each part one bit: AP `0x1`, HP `0x2`, radiation `0x4`, enemy health `0x8`, quest reminder `0x10`, region `0x20`, reticle `0x40`, sneak `0x80`, messages `0x100`, info `0x200`, subtitles `0x400`, hotkeys `0x800`, XP `0x1000`, breath `0x2000`, explosive positioning `0x4000`, crippled limbs `0x8000`, hardcore `0x10000`.

`[observed]` The HUD XML names the same parts: `ActionPoints`, `HitPoints`, `SneakMeter`, `ReticleCenter`, `EnemyHealth`, `QuestReminder`, `QuestStages`, `QuestAdded`, `Messages`, `Subtitles`, `Info`, `Hokeys`, `Region_Location`, `XPMeter`, `RadiationMeter`, `BreathMeter`, `Explosive_positioning_rect`, `crippled_limb_indicator`, `AmmoTypeLabel`, `HardcoreMode`, `DDTIcon`, `DDTIconAP`, `DDTIconEnemy` and `DDTIconEnemyAP`.

`[observed]` The compass is built from the `HUDTemplates.xml` templates `template_compass_window`, `template_compass_icon_group`, `template_compass_icon`, `template_compass_icon_quest`, `template_compass_icon_player`, `template_compass_icon_marker`, `template_compass_npc_icon_group` and `compass_npc_icon`. The icon prefab sets `_Heading` in compass pixels; code writes it each frame.

`[documented]` The compass strip shows the player's heading, quest markers, discovered and undiscovered locations, and hostile or non-hostile actors. The HUD's detection list supplies compass targets; the public functions `GetCompassTargets`, `GetCompassHostiles`, `GetNumCompassHostiles` and `GetNearestCompassHostile*` expose that list to scripts. Distinct marker pictures exist for quest targets, the player, landmarks and NPCs.

`[decomp lead: HUD/CompassHUD::UpdateCompassMarkers, HUD/HUDMainMenu_DoIdle]` `[hypothesis]` The compass is updated every idle, while several HUD parts are throttled to a 200 ms cadence. Compass marker slots are pooled; a marker outside the visible arc is hidden. The strip uses 1,024 pixels per full turn and the heading anchor is 148 pixels.

`[decomp lead: HUD/HUDMainMenu_UpdateVisibilityState]` `[hypothesis]` HUD visibility is a per-mode bitmask, then masked by the user's HUD settings. The reported modes and masks are:

| HUD mode | Visible flags | What it is |
| --- | --- | --- |
| 2 run-and-gun | `0x1FFFF` (all) | Normal gameplay |
| 3 Pip-Boy or lockpick | `0x100` (messages) | Any of 1002, 1003, 1014, 1023, 1035, 1061 on top |
| 4 start | 0 | Start/pause menu |
| 5 loading | 0 | Loading screen |
| 6 dialogue | `0x1110` (XP, messages, quest reminder) | Dialogue menu |
| 7 V.A.T.S. | `0x100` (messages) | V.A.T.S. targeting |
| 8 V.A.T.S. playback | `0x108` (enemy health, messages) | Attack playback |
| 9 container | `0x1000` (XP) | Container menu |
| 10 sit/sleep animation | `0x11DBF` | Sit or sleep transition |
| 11 sit/sleep | `0x11FFF` | Wait/sleep menu |
| 12 movement disabled | `0x1514` (XP, subtitles, messages, quest reminder, radiation) | Script lock |
| 13 Pip-Boy disabled | `0x1FFFF` | Script lock |
| 14 chargen | 0 | Character creation |
| 15 hacking | `0x1010` (XP, quest reminder) | Hacking minigame |
| 16 terminal | `0x1010` (XP, quest reminder) | Terminal page |
| 17 message menu | 0 | Modal message |
| 18 SPECIAL book | 0 | Book menu |
| 19 Love Tester | 0 | Love Tester |
| 20 vanity | `0x1FFFF` | Vanity camera |
| 21 auto vanity | 0 | Automatic vanity |
| 22 iron sights | `0x1FFFF`, reticle cleared | Aiming |
| 23 sniper scope | `0x8` (enemy health) | Scope overlay |
| 24 movie | 0 | Movie playback |
| 25 casino game | 0 | Casino and Caravan menus |

`[hypothesis]` The retail masks may differ in detail, especially modes 10–12 and the reticle clear in iron sights. Confirm each against a retail capture before treating it as a requirement.

`[documented]` HUD layout is anchored to the safe zone from `[Interface]`: `iSafeZoneXWide`, `iSafeZoneYWide`, `iSafeZoneX` and `iSafeZoneY` default to 15. HUD opacity is `fHudOpacity` in the user preferences. HUD and Pip-Boy colours are `uHUDColor` and `uPipboyColor`, with `iSystemColor*` defaults in the INI.

`[documented]` The reticle is the centre crosshair, replaced by a scope overlay when aiming a scoped weapon. The activation prompt and rollover text are the `Info` tile. A targeted actor's health appears in `EnemyHealth`. The crosshair can be disabled with `bCrossHair=0`; `bDisableDynamicCrosshair=1` stops it widening with movement.

`[decomp lead: HUD/HUDMainMenu_DoIdle]` `[hypothesis]` The HUD updates ammo, actor-value meters, breath and sneak on the idle. Detail text and damage-threshold icons have their own short timers (about one second). Quest objectives are queued and displayed in priority order, not immediately.

## Pip-Boy

`[documented]` Tab opens and closes the Pip-Boy. Holding Tab turns the Pip-Boy light on and off. The Pip-Boy is a pause screen: time does not pass while it is open, and saving is disabled from inside it.

`[documented]` `GetPipBoyMode` reports 0 closed, 1 and 2 opening, 3 open, 4 and 5 closing. `[hypothesis]` Input during opening or closing is not normal menu input; only the open state accepts the Pip-Boy's own controls.

`[decomp lead: IM/InterfaceManager::UpdatePipboyWaiver]` `[hypothesis]` The Pip-Boy is a five-state machine of closed, opening, open, closing and finished. Opening pushes the main-four marker (1) and starts the arm animation; the menu is not interactive until the animation reaches its open state. Closing pops the marker only after the arm animation and the light update finish. A queued callback can fire when the Pip-Boy finishes opening.

`[documented]` The Pip-Boy has three sections, each a tab line:

| Section | Pages | Menu |
| --- | --- | --- |
| STATS | Status, S.P.E.C.I.A.L., Skills, Perks, General | 1003 `StatsMenu` |
| ITEMS | Weapons, Apparel, Aid, Misc, Ammo | 1002 `InventoryMenu` |
| DATA | Quests, Challenges, Notes, Radio, local and world map | 1023 `MapMenu` |

`[hypothesis]` F1, F2 and F3 open the Pip-Boy directly on Stats, Items and Data. Community control lists report the keys; the manual does not, so confirm against retail.

`[documented]` The tab line is built in code from `TabButtonTemplate`; the page body uses the `_CurrentTab` custom trait. The Stats header shows LVL, HP, AP and XP. The Items header shows WG, HP, DT, DR and Caps. The Data header shows location and date/time. The General page toggles between Reputation and the statistics list with X.

`[documented]` Item controls in the Pip-Boy: left click equips, unequips or uses the selected item; right click drops it; R repairs it; X opens the weapon-mod page; 1 and 3–8 assign a hotkey. Up/Down, the wheel or the scrollbar move the list. Left/Right arrows or the filter arrows change the category (All, Weapons, Apparel, Aid, Misc, Ammo).

`[observed]` The Pip-Boy page XML carries the parts: `IM_Tabline`, `IM_InventoryList`, `IM_ItemInfoRect`, `IM_ItemIcon`, `IM_EquipItemMarker`, `IM_HotKeyWheel`, `IM_HotKeyText`, `IM_HotkeyIcon`, `IM_CompassRose`, and the button hints `IM_EquipButton`, `IM_DropButton`, `IM_RepairButton`, `IM_HotkeyButton`, `IM_ModButton`, `IM_CancelButton`. The Stats page carries `stats_status_container`, the CND/RAD/EFF/H2O/FOD/SLP buttons, the limb meters and the radiation/hunger/sleep containers. The Data page carries `MM_LocalMap_ClipWindow`, `MM_WorldMap_ClipWindow`, the quest/challenge/note/radio lists, the map-marker templates and the radio waveform.

`[observed]` The radio page has its own list and an audio meter: `MM_RadioStationList`, `MM_DataAudioInfo`, `MM_AudioTimeRemaining`, `MM_AudioMeterBorder`, `MM_AudioMeterMarker`, `MM_WaveformRect`, `MM_WaveformMeterHoriz`, `MM_WaveformMeterVert`, `MM_WaveformCenterLine` and `MM_Waveform`.

`[hypothesis]` The Data tab's Challenges list is the challenge log that grants challenge perks; it is not the same page as the Stats General statistics list. Both can show progress, but they are separate lists in the XML.

## The menu catalogue

`[observed]` Every shipped menu root, its class and its stacking type. `[hypothesis]` "Page" means a menu file with no numeric class in the public class table; it is opened as a child page or overlay rather than as a stack class.

| File | Menu | Class | Stacking | Role |
| --- | --- | --- | --- | --- |
| `main\hud_main_menu.xml` | `HUDMainMenu` | 1004 | does_not_stack | Always-on HUD |
| `main\inventory_menu.xml` | `InventoryMenu` | 1002 | — (main four) | Pip-Boy Items |
| `main\stats_menu.xml` | `StatsMenu` | 1003 | — (main four) | Pip-Boy Stats |
| `main\map_menu.xml` | `MapMenu` | 1023 | — (main four) | Pip-Boy Data and map |
| `main\quickkeys_menu.xml` | `QuickKeysMenu` | page | does_not_stack | Hotkey wheel |
| `main\safe_zone.xml` | `HUDSafeZone` | page | does_not_stack | Safe-zone guide |
| `breath_meter_menu.xml` | `BreathMenu` | page | does_not_stack | Underwater breath meter |
| `barter_menu.xml` | `BarterMenu` | 1053 | no_click_past | Buy, sell and trade |
| `container_menu.xml` | `ContainerMenu` | 1008 | no_click_past | Two-list container |
| `repair_menu.xml` | `RepairMenu` | 1035 | — (main four) | Player repair |
| `repair_services_menu.xml` | `RepairServicesMenu` | 1058 | no_click_past | Vendor repair |
| `recipe_menu.xml` | `RecipeMenu` | 1077 | no_click_past | Crafting |
| `item_mod_menu.xml` | `ItemModMenu` | 1061 | — (main four) | Weapon mods |
| `quantity_menu.xml` | `QuantityMenu` | 1016 | no_click_past | Amount picker |
| `book_menu.xml` | `BookMenu` | 1026 | no_click_past | Notes and books |
| `message_menu.xml` | `MessageMenu` | 1001 | no_click_past | Modal message |
| `tutorial_menu.xml` | `TutorialMenu` | 1059 | no_click_past | VDSG help page |
| `sleep_wait_menu.xml` | `SleepWaitMenu` | 1012 | no_click_past | Wait and sleep |
| `levelup_menu.xml` | `LevelUpMenu` | 1027 | no_click_past | Skills and perks |
| `trait_menu.xml` | `TraitMenu` | 1084 | no_click_past | Trait respec |
| `trait_select_menu.xml` | `TraitSelectMenu` | 1076 | no_click_past | Character traits |
| `surgerymenu.xml` | `SurgeryMenu` | 1054 | no_click_past | Implants and surgery |
| `reputation_menu.xml` | `ReputationMenu` | page | — | Faction reputation |
| `select_menu.xml` | `SelectMenu` | page | no_click_past | Generic list picker |
| `chargen\char_gen_menu.xml` | `CharGenMenu` | 1048 | no_click_past | Character creation |
| `chargen\race_sex_menu.xml` | `RaceSexMenu` | 1036 | no_click_past | Race, sex and face |
| `chargen\specialbookmenu.xml` | `SPECIALBookMenu` | 1060 | no_click_past | You're SPECIAL! book |
| `chargen\love_tester_menu.xml` | `LoveTesterMenu` | 1074 | no_click_past | Love Tester |
| `companion_wheel_menu.xml` | `CompanionWheelMenu` | 1075 | no_click_past | Companion commands |
| `vats_menu.xml` | `VATSMenu` | 1056 | no_click_past | V.A.T.S. targeting |
| `computers_menu.xml` | `ComputersMenu` | 1057 | no_click_past | Terminal pages |
| `hacking_menu.xml` | `HackingMenu` | 1055 | no_click_past | Password minigame |
| `lockpick_menu.xml` | `LockPickMenu` | 1014 | no_click_past | Lockpick minigame |
| `dialog\dialog_menu.xml` | `DialogMenu` | 1009 | no_click_past | Conversation |
| `dialog\texteditmenu.xml` | `TextEditMenu` | 1051 | no_click_past | Text entry |
| `black_jack_menu.xml` | `BlackJackMenu` | 1081 | no_click_past | Blackjack |
| `roulette_menu.xml` | `RouletteMenu` | 1082 | no_click_past | Roulette |
| `slot_machine_menu.xml` | `SlotMachineMenu` | 1080 | no_click_past | Slots |
| `caravan_menu.xml` | `CaravanMenu` | 1083 | no_click_past | Caravan host |
| `caravan_bet_menu.xml` | (fragment) | — | — | Caravan betting |
| `caravan_builddeck_menu.xml` | (fragment) | — | — | Caravan deck |
| `caravan_game_menu.xml` | (fragment) | — | — | Caravan table |
| `caravan_results_menu.xml` | (fragment) | — | — | Caravan result |
| `options\start_menu.xml` | `StartMenu` | 1013 | no_click_past | Title and pause shell |
| `options\main_menu.xml` | `MainMenu` | page | no_click_past | Title page |
| `options\pause_menu.xml` | `PauseMenu` | page | no_click_past | In-game pause page |
| `options\load_menu.xml` | `LoadGameMenu` | page | no_click_past | Load list |
| `options\save_menu.xml` | `SaveGameMenu` | page | no_click_past | Save list |
| `options\credits_menu.xml` | `CreditsMenu` | 1047 | no_click_past | Credits |
| `loading_menu.xml` | `LoadingMenu` | 1007 | no_click_past | Loading screen |
| `generic\quest_added.xml` | `QuestAddedMenu` | page (generic) | no_click_past | Quest-added popup |
| `generic\skill_perk.xml` | `SkillPerkMenu` | page (generic) | no_click_past | Skill/perk popup |
| `generic\test_menu.xml` | `GenericTestMenu` | page (generic) | none | Test page |

`[documented]` The public menu taxonomy gives both the title screen and the in-game pause the class 1013. `[hypothesis]` The shipped title, pause, load and save files declare their own root classes (`MainMenu`, `PauseMenu`, `LoadGameMenu`, `SaveGameMenu`) and are treated as pages of the `StartMenu` shell. The settings pages (Audio, Video, Gameplay) also belong to the shell; the public class table lists 1017, 1018 and 1020, but the constructor table has no separate class for them.

`[documented]` A generic menu (class 2) is any menu that is not the main four, the console or the title screen. `[hypothesis]` The quest-added and skill/perk popups are generic pages.

## Common service menus

`[documented]` The inventory, container and barter lists share the `list_box.xml` and `list_box_template.xml` model: a scrollable list with a selection marker, an icon, a label, an optional count and a nearby info panel. The wheel, Up/Down and the scrollbar scroll it. The filter arrows switch category.

`[documented]` The container screen puts the player's inventory on the left and the target's on the right. Left or right trigger (or the left/right focus rectangles) switches lists. Left click moves the selected item one way or the other. The filter arrows filter the list; A takes everything. E closes the container. An owned container shows red rollover text and taking from it is stealing.

`[documented]` Barter uses the same two-list shape with a caps flow arrow between them. Moving an item automatically moves caps in the opposite direction. A dark arrow means at least one side cannot afford the transaction. The player cannot accept a deal that leaves them short; the merchant is allowed to end up short, which gives items away. Barter skill and the merchant's Barter skill set the prices.

`[observed]` The barter XML adds `BM_CapsFlow`, `BM_CapsFlowIcon`, `BM_TransactionAmount` and `BM_CapsLabel` to the two lists and their filter arrows. The container XML adds `CM_ArrowIcon`, `CM_TakeAllButton` and `CM_ExitButton`.

`[documented]` Repair compares the selected item's condition with a repair source or with the player's skill. The menu shows the current and post-repair health and the stat change, and consumes the source. Repair services does the same for a vendor, with a caps price and a Repair All button.

`[observed]` `RepairMenu` contains `RM_RepairList`, `RM_CompareRect`, `RM_BrokenItemHealth`, `RM_BrokenItemHealthMeter`, `RM_BrokenItemStat`, `RM_FixedItemHealth`, `RM_FixedItemHealthMeter`, `RM_FixedItemStat`, `RM_HealthImprovementText`, `RM_StatImprovementText`, `RM_RepairButton` and `RM_CancelButton`. `RepairServicesMenu` adds `RSM_VendorSkillLabel`, `RSM_CapsLabel`, `RSM_RepairCostText`, `RSM_EmptyRepairListText`, `RSM_RepairAllButton` and `RSM_DoneButton`.

`[documented]` The recipe menu is typed by workstation: workbench, reloading bench, campfire and so on. The current category comes from `GetRecipeMenuCategory`; the selected recipe comes from `GetRecipeMenuSelection`. The menu filters the recipe list, shows the ingredients and the required skill, and makes the selected item.

`[observed]` `RecipeMenu` contains `RM_Items_InventoryList`, the left and right filter arrows, `RM_ItemsTitle`, `RM_Items_IngredientList`, `RM_SkillRequirementHeader`, `RM_SkillRequirement`, `RM_MadeAtVariable`, `RM_ItemIcon`, `RM_ItemData`, `RM_ButtonX` and `RM_ButtonB`.

`[documented]` The item-mod menu lists the mods that fit the selected weapon or armour, compares the item's current and modified health and stats, and attaches the chosen mod. A weapon with no free slot cannot take a mod.

`[observed]` `ItemModMenu` contains `IMM_ItemModList`, `IMM_ItemName`, `IMM_ItemIcon`, `IMM_ModDesc`, `IMM_CompareRect`, `IMM_ItemHealth`, `IMM_ItemHealthMeter`, `IMM_ItemStat`, `IMM_HealthImprovementText`, `IMM_StatImprovementText`, `IMM_ItemModButton` and `IMM_CancelButton`.

`[documented]` The quantity menu appears when a transaction needs an amount rather than a single item. Left and right change the number; accept confirms. `[hypothesis]` It belongs to the menu that opened it and must not outlive it.

## Terminals, hacking, lockpicking and the minigames

### Terminal

`[documented]` A terminal opens the computer screen with welcome text and a list of menu items. Seven or eight items fit; extra items overlap the input bar or are cut off, and the game does not paginate them. A submenu is another terminal page and automatically gets a Back item. An item can show a note, add a note, run a result script or force a redraw. Terminal level (Very Easy to Very Hard) sets the hacking word count and length.

`[observed]` `ComputersMenu` contains `computers_intro_welcome`, `computers_intro_logon`, `computers_intro_enterpw`, `computers_intro_pwdisplay`, `computers_header1`, `computers_header2`, `computers_server`, `computers_welcome`, `computers_file_directory`, `computers_result_prompt`, `computers_result_text` and the `computers_file_template` row.

### Hacking

`[documented]` Hacking is a word-guessing minigame. One word is the password; the rest are decoys of the same length. A wrong guess reports how many letters are in the same position as the password. Four wrong guesses lock the terminal permanently, unless the Computer Whiz perk grants one more attempt. Bracket pairs `()`, `[]`, `{}` and `<>` remove duds or restore attempts. Difficulty sets word length and the Science requirement: Very Easy 15, Easy 25, Average 50, Hard 75, Very Hard 100.

`[observed]` `HackingMenu` contains `hacking_password_file_rect`, `hacking_password_file_target`, `hacking_password_log_rect`, `hacking_password_log_entry`, `hacking_floating_text`, `hacking_floating_text_2`, `hacking_locked_message_text_1`, `hacking_locked_message_text_2`, `hacking_guess_block` and the intro/password templates.

`[hypothesis]` The word list, the bracket placement and the dud/attempt reward are random per open. The public rule does not state the generator or the exact distribution; parity needs an oracle check of the retail generator if the interface is to match word for word.

### Lockpicking

`[documented]` The lockpick menu exposes the pick angle, the lock level and the player's Lockpick skill. The player rotates the bobby pin and applies torque. The further the lock turns before binding, the closer the pin is to the sweet spot. A full 90-degree turn opens the lock. Torque outside the sweet spot damages the pin; a broken pin must be replaced. Exiting and re-entering resets the sweet spot. Force Lock skips the minigame and can break the lock permanently. Lock difficulty requires Lockpick 0, 25, 50, 75 or 100.

`[observed]` `LockPickMenu` contains `LPM_SkillValue`, `LPM_PickCountValue`, `LPM_LevelValue`, `LPM_Tweak_SweetSpotValue`, `LPM_Tweak_ConcentricValue`, `LPM_DetectArea`, `LPM_DetectMeter`, `LPM_DetectArrow`, `LPM_SweetSpot`, `LPM_ForceLockButton`, `LPM_ExitButton`, `LPM_StatusText` and `LPM_PickHealthText`. The public control hints are F for Force Lock and E for Exit.

`[hypothesis]` The detection meter is the turned angle, and the sweet-spot marker is drawn at the current pin angle. The exact mapping from pin angle to visible meter and the pin-damage rate per unit of torque are not public.

### Casino

`[documented]` Blackjack, roulette and slots are activated from the world with E. Blackjack is bet with E/Q to raise or lower and S for maximum, W to place. F hits, R stays, S surrenders for half, E splits identical cards and Q switches hands; double down doubles the bet for one card. Roulette places chips with E/Q and W, up to ten bets per spin, and S spins. Slots raise or lower the bet with E/Q, S selects maximum, W spins and F shows the payout list. Casino outcomes depend on Luck, and a casino may require chips rather than caps.

`[observed]` `BlackJackMenu` carries `BJM_Hit`, `BJM_Double_Deal`, `BJM_Split_IncreaseBet`, `BJM_Switch_DecreaseBet`, `BJM_Surrender_MaxBet`, `BJM_Stay_Exit`, `BJM_StatusText`, `BJM_CurrentBetDisplay`, `BJM_ChipsDisplay` and `BJM_TotalEarningsValue`. `RouletteMenu` carries `ROM_PlaceBet`, `ROM_RemoveBet`, `ROM_FinishBet`, `ROM_DecreaseBet`, `ROM_IncreaseBet`, `ROM_ExitButton` and `ROM_StatusText`. `SlotMachineMenu` carries `SMM_Spin`, `SMM_IncreaseBet`, `SMM_DecreaseBet`, `SMM_PayoutList`, `SMM_BetMax`, `SMM_ExitButton` and `SMM_StatusText`.

### Caravan

`[documented]` Caravan is one menu with four screens: bet, build deck, play and result. The bet screen shows the opponent's bid, the player's current ante and total funds, with Auto Match, Raise, Accept and Exit. The deck screen shows the active deck on top and all owned cards below, with Add, Remove, Randomize and Play. A deck needs at least 30 cards and cannot duplicate a card from the same set. The play screen has three caravans per side; the player navigates the board, selects a card, places it, discards or forfeits. The result screen settles the pot.

`[documented]` The manual's Caravan controls: arrow keys navigate, W confirms or places, Q discards the selected card, E selects a stack to discard, R cancels or forfeits, and F leaves the betting screen. The official rules add that each caravan must be built in ascending or descending order and must total 21–26 to sell; two sold caravans win the game.

`[observed]` `CaravanMenu` is a shell with one `NOGLOW_BRANCH` that includes the four fragments. `caravan_bet_menu.xml` has `CBM_NPCBetValue`, `CBM_PlayerBetValue`, `CBM_TotalFundsValue`, `CBM_AutoMatchButton`, `CBM_RaiseButton`, `CBM_AcceptButton` and `CBM_ExitButton`. `caravan_builddeck_menu.xml` has `CDM_CardsInDeckValue`, `CDM_TotalCardsValue`, `CDM_CaravanDeckButton`, `CDM_AllCardsButton`, `CDM_AddButton`, `CDM_RemoveButton` and `CDM_PlayButton`. The game and result fragments provide only a main rectangle; the cards and board are drawn by code.

`[hypothesis]` The Caravan board is one interactive surface with a code-driven cursor, not a set of XML `hotrect`s. That is why the shipped game and result fragments have no named controls: the menu code owns the whole board, as the file's own comment says.

### Other modal menus

`[documented]` Dialogue lists the speaker's name and the player's choices. The selected choice is framed and can be dimmed when its condition fails. Up/Down or the wheel scrolls; left click, Enter or the accept button chooses; Esc, right click or the back button leaves when the conversation allows it. Subtitles are the `Subtitles` HUD tile, not the dialogue list.

`[documented]` V.A.T.S. slows or pauses the world, lists the target's body parts with a hit chance and AP cost, and queues one or more attacks. Left click or the accept button queues; the target is switched with the look input; right click or the back button cancels. The queued attacks play back in the V.A.T.S. playback HUD mode.

`[documented]` Wait and sleep choose an hour count on a slider. Accept passes the hours; cancel stops. Sleep also restores the player and can be interrupted. The wait menu is disabled when the Pip-Boy is disabled.

`[documented]` A book or note opens `BookMenu` with pages. Next and previous move through the pages; close returns to the previous menu. A holotape uses the same page shape with audio controls.

`[documented]` Surgery lists the available implants and their caps price. The player buys one if they have the caps and a free implant slot; the operation applies and the menu closes. The Companion Wheel is a radial command wheel, not a list: each direction is a command such as wait, follow, ranged or melee.

`[hypothesis]` The reputation and select pages are read-only lists opened from the Pip-Boy or a script. The select page returns the chosen index to its caller; the reputation page has no verb beyond scrolling.

## Character creation and level-up

`[documented]` Character creation is the quest `Ain't That a Kick in the Head`. The player sets name, race, sex and face; spends a pool of 40 SPECIAL points; tags three skills for +15 each; and chooses up to two traits. The Vit-o-matic Vigor Tester is the SPECIAL allocation device; the word-association and Rorschach tests set the tag skills; the medical questionnaire offers the traits.

`[observed]` The creation flow touches three menu files. `RaceSexMenu` (1036) contains `RSM_Face_Grab`, the list and slider templates, the face sliders and Back/Next. `CharGenMenu` (1048) contains `CGM_ItemList`, `CGM_Attribute`, `CGM_SelectItem`, `CGM_PointCounter`, `CGM_ResetButton` and `CGM_DoneButton`. `TraitSelectMenu` (1076) contains the trait buttons, checkmark and Done. A fourth file, `SPECIALBookMenu` (1060), is the in-world You're SPECIAL! book, a separate object, not the creation screen.

`[hypothesis]` `CharGenMenu` owns both the SPECIAL allocation and the tag-skill page. `RaceSexMenu` is the first page, `CharGenMenu` follows, and `TraitSelectMenu` comes last. The exact page order and which page owns the name field need a retail play-through check.

`[documented]` Level-up opens after enough XP. The player distributes skill points and, on even levels, chooses one perk. Skill points per level are `10 + floor(Intelligence / 2)`, with the half point from odd Intelligence paid on the next level. The level cap is 30, raised by 5 by each of the four story add-ons.

`[observed]` `LevelUpMenu` contains the skill list (`LUM_SkillList`, `LUM_SkillTemplate`, `LUM_SkillItem`, the left/right arrows and the point counter) and the perk list (`LUM_PerkList`, `LUM_PerkTemplate`, `LUM_Perk`). The buttons are `LUM_ResetButton`, `LUM_ContinueButton` and `LUM_BackButton`. `TraitMenu` reuses the same `LUM_` tiles for the trait respec page.

`[hypothesis]` The level-up menu is one menu with two internal pages, not two stack entries. The timing of when spent skill points become visible to perk requirements is not documented and needs an oracle check.

## Notifications

`[documented]` There are four visible notification shapes:

| Shape | Where | Content | Lifetime |
| --- | --- | --- | --- |
| Corner message | Top-left, with an icon | Item added/removed, critical hit, crippled limb, and similar | Default 2.0 s; queues |
| HUD message | The `Messages` tile | Short message on the HUD | Default 2.0 s |
| Modal message | `MessageMenu` (1001) | Title, icon, body and buttons | Until answered |
| Tutorial page | `TutorialMenu` (1059) | VDSG-styled help page | Until closed |

The 2.0 s lifetimes and the corner queue are documented; the modal and tutorial lifetimes are `[hypothesis]`.

`[documented]` `GetDefaultMessageTime` returns 2.0 s. `GetNumQueuedCornerMessages` counts the corner queue including the message currently showing. `ClearMessageQueue` empties it. A corner message has an icon; the queue is ordered and only one shows at a time.

`[documented]` Quest starts use the dedicated `QuestAddedMenu` popup with the quest name, date, divider and icon. Skill and perk gains use `SkillPerkMenu` with an icon, description and OK button. The XP meter fills in the HUD and the level-up menu opens when the threshold is reached.

`[observed]` `QuestAddedMenu` contains `qadd_background`, `qadd_quest_message`, `qadd_divider`, `qadd_quest_name`, `qadd_quest_date`, `map_item_body`, `map_log_item_icon`, `qadd_button` and `qadd_button_2`. `SkillPerkMenu` contains `skillperk_background`, `skill_icon`, `skillperk_description` and `skillperk_ok_button`.

`[hypothesis]` The corner queue is strictly first-in, first-out and does not coalesce duplicates. The public API exposes the count and a clear but not the order; a retail capture with two rapid pickups would settle it.

## Parity requirements

The following are the behaviours this page treats as required for full parity. Each needs the oracle check named beside it.

1. Read the shipped menu XML with the original's lenient recovery rules, not a strict XML parser. `[hypothesis]`
2. Build tiles from `menu`, `rect`, `image`, `text`, `nif`, `radial`, `hotrect`, `include` and `template`, with the full trait and operator set the shipped files use. `[documented]`
3. Resolve `&` entities and `src` forms, and expose `io()` to script. `[documented]`
4. Keep the 84-slot class range and the 37 implemented menu classes. `[decomp lead]` `[hypothesis]`
5. Reproduce the ten-entry menu stack, the main-four virtual top and the console rotation. `[decomp lead]` `[hypothesis]`
6. Pause the world for the menus the original pauses, and not for the HUD. The per-menu set is open. `[hypothesis]`
7. Reproduce the HUD visibility bitmask per mode and the user-settings mask. `[decomp lead]` `[hypothesis]`
8. Draw the HUD parts, reticle, compass and activation prompt from the shipped tiles and code-driven state. `[documented]` `[observed]`
9. Reproduce the Pip-Boy open/close animation and its input gate, the three sections, the direct F1/F2/F3 keys and the seven hotkeys. `[documented]` `[hypothesis]`
10. Reproduce the shared list-box behaviour and the per-menu verbs for inventory, container, barter, repair, recipe and item mod. `[documented]`
11. Reproduce terminal pages, hacking attempts and bracket rewards, lockpick angle and pin damage, and the four Caravan screens. `[documented]`
12. Reproduce character creation and the two-page level-up flow. `[documented]`
13. Reproduce the notification shapes, the 2.0 s default and the corner queue. `[documented]`
14. Read DirectInput scancodes and the `[Controls]` binding lines, apply the deadzones and repeats, and route keys and pad buttons to the frontmost menu. `[documented]` `[decomp lead]`

## Open decisions

1. What is the exact per-menu pause set? The general menu gate says every menu, but the Pip-Boy, dialogue, container and minigames may differ in the retail build. One retail clock check per menu settles it.
2. Is the menu stack really ten entries, and what happens on overflow? The warning and drop behaviour are a decompilation lead.
3. Does the console pause the world? Public console documentation and the menu-mode lead disagree in emphasis.
4. Which menu class owns the title screen, the pause page and the settings pages? The public table lists 1013, 1017, 1018 and 1020; the constructor table implements only 1013.
5. What are the real HUD visibility masks for modes 10–12, and does iron sights clear the reticle bit? The reported mask is a decompilation lead.
6. What is the scale of `iXenonMenuStickDeadZone=20000`, and is the menu deadzone radial or per-axis?
7. Which byte of a `[Controls]` line is the mouse button and which is the controller button? A clean install with one remap settles the order.
8. What are the true default bindings before the user changes them? The shipped INI does not hold them.
9. Does the hotkey wheel expose seven or eight assignable slots on PC, and when exactly does an assignment commit?
10. Does `menufade` block update as well as input, and does a fade pause the script `MenuMode` blocks?
11. How are hacking words, brackets and duds generated? The public rule does not fix the generator.
12. What is the corner-message ordering and duplicate policy?
13. In character creation, which page owns the name field, and is the order Race/Sex, SPECIAL, Tags, Traits?
14. Does level-up write skill points before perk requirements are evaluated, and does Back undo them?

## Sources

Decompilation leads (non-authoritative; unit paths relative to its source root). These names locate leads only; none is a name to copy into code:

- `fallout/interface/interfacemanager.cpp` — `InterfaceManager::PushMenuStackEntry`, `RemoveFromStack`, `GetTopEnterStackEntry`, `GetMenuStackEntry`, `IsInterfaceMenuActive`, `AddMenuStackEntry`, `GetGamepadInput`, `HandleGamepadButton`, `UpdatePipboyWaiver`, `GetShouldKeyBeRepeated`, `KeyboardHandler::HandleKeyEvent`, `SetDeadZoneAbs`, `GetDeadZoneAbs`, `SetMenuDeadZone`.
- `fallout/interface/interface.cpp` — `Interface::IsInMenuMode`, `IsTopMenuID`, `IsMenuIDVisible`, `IsInPipboyMenu`, `IsPipboyOpening`, `IsGamePaused`, `IsAnyMenuOpen`.
- `fallout/interface/menumanager.cpp` — `MenuSystem::ResizeMenuByClassArray`, `MenuManager::CreateMenuByClass`.
- `fallout/interface/menus/hudmainmenu.cpp` — `HUDMainMenu_UpdateVisibilityState`, `HUDMainMenu_DoIdle`, `HUDMainMenu_UpdateCompass`, `CompassHUD::UpdateCompassMarkers`, `HUDMainMenu_UpdateAmmoHUD`, `HUDMainMenu_UpdateQuestNotification`.
- `fallout/interface/hotkeyswheel.cpp` — `HotkeyWheelDisplay` wheel update and input.
- `fallout/misc/main.cpp` — `InputManager::Controls_SetDeviceRange`, `Controls_SetDeviceDeadzone`, `DIEnumDevicesCallback`, the frame gates that consume menu state.
- `include/layout_support_rtti2_bgssaveloadgame.h` — the HUD menu-mode enum and the interface fade-state enum.
- `include/InterfaceManager.h` — the ten-entry menu stack and the interface state fields.

Public documentation:

- GECK Wiki, [Tutorial: Understanding XML](https://geckwiki.com/index.php?title=Tutorial:_Understanding_XML).
- GECK Wiki, [Hardcoded UI Shortcuts](https://geckwiki.com/index.php?title=Hardcoded_UI_Shortcuts).
- GECK Wiki, [MenuMode](https://geckwiki.com/index.php/MenuMode).
- GECK Wiki, [Terminal](https://geckwiki.com/index.php?title=Terminal).
- GECK Wiki, [GetHUDVisibilityFlags](https://geckwiki.com/index.php?title=GetHUDVisibilityFlags).
- GECK Wiki, [GetPipBoyMode](https://geckwiki.com/index.php?title=GetPipBoyMode).
- GECK Wiki, [GetLockPickMenuValue](https://geckwiki.com/index.php?title=GetLockPickMenuValue).
- GECK Wiki, [GetRecipeMenuCategory](https://geckwiki.com/index.php?title=GetRecipeMenuCategory).
- GECK Wiki, [GetDefaultMessageTime](https://geckwiki.com/index.php?title=GetDefaultMessageTime).
- GECK Wiki, [GetNumQueuedCornerMessages](https://geckwiki.com/index.php?title=GetNumQueuedCornerMessages).
- GECK Wiki, [DisablePlayerControls](https://geckwiki.com/index.php?title=DisablePlayerControls).
- GECK Wiki, [ShowTutorialMenu](https://geckwiki.com/index.php?title=ShowTutorialMenu).
- GECK Wiki, [UIO Extra XML Operators](https://geckwiki.com/index.php?title=UIO_Extra_XML_Operators).
- Fallout: New Vegas official manual, [Steam PDF](https://cdn.steamstatic.com/steam/apps/22380/manuals/fnv_gfw_manual-10-steam.pdf).
- Fallout Wiki, [Pip-Boy 3000](https://fallout.fandom.com/wiki/Pip-Boy_3000).
- Fallout Wiki, [Fallout: New Vegas (PC)](https://fallout.fandom.com/wiki/Fallout:_New_Vegas_(PC)).
- Fallout Wiki, [Fallout: New Vegas (Xbox 360)](https://fallout.fandom.com/wiki/Fallout:_New_Vegas_(Xbox_360)).
- Fallout Wiki, [Hacking](https://fallout.wiki/wiki/Hacking_(Fallout:_New_Vegas)).
- Fallout Wiki, [Lock](https://fallout.wiki/wiki/Lock_(Fallout:_New_Vegas)).
- Fallout Wiki, [Blackjack](https://fallout.wiki/wiki/Blackjack).
- Fallout Wiki, [Roulette](https://fallout.wiki/wiki/Roulette_(Fallout:_New_Vegas)).
- Fallout Wiki, [Slot Machine](https://fallout.wiki/wiki/Slot_Machine_(Fallout:_New_Vegas)).
- Fallout Wiki, [Caravan](https://fallout.wiki/wiki/Caravan_(game)).
- Fallout Wiki, [Level](https://fallout.wiki/wiki/Level_(Fallout:_New_Vegas)).
- Fallout Wiki, [Skills](https://fallout.wiki/wiki/Fallout:_New_Vegas_skills).
- Fallout Wiki, [Perks](https://fallout.wiki/wiki/Fallout:_New_Vegas_perks).
- Bethesda, Fallout: New Vegas `Fallout_default.ini` and the user `FalloutPrefs.ini` shipped-binding layout.

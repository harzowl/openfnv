# Items, inventory, economy, crafting and repair

Research ticket #179. This page maps the item domain: item forms, inventory stacks, ownership, merchants and barter, leveled lists and loot, recipes and crafting menus, repair, weapon mods, and the inventory state a save has to preserve.

This is a research map, not an implementation plan. Record layouts stay in [docs/formats/](../formats/); plugin, load-order and DLC rules stay in [formats-dlc.md](formats-dlc.md); counts stay in [content-inventory.md](content-inventory.md); the oracle protocol, layers, tolerances and state schema stay in [acceptance.md](acceptance.md). This page links to those homes instead of copying them.

## Tags and evidence

- `[documented]` — owned by public GECK, Fallout Wiki or FOPDoc/xEdit format documentation.
- `[hypothesis]` — unconfirmed and tracked.
- `[observed]` — reproduced or read from the original game. This page makes no new retail observation.

No retail runtime run, save capture or image/audio capture was made for this ticket. Counts are not repeated here. No decompilation was used, so no `[decomp lead]` appears.

## Answer

An item is a base form. A stack is runtime state inside a holder: a base form, a quantity, and zero or more per-stack values such as condition, owner, equipped state and weapon mods. Inventory stacks are not references. A persistent world reference exists only when a stack is dropped; a script-created inventory reference is a temporary view of the stack, not a saved world object.

Fallout: New Vegas uses four layers that are easy to conflate:

1. **Item definition** — `WEAP`, `ARMO`, `AMMO`, `MISC`, `ALCH`, `BOOK`, `INGR`, `KEYM`, `NOTE`, `IMOD`, and the currency and Caravan forms. It supplies value, weight, maximum health and type-specific behaviour.
2. **Holder seed** — the `CNTO` item list on `CONT`, `NPC_` and `CREA`, plus `LVLI` lists inside those inventories. It is the starting inventory, not the live inventory.
3. **Live inventory** — per-holder stacks with quantity, condition, ownership, equipped state, weapon mods and script state. Runtime changes are deltas, and the save persists those deltas.
4. **World instance** — a `REFR` for a dropped item or a placed container, with reference-level position, enable state and ownership.

The economy reads the same stack values: current value comes from base value and condition, barter turns that value into buy and sell prices, repair consumes value or caps, and vendors are ordinary containers plus service flags.

## Record map

| Signature | Role | Inventory and economy facts |
| --- | --- | --- |
| `WEAP` | Weapon | Value, weight, health, damage, clip, ammo, skill, `REPL` repair list, equip type, three mod slots and their effects. |
| `ARMO` | Armor and clothing | Value, weight, health, DT/DR, `REPL` repair list, biped slots, object effect, equip type. |
| `ARMA` | Armor add-on | Geometry only. It does not add weight, health, value, DT, scripts or biped flags to the armor. |
| `AMMO` | Ammunition | Value, weight, damage and projectile data. Weapons may point at an `AMMO` or a `FLST` of ammo. |
| `MISC` | Miscellaneous item | Value, weight, model, script. Caps, scrap and most quest clutter use this family. |
| `ALCH` | Ingestible | Value, weight, effects, addiction, use sound and script. |
| `BOOK` | Book or magazine | Value, weight, skill taught, text/image and script. |
| `INGR` | Ingredient | Value, weight and effects. The shipped set has one record; recipes mostly use other item families. |
| `KEYM` | Key | Value and script; opens locks through key references. |
| `NOTE` | Note, holotape or terminal text | Note type, text or image, value and script. |
| `CHIP`, `CMNY`, `CCRD`, `CDCK`, `CSNO` | Casino chip, faction currency, Caravan card, deck and sign | Item forms with economic or card-game roles, not generic loot. |
| `IMOD` | Item mod | Value, weight, description, model and icon. The mod itself has no effect. |
| `LVLI` | Leveled item list | Entries with level, count, owner and health; list flags, chance none and optional global. |
| `CONT` | Container base | Item list, weight, respawn flag, open/close sounds and script. |
| `FLST` | Form list | Repair lists, ammo lists, armor add-on lists and other item sets. |
| `RCPE` | Recipe | Skill, level, category, subcategory, visibility conditions, ingredients and outputs. |
| `RCCT` | Recipe category | Category or subcategory name and a subcategory flag. |
| `COBJ` | Constructible object | Present in the schema, absent from the shipped New Vegas content. `RCPE` is the live crafting record. |

`[documented]` The item signatures and their subrecords are owned by FOPDoc. The shipped counts are owned by [content-inventory.md](content-inventory.md#items-and-equipment). Its census records zero `COBJ` forms in the shipped New Vegas content; `RCPE` and `RCCT` carry its recipes. Do not treat the `COBJ` schema as the retail crafting path without an explicit compatibility reason.

### What each item definition owns

`[documented]` A weapon's `DATA` has value, health, weight, base damage and clip size; `DNAM` carries its animation, projectile, spread, flags and three mod effect/value triples. `REPL` names a form list of compatible repair items. Three weapon-mod references point at `IMOD` records.

`[documented]` Armor's `DATA` has value, health and weight; `DNAM` carries AR, flags and DT. `REPL` names its repair list. `ARMA` records are geometry add-ons and do not contribute stats.

`[documented]` An `IMOD` has only value, weight, description and presentation data. The effect lives on the weapon that accepts the mod, not on the mod.

## Stacks, holders and identity

`[documented]` Objects inside an actor or container inventory are not references. Script extenders can expose temporary inventory references for a stack, but those references are valid only for one frame.

A stack is the unit that carries per-instance state. The documented examples of state that prevents two units from merging are health and ownership; the save schema also stores other per-stack values. The exact merge key is an open decision, not a safe assumption.

| State | Usual home | Effect |
| --- | --- | --- |
| Base item | Stack key | Which item form supplies name, value, weight, maximum health and behaviour. |
| Quantity | `CNTO` count or a save inventory entry | How many units the stack contains. |
| Condition | `COED` item condition or a save health extra | Current health, not a percentage. The UI derives a percentage from maximum health. |
| Owner and rank | `COED` on a container/actor entry, or a save owner/rank extra | Who considers the stack stolen. |
| Equipped or worn | Per-stack save extra | Whether the actor is using the item. Equipped state is not a property of the base form. |
| Weapon mods | Save weapon-mod-flags extra | Which of the weapon's mod slots are installed. |
| Ammo state | Save ammo extra on the weapon | Loaded ammunition can survive independently of the ammo stack in the inventory. |
| Uses, charge or time left | Save extras | Remaining uses for consumables, or charge for charged items. |
| Script state | Per-stack script extra | Local variables and running-block state. |
| Hotkey | Per-stack save extra | Player quick-slot binding. |

`[documented]` The GECK's inventory iteration returns stacks and does not guarantee that the stack set matches the inventory menu one-for-one. The order of stacks is arbitrary, but stacks of the same base object are consecutive. A comparator must sort and must not assume menu order.

`[hypothesis]` The runtime merge key is the tuple of base form plus condition, owner, rank, weapon-mod flags and any other non-default extra. Two units with equal base form but different condition or ownership must stay separate. Confirm the full tuple against the oracle, including whether equipped state is part of identity or only an overlay.

### Holder seeding and live changes

`[documented]` `CONT`, `NPC_` and `CREA` carry item lists. Each entry can carry a count, owner, required rank and condition. `LVLI` entries can appear in those lists.

`[documented]` A container's `Respawns` flag lets it recalculate loot after the cell respawn interval; an encounter zone marked never-resets overrides it.

`[hypothesis]` The static item list seeds a reference's inventory when it is first initialised. After that, the live inventory is independent; the static list is consulted again only on reset or respawn. Confirm the initialisation and reset boundaries, including whether a partially looted container re-rolls only missing entries or the whole list.

`[documented]` Dropping an item creates a world reference. Picking it up removes that reference and merges the item into a stack in the holder. A dropped stack therefore has two identities over its life: an inventory stack and, while dropped, a `REFR`.

## Ownership

`[documented]` Ownership can be attached at three levels:

- A `CNTO`/`COED` entry can name an NPC or faction owner, a required faction rank and a condition.
- A placed reference can carry `XOWN` and `XRNK`.
- An interior cell can carry an owner and rank. Its contents inherit the cell ownership, except furniture and activators.

`[documented]` A public interior is not trespassing, but its objects still inherit the cell ownership and are still stealing. An owned interior remains trespassing even for a member of the owning faction unless it is public; the rank test and the trespass test are not the same rule.

`[hypothesis]` The practical lookup order is item-level owner, then container reference owner, then cell owner. The public GECK pages establish item and cell ownership but do not define the complete precedence. Confirm the fallback and the treatment of dynamically dropped items, dead actors and vendor containers.

`[documented]` Taking an owned item is theft. The owner's faction flags decide whether the act is remembered and whether it costs karma. `0x02` on the first faction flags byte is Evil; `0x01` on the second is Track Crime; `0x02` on the second is Allow Sell.

`[hypothesis]` Stealing splits a stack when only part of it is taken, because the taken units need a stolen-owner extra. Confirm whether the engine copies the owner onto the remainder, the taken part, or both.

## Containers, merchants and loot

`[documented]` A container base has a display name, weight, item list, respawn flag, open/close sounds and an optional script. It can be placed as a `REFR`, locked, owned and enabled or disabled like any other reference.

`[documented]` A vendor is an actor with service flags and a merchant container. The merchant container is a separate container reference, usually persistent and placed out of reach. Its contents are the vendor's stock and its caps. A new stock item is added to that container, not to the actor's carried inventory.

`[documented]` A vendor's `AIDT` service flags, or its class's flags when `Autocalc Services` is set, restrict what the vendor will sell. `Allow Sell` on the owning faction lets a vendor sell faction-owned items. NPCs buy anything; the buy side is not filtered by those flags.

`[documented]` Merchant caps come from leveled item lists in the merchant container. The GECK tutorial documents a cap bug at 32,768 caps: the vendor takes items but stops paying. That is a compatibility decision, not an economy rule to copy blindly.

`[documented]` Loot enters the world through a container's item list, an actor's inventory, a death item list, or a loose placed reference. `LVLI` records cannot be placed directly in the world; they can only sit inside a container or actor inventory.

`[hypothesis]` The death-item `INAM` list is resolved when the actor dies, and the resulting items become the corpse's inventory. Confirm whether the draw happens at death, at corpse creation, or at first open, and whether it uses the killer's level or the dead actor's level.

## Leveled lists

`[documented]` `LVLI` has a chance-none byte, flags, an optional global and entries. Each entry has a level, a reference to an item or another `LVLI`, a count, and optional owner and health data.

| Flag | Value | Meaning |
| --- | --- | --- |
| Calculate From All Levels | `0x01` | Consider every entry at or below the level; otherwise use the nearest eligible level, bounded by `iLevItemLevelDifferenceMax`. |
| Calculate For Each Item In Count | `0x02` | Recalculate each unit when a parent list gives this list a count above one. |
| Use All | `0x04` | Add every entry; this supersedes the other two flags. |

`[documented]` For a container or vendor list, the level is the player's level. For an actor's starting inventory, the level is the actor's level, not the player's.

`[documented]` `Chance None` is the chance that the list produces nothing. A global can supply the chance instead. Mixing base forms and nested lists favours the base form, so the shipped content avoids it except where `Use All` makes it intentional.

`[documented]` A declared count is calculated once and then duplicated. `Calculate For Each Item In Count` changes that: each unit is recalculated, which can produce a mixed set from one list entry.

`[hypothesis]` The draw order is list order, with one random draw per eligible entry or per weighted selection. The public pages do not define the selection algorithm or the RNG consumption order. This is the main reason leveled-list parity belongs in the statistical lane until a seed path is proven; see [acceptance.md](acceptance.md#determinism-and-timing) and its RNG open decision.

## Barter and economy

`[documented]` The Barter formula is:

```text
buy  = item value * (fBarterBuyBase  + Barter * fBarterBuyMult  / 100)
sell = item value * (fBarterSellBase + Barter * fBarterSellMult / 100)
```

Defaults are `fBarterBuyBase = 1.55`, `fBarterBuyMult = -0.45`, `fBarterSellBase = 0.45` and `fBarterSellMult = 0.45`. At Barter 0, buy is 155% and sell is 45% of value; at Barter 100, buy is 110% and sell is 90%.

`[documented]` The buying price cannot fall below the item's value, and the selling price cannot rise above it. The clamp is part of the formula, not a UI preference.

`[documented]` `ShowBarterMenu` takes an optional modifier in `[-100, 100]`. Positive values reduce buy prices and raise sell prices; negative values do the opposite. A modifier of `-100` can reduce trade value to zero, and `100` can bring a low-Barter trade to full value. The modifier is a percentage adjustment on the computed prices.

`[documented]` Prices use the item's current value, so condition is an input before barter. The base record value is multiplied by the condition-value curve first; see below.

`[documented]` Perk entry points can modify buy and sell prices. The buy-price modifier still cannot make an item cheaper than its base value.

`[hypothesis]` The arithmetic order is condition value, perk modifiers, `ShowBarterMenu` modifier, then rounding and clamps. The public pages state the components but not whether rounding happens per unit or per transaction. Two shops with the same price can differ by one cap if this is wrong.

`[documented]` The Barter System Formula page says the merchant's Barter skill has no effect; the Barter skill page says prices are offset by the NPC's Barter skill. These public sources disagree. Treat the NPC term as unresolved and do not encode either version as an acceptance fact.

`[documented]` A vendor's stock is finite. Selling to a vendor adds the item to the merchant container and moves caps from that container to the player; buying does the reverse. The merchant container is the source of truth for both stock and gold.

`[hypothesis]` Transactions are atomic at the menu boundary: an item and its caps move together, and a failed sale moves neither. The public pages describe the result, not the failure path. Confirm with a full vendor and a part-full player.

## Condition, value and repair

`[documented]` Condition is current health divided by maximum health, on `0..1`. The save stores health, not a percentage. The maximum comes from the base item and any effect that changes it, such as a max-condition weapon mod.

`[documented]` The displayed value is `floor(base value * condition^1.5)` under the default settings. The general form is:

```text
value multiplier = fItemConditionValueBase
                 + fItemConditionValueMult * 10^fItemConditionValueExp
                 * (1 - fItemConditionValueBase) * condition^fItemConditionValueExp
```

The default settings are `fItemConditionValueBase = 0.0`, `fItemConditionValueMult = 0.0316` and `fItemConditionValueExp = 1.5`.

`[documented]` Condition affects weapon damage and armor DT, as well as value. Those combat formulas belong to the combat domain; this page only owns the item-state input.

### Repairing with another item

`[documented]` The Pip-Boy repair menu consumes a compatible item and raises the target's condition. The source item is destroyed. The formula uses the target condition `TIC` and source condition `SIC`, both on a `0..10` scale:

```text
repair percent = ((max(TIC, SIC)
                 + fRepairMin
                 + (fRepairMax - fRepairMin) * Repair / 100
                 + min(TIC, SIC) * fRepairScavengeMult)
                 - TIC) * 10
```

Defaults are `fRepairMax = 2.0`, `fRepairMin = 0.5` and `fRepairScavengeMult = 0.05`. The result is capped at 100% with a minimum of 5%.

`[documented]` The GECK page says the result is rounded up; its own bug note says the final condition is never rounded up in New Vegas. Treat the rounding rule as unresolved. The formula and the cap are documented; the last integer step is not.

`[documented]` Armor with a `REPL` list can always be repaired by an item of the same type, even when the list is `NONE`. Weapons use their `REPL` list for compatible parts. The Jury Rigging perk broadens the eligible set to roughly similar categories, including one-handed guns, two-handed guns, energy weapons, melee, unarmed, light/medium/heavy armor and headwear.

`[hypothesis]` The same-type default is evaluated before `REPL`, and `REPL` adds rather than replaces. Confirm the exact rule for unique weapons, GRA variants and armor add-ons.

### Vendor repair services

`[documented]` Vendor repair is a service flag, `0x00020000` in the `AIDT`/`CLAS` service bits. The vendor's Repair skill sets the maximum condition they can restore. The public formula for the cost is:

```text
cost = 2 * (value at repaired condition - value at current condition)
```

`[documented]` The cost is independent of the vendor's Barter and Repair skills. The player pays caps to the vendor. Armor with no DT is not repaired by vendors in New Vegas. The service is exposed through a repair menu, not through the ordinary barter list.

`[hypothesis]` The exact maximum-condition formula is the Fallout 3 skill cap, not simply `Repair` as a percentage. The wiki gives NPC caps as percentages, but the intermediate formula and rounding are not on the public page. Confirm the cap before encoding it.

`[documented]` A Weapon Repair Kit is a scripted aid item, not a `REPL` consumer. It repairs the equipped weapon by a Repair-skill bracket: 10% at 0–24, 15% at 25–49, 20% at 50–74, 25% at 75–99 and 30% at 100. It is crafted at a workbench with Repair 50.

## Weapon and armor mods

`[documented]` An `IMOD` is weightless and has no effect by itself. Its only data is value, weight, description, model and icon. A weapon chooses up to three mods on its own record, and each slot supplies the effect and up to two values. The same `IMOD` can therefore give different bonuses on different weapons.

`[documented]` New Vegas has no player-facing armor-mod system. `ARMA` is an armor add-on for geometry; it is not an installable `IMOD`, and weapon-mod permanence and effects must not be generalised to armor.

`[documented]` Installation consumes the mod and merges it into the weapon. The mod is permanent: vanilla has no uninstall path. Attached mods do not run their scripts, cannot be detected with `GetEquipped`, and an `OnAdd` block on a mod can crash the game when it is attached.

`[documented]` The weapon's displayed name gains a `+`, its value rises by the mod's value even when the weapon is broken, and its model, sounds and animation can change. The installed set is a per-weapon state, not a set of `IMOD` stacks left in the inventory.

| Effect | Value use |
| --- | --- |
| Increase Weapon Damage | Flat bonus to damage. |
| Increase Clip Size | Flat bonus to clip size. |
| Decrease Spread | Flat reduction to minimum spread. |
| Decrease Weight | Flat reduction to weight. |
| Increase Max Condition | Flat bonus to maximum health. |
| Increase Rate of Fire | Additional multiplier; the GECK describes it as squared. |
| Increase Zoom | Flat subtraction from sight FOV. |
| Increase Projectile Speed | Multiplier to projectile speed. |
| Silence / Suppressor | Changes detection level and firing sounds. |
| Split Beam | Adds projectiles and splits damage. |
| Regenerate Ammo | Recharge by seconds or shots. |
| VATS Bonus | Described as broken in vanilla. |

`[documented]` Weapon mods are generally not in leveled loot. They are bought from merchants, with a small number placed in Lonesome Road locations. A modded weapon carried by an NPC can lose its visual mod model while keeping the effect. The `+` suffix can also disappear when the weapon changes hands.

`[hypothesis]` Mod effects are recomputed from the weapon record at use time, while the save only keeps the installed-slot bits. Do not save a second copy of the derived stats; save the flags and recompute. Confirm this against a save/load and a vendor transfer.

## Recipes and crafting menus

`[documented]` `RCPE` is New Vegas's recipe record. `RCCT` defines categories. A recipe has:

- a name and editor ID;
- a required skill and level;
- a category and subcategory;
- visibility conditions;
- ingredient entries with item and quantity;
- output entries with item and quantity.

`[documented]` The shipped category set is Campfire (including electric hot plates), Reloading Bench, Vending Machine (Dead Money only), Workbench and `NONE`. The shipped subcategories are Aid, Ammo, Breakdown, Chems, Food, Misc, Weapons and `NONE`.

`[documented]` A recipe with no visibility conditions is always shown at the matching station. A recipe whose category is `NONE` is not shown in any crafting menu. A recipe whose subcategory is `NONE` is shown but cannot be crafted. The skill requirement and ingredients decide whether the craft action is available.

`[documented]` Crafting consumes the ingredient quantities and adds the output quantities. A single-output recipe with quantity above one appends the count to its menu name. Output `OnAdd` blocks do not run. Note outputs can arrive as `MISC` items until dropped and picked up again.

`[documented]` Leveled items cannot be used as recipe ingredients or outputs. The documented results are a crash on hover or a nameless item and a later Pip-Boy crash.

`[documented]` `COBJ` is a constructible-object record in the schema, but the shipped New Vegas content contains none. Do not treat Fallout 4's `COBJ`/`OMOD` semantics as New Vegas behaviour.

`[hypothesis]` A recipe is not learned or saved as a flag. Visibility is derived from conditions, station category and skill. The save should not contain a learned-recipe set unless an oracle run shows one. Confirm quest-driven recipe visibility and any script-added recipe state.

## Save-visible inventory state

`[documented]` The FNV save has a changed-form record for each holder. Its inventory is a list of item changes. Each change has an item reference, a signed integer delta, and a list of extra-data blocks for each stack with non-default state. The public xEdit save schema labels the integer `Delta`; public documentation does not spell out the base it is a delta from.

`[documented]` The save schema names extra-data blocks for count, health, ownership, rank, uses, weapon mod flags, worn/worn-left state, scripts, loaded ammo, merchant container, hotkey and other item or reference state. These are the fields a save/load comparison must preserve. The merchant-container block belongs to the actor reference; the rest may be stack state, so keep the distinction.

| Save-visible state | Must survive load |
| --- | --- |
| Holder identity | Which `ACHR`, `ACRE` or `REFR` owns the inventory. |
| Item identity | Base FormID resolved through the save's plugin array and current load order. |
| Quantity | Signed change value and any count extra. |
| Condition | Health extra, with absent versus explicit default kept distinct. |
| Ownership and rank | Owner/rank extras for stolen stacks and vendor stock. |
| Equipped state | Worn/worn-left extras. |
| Weapon mods | Weapon-mod-flags byte. |
| Loaded ammo | Ammo extra on the weapon. |
| Uses, charge, time | Uses/charge/time extras. |
| Script state | Per-stack script block and variables. |
| Merchant stock | The merchant container's inventory and its caps. |

`[hypothesis]` The `Delta` is relative to the base container or actor item list, not an absolute stack count. If that is right, a save with no inventory change for a base entry needs no entry, and a negative delta is legal. Confirm the arithmetic with a fresh container, a partially looted container and a script-added item.

`[hypothesis]` An absent health extra means the base maximum, while an explicit extra can store a damaged or mod-raised value. The two must remain distinguishable in a round-trip, even if the UI shows the same percentage. Confirm with a full-health item, a damaged item and a max-condition mod.

`[hypothesis]` Leveled-list definitions are static; the save stores the resolved inventory, not the list draw. A container reset re-runs the list and replaces the resolved contents. Confirm whether any per-container list state is saved.

## Parity map

Method definitions, layers and tolerances are owned by [acceptance.md](acceptance.md). This table only assigns the item-domain checks.

| Area | Layer | Oracle | What must match |
| --- | --- | --- | --- |
| Item form graph | L0 | documented | Every item form, `REPL`/`FLST` closure, `RCPE`/`RCCT` link, `IMOD` link and `LVLI` entry resolves. |
| Container seed | L0/L1 | documented, runtime | Static inventory, counts, conditions and owners produce the same initial holder state. |
| Stack merge and split | L2/L3 | runtime | Picking up, dropping, splitting and transferring preserve quantity, condition and ownership. |
| Ownership and theft | L3 | runtime | Owner resolution, stolen flag, karma and faction reaction match. |
| Barter price | L2 | documented, runtime | Buy and sell price, clamp, modifier and rounding match for fixed states. |
| Vendor stock | L3 | runtime | Stock, caps, service flags and buy/sell filters match after a transaction. |
| Condition and value | L2 | documented | Current value and condition-derived stats match at fixed health. |
| Item repair | L2 | documented, runtime | Eligible source set, condition gain, cap, rounding and source destruction match. |
| Vendor repair | L2 | documented, runtime | Eligibility, repaired condition, cost and cap transfer match. |
| Weapon mods | L2/L3 | documented, runtime | Install eligibility, consumed mod, permanent flags, derived stats and model/sound swap match. |
| Recipe visibility | L2 | documented, runtime | Category, subcategory, conditions and skill gate the same entries. |
| Crafting | L3 | runtime | Ingredient consumption, output quantity, menu state and output quirks match. |
| Leveled loot | L2 | runtime, statistical | Membership, level window, chance none, count and use-all behaviour match. |
| Save/load | L1/L2 | runtime | Inventory deltas, extras, equipment, mods and merchant stock survive exactly. |

## Open decisions

1. **Stack identity.** Which extras split a stack: condition, owner, rank, weapon mods, loaded ammo, uses, script state, equipped state, or all of them? Does the inventory menu merge any of them for display?
2. **Save delta base.** Is the save's signed item integer a delta from the holder's base `CNTO` count, and how are negative deltas and zero-count entries represented?
3. **Absent versus default extras.** Does an absent health, count, owner or mod extra mean "use the base default", and must a round-trip preserve that absence?
4. **Ownership precedence.** Is the order item, container reference, cell? How do dropped items, dead actors, vendor containers and dynamically spawned references inherit or lose ownership?
5. **Merchant Barter skill.** Public pages disagree on whether the vendor's Barter skill affects prices. Which is the oracle?
6. **Barter rounding.** Is rounding per unit, per stack or per transaction, and does the `ShowBarterMenu` modifier apply before or after perk entry points?
7. **Vendor cap overflow.** Reproduce the documented 32,768-cap bug, or record a deliberate known difference?
8. **Vendor buy/sell filters.** Which service flags are actually consulted for selling, and how does `Autocalc Services` combine the actor and class flags?
9. **Repair rounding.** The GECK formula says round up; its bug note says New Vegas never rounds up. Which step is authoritative, and is the minimum 5% applied before or after rounding?
10. **Vendor repair cap.** What is the exact condition cap from the vendor's Repair skill, and how does it interact with armor DT and item maximum health?
11. **Leveled-list draw.** What is the selection algorithm, RNG consumption order and `Chance None` interaction? Can a seed be fixed, or is the check statistical?
12. **Recipe state.** Is there any learned or script-added recipe state to save, or is visibility fully derived from `CTDA`, category and skill?
13. **Crafting output quirks.** Do we reproduce the missing `OnAdd` and `MISC`-until-pickup behaviour for note outputs, and the leveled-item crash cases?
14. **Mods and saves.** Are installed mods only a three-bit flag set, or does any derived stat persist separately across save/load and vendor transfer?

## Sources

### Public documentation

- [GECK: Weapons](https://geckwiki.com/index.php/Weapons) — weapon fields, repair list, mod info, flags and value.
- [GECK: Armor](https://geckwiki.com/index.php/Armor) — armor fields, DT, repair list, biped slots and vendor-repair DT rule.
- [GECK: Weapon Mods](https://geckwiki.com/index.php/Weapon_Mods) — mod effects, three-slot limit, permanence and script limits.
- [GECK: Item Mods](https://geckwiki.com/index.php?title=Item_Mods) — same mod, different weapon effects.
- [GECK: Container](https://geckwiki.com/index.php/Container) — container item list, owner, condition and respawn flag.
- [GECK: LeveledItem](https://geckwiki.com/index.php/LeveledItem) — list flags, level selection, chance none and actor/container level.
- [GECK: Recipe Entry](https://geckwiki.com/index.php/Recipe_Entry) — recipe fields, categories, conditions, ingredients and outputs.
- [GECK: Barter System Formula](https://geckwiki.com/index.php/Barter_System_Formula) — buy/sell formula and defaults.
- [GECK: Item Repair Formula](https://geckwiki.com/index.php/Item_Repair_Formula) — repair formula, settings and rounding bug note.
- [GECK: Item Condition and Value](https://geckwiki.com/index.php/Item_Condition_and_Value) — condition-value formula and defaults.
- [GECK: ShowBarterMenu](https://geckwiki.com/index.php/ShowBarterMenu) — price modifier semantics.
- [GECK: Entry Point](https://geckwiki.com/index.php/Entry_Point) — buy-price and sell-price modifiers and the base-value clamp.
- [GECK: Creating a new vendor](https://geckwiki.com/index.php/Creating_a_new_vendor) — merchant container, caps and vendor dialogue.
- [GECK: Adding items to vendors](https://geckwiki.com/index.php/Adding_items_to_vendors) — merchant containers, faction ownership, leveled caps and the 32,768-cap bug.
- [GECK: AI Data Tab](https://geckwiki.com/index.php/AI_Data_Tab) — buys/sells flags, autocalc services and barter gold.
- [GECK: Reference](https://geckwiki.com/index.php/Reference) — reference ownership, merchant container and inventory references.
- [GECK: Interior Data](https://geckwiki.com/index.php/Interior_Data) — cell ownership, public areas and inherited item ownership.
- [GECK: Inventory Reference](https://geckwiki.com/index.php/Inventory_Reference) — inventory stacks, identity and temporary references.
- [Fallout Wiki: Barter System Formula](https://fallout.wiki/wiki/Barter_System_Formula) — formula, default settings and NPC-skill statement.
- [Fallout Wiki: Item Condition and Value](https://fallout.wiki/wiki/Item_Condition_and_Value) — condition-value settings.
- [Fallout Wiki: Item Repair Formula](https://fallout.wiki/wiki/Item_Repair_Formula) — repair formula and settings.
- [Fallout Wiki: Repair (Fallout: New Vegas)](https://fallout.wiki/wiki/Repair_(Fallout:_New_Vegas)) — vendor repair caps, cost formula and DT limitation.
- [Fallout Wiki: Barter (Fallout: New Vegas)](https://fallout.wiki/wiki/Barter_(Fallout:_New_Vegas)) — price table and `ShowBarterMenu` modifier behaviour.
- [Fallout Wiki: Equipment Condition](https://fallout.wiki/wiki/Equipment_Condition) — condition, value and damage/DT relationship.
- [Fallout Wiki: Weapon Mod](https://fallout.wiki/wiki/Weapon_Mod) and [Fallout: New Vegas weapon mods](https://fallout.wiki/wiki/Fallout:_New_Vegas_Weapon_Mods) — permanence, value, one mod per type and merchant-only availability.
- [Fallout Wiki: Jury Rigging](https://fallout.wiki/wiki/Jury_Rigging) — broadened repair categories.
- [Fallout Wiki: Weapon Repair Kit](https://fallout.wiki/wiki/Weapon_Repair_Kit) — scripted kit and Repair-skill brackets.
- [FOPDoc: Fallout New Vegas records](https://tes5edit.github.io/fopdoc/FalloutNV/Records.html) — index for the item records, including `AMMO`, `MISC`, `ALCH`, `BOOK`, `INGR`, `KEYM` and `NOTE`.
- [FOPDoc: WEAP](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WEAP.html), [ARMO](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ARMO.html), [IMOD](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IMOD.html), [CONT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CONT.html), [LVLI](https://tes5edit.github.io/fopdoc/FalloutNV/Records/LVLI.html), [RCPE](https://tes5edit.github.io/fopdoc/FalloutNV/Records/RCPE.html), [RCCT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/RCCT.html), [COBJ](https://tes5edit.github.io/fopdoc/FalloutNV/Records/COBJ.html), [FLST](https://tes5edit.github.io/fopdoc/FalloutNV/Records/FLST.html), [REFR](https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html), [NPC_](https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html), [AIDT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/AIDT.html), [Services](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Values/Services.html), [Item](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/Item.html), [COED](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/COED.html), [FACT](https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html), [CLAS](https://tes5edit.github.io/fopdoc/FalloutNV/Records/CLAS.html) — item and inventory subrecords.
- [xEdit FNV save definitions](https://github.com/TES5Edit/TES5Edit/blob/fd1e3602/Core/wbDefinitionsFNVSaves.pas) — changed-form inventory entries and extra-data block names.

### Internal documents

- [Acceptance](acceptance.md) — oracle classes, state document, scenario layers, tolerances and RNG policy.
- [Content inventory](content-inventory.md#items-and-equipment) — shipped item, container, recipe and leveled-list counts.
- [Formats and DLC](formats-dlc.md) — plugin order, FormID remapping, archive precedence and official content.
- [ESM container](../formats/esm-container.md) — record, group, subrecord and FormID mechanics.
- [Cell records](../formats/cell-records.md) — cell and reference context.

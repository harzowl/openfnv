# Combat, magic, damage and difficulty

Research ticket #178. A hypothesis map of combat in Fallout: New Vegas: damage assembly, armour and condition, criticals, spread, bursts, projectiles, explosions, melee, mines, body parts and dismemberment, active effects and magic, VATS, difficulty, and the events the combat-facing UI consumes.

The local decompilation is an information aid for finding how something was done, not authority. Its codebase cleanliness and structure can be inaccurate or assumed. This page uses it only to get close to a behaviour; every lead must be confirmed against the retail oracle and public documentation. Its code, identifiers, comments, structure and assets are never copied. Nothing here is established original behaviour unless tagged `[documented]` or `[observed]`.

No retail runtime trace was made for this page. Every `[decomp lead]` is a hypothesis; the candidate checks name probes where one exists. A public default is not an observation of what the running game does with it.

Frame order, process-list tiers and the AI thread pipeline are owned by [Runtime](runtime.md#process-lists). Projectile flight, explosion impulses, collision layers and raycasts are owned by [Physics](physics.md#projectiles-and-explosions). Actor values, weapon animation, death, ragdolls and limb execution are owned by [Actors and animation](actors-animation.md#actor-values). AI target selection, combat goals, cover and flee are owned by [AI and navmesh](ai-navmesh.md#combat-goals-and-tactics). Test layers, event comparison and tolerances are owned by [Acceptance](acceptance.md#scenario-layers). This page owns the gameplay rules and the record data that feed them.

Settled Phase 2 choices live in [ADR 0009](../adr/0009-engine-parity-contract.md); the open decisions below remain research gaps.

## Sources and tags

- `[documented]` — owned by GECK, fopdoc, the Fallout Wiki, the shipped manual or another public specification.
- `[observed]` — reproduced in the retail game. This page has no new oracle captures, so the tag appears only where an existing observation is cited.
- `[decomp lead]` — a **hypothesis** from the local decompilation. The cited unit and function locate a lead. Never authority, evidence, copied code or a design requirement.
- `[hypothesis]` — unconfirmed and not tied to a decompilation lead.

Decompilation-lead shorthand used below:

| Key | Unit |
| --- | --- |
| `CF` | `fallout_shared/combatformulas.cpp`, `combatformulas_weapon.h`, `combatformulas_actor.h` |
| `HIT` | `fallout/ai/combat/hitdata.cpp`, `hitdata_o2_variant_od_oy_noo2_variant.cpp` |
| `VATS` | `fallout/interface/menus/vatsmenu.cpp`, `fallout/ai/combat/vats.cpp` |
| `PROJ` | `fallout/ai/combat/projectile.cpp`, `missileprojectile.cpp`, `beamprojectile.cpp`, `flameprojectile.cpp`, `grenadeprojectile.cpp` |
| `EXPL` | `fallout/ai/combat/explosion.cpp`, `fallout_shared/bgsexplosion.cpp` |
| `BP` | `fallout_shared/bgsbodypart.cpp`, `bgsbodypartdata.cpp` |
| `MAG` | `fallout_shared/magic/magicformulas.cpp`, `magicsystem.cpp`, `spellitem.cpp`, `fallout/magic/magiccaster.cpp`, `magictarget.cpp` |
| `ACT` | `fallout/ai/actor.cpp`, `highprocess.cpp`, `lowprocess.cpp` |

## Scope and ownership

| Concern | Owner |
| --- | --- |
| Damage formula, armour DR/DT, condition, criticals, sneak, body-part multipliers | This page |
| Spread, bursts, projectile payload, explosion damage/knockdown, mines, melee rules | This page |
| Active effects, magic records, casting/application and impact | This page |
| VATS modes, AP, hit chance, VATS damage and critical rules | This page |
| Difficulty and Hardcore scaling | This page |
| Combat-facing HUD, corner messages, script events and their order | This page |
| Projectile flight, swept queries, explosion impulse, collision filtering, raycasts | [Physics](physics.md#projectiles-and-explosions) |
| Actor value pools, limb condition pools, weapon animation, death and ragdoll execution | [Actors and animation](actors-animation.md#actor-values) |
| Combat goals, cover, flee, detection state and target selection | [AI and navmesh](ai-navmesh.md#combat-goals-and-tactics) |
| Event capture, state comparison and tolerances | [Acceptance](acceptance.md#events) |

## Answer

Combat is a pipeline, not one formula. A useful order that fits the public rules and every `[decomp lead]` is:

1. **Choose the shot.** The weapon supplies base damage, skill, condition, reach, spread, projectile, ammo use, projectile count, critical data and its VATS entry. The ammo can replace the projectile and count, and adds damage, DR/DT, spread, condition and fatigue modifiers. `[documented: GECK Weapon Damage Formula; fopdoc WEAP, AMMO, AMEF]`
2. **Resolve the hit.** Ranged shots either ray-trace or fly a projectile; melee sweeps reach. The hit names an actor, a body part, a material and sometimes a projectile and explosion. `[documented: GECK Projectile; fopdoc WEAP On Hit]` `[decomp lead: PROJ]` **Hypothesis.** The impact resolves the body part before damage, and the same hit data feeds the hit event, the limb condition and the gore/dismemberment path.
3. **Build the damage.** Base damage times condition and skill, plus melee or unarmed actor values, plus ammo effects and perk entry points. A critical adds the weapon's critical damage. A sneak attack multiplies the result. A power attack or VATS melee attack multiplies it again. `[documented: GECK Weapon Damage Formula; Fallout Wiki, Fallout: New Vegas Combat]`
4. **Apply armour.** Damage resistance first, then damage threshold, with a floor of 20 percent of the basic attack. Ammo DT modifiers change the threshold. `[documented: Fallout Wiki, Damage Threshold]`
5. **Apply the remaining multipliers.** Body-part location, ammo damage, difficulty, perks and chems are multiplicative in the public guide; the exact order after DT is not fully published. `[documented: Fallout Wiki, Fallout: New Vegas Combat]` `[hypothesis]` Location and difficulty sit after DT; critical damage sits before it.
6. **Apply the consequence.** Health damage, limb condition damage, crippling, dismemberment, explosion, knockdown, radiation, fire, poison, an enchantment or a script effect. `[documented: GECK OnHit; fopdoc BPTD, EXPL, MGEF]`
7. **Emit the event.** The HUD, corner messages, sounds, image-space modifiers, VATS camera and kill camera consume the hit, critical, cripple, death, combat-start and combat-end events. `[documented: GECK Begin block types; GECK OnHit, OnHitWith, OnDeath, OnStartCombat, OnCombatEnd]`

The rest of this page fills in each step.

## Records that carry combat

| Form | What it owns for combat |
| --- | --- |
| `WEAP` | Value, health, weight, base damage, clip size; animation, reach, flags, ammo use, min spread, projectile, projectile count, base VATS to-hit, on-hit mode, fire rate, AP override, limb damage multiplier, strength and skill requirements; critical data; VATS effect, skill, damage multiplier, AP, silence and mod requirement. `[documented: fopdoc WEAP]` |
| `AMMO` | Speed, flags, value, clip rounds; projectiles per shot, projectile override, weight, consumed ammo and percentage. `[documented: fopdoc AMMO]` |
| `AMEF` | Ammo effects: damage, DR, DT, spread, weapon condition and fatigue, each add, multiply or subtract. `[documented: fopdoc AMEF]` |
| `PROJ` | Flags, type, gravity, speed, range, light, tracer chance, alternative-trigger proximity and timer, explosion, sounds, impact force, default weapon, rotation and bouncy multiplier. `[documented: fopdoc PROJ]` |
| `EXPL` | Force, damage, radius, light, sounds, flags, image-space radius, impact data set, radiation level/dissipation/radius, sound level, placed impact object and enchantment. `[documented: fopdoc EXPL]` |
| `ARMO` | Armour rating, DT, flags, condition health and object effect. `[documented: fopdoc ARMO]` |
| `SPEL` | Actor effect type and flags; a list of base effects with magnitude, area, duration, range, actor value and conditions. `[documented: fopdoc SPEL, Effect subrecord]` |
| `ENCH` | Object effect type and flags; the same effect list, applied by a weapon or apparel. `[documented: fopdoc ENCH, Effect subrecord]` |
| `MGEF` | Base effect flags, resistance type, archetype, actor value, projectile speed and visual/audio effects. `[documented: fopdoc MGEF]` |
| `ALCH` | Ingestible weight, value, flags, withdrawal effect, addiction chance, consume sound and effect list. `[documented: fopdoc ALCH]` |
| `BPTD` | Per-part name, node, VATS target, IK start, damage multiplier, flags, health percent, actor value, to-hit chance, severable/explodable data, gore and limb replacement. `[documented: fopdoc BPTD]` |
| `PERK` | Entry points that modify weapon damage, critical chance and damage, AP cost, mine explode chance, limb damage, to-hit chance, gun spread, knockdown chance and DT. `[documented: fopdoc PERK]` |
| `IPDS` | Impact effects by material: stone, dirt, grass, glass, metal, wood, organic, cloth, water, hollow metal, organic bug and organic glow. `[documented: fopdoc IPDS]` |

`WEAP`, `ARMO`, `AMMO`, `PROJ`, `EXPL`, `SPEL`, `ENCH`, `MGEF`, `ALCH` and `BPTD` are also form types in the record model; the container and group rules are in [Formats and DLC](formats-dlc.md). `[documented: GECK Form Type IDs]`

## Damage

### Weapon damage formula

The GECK formula is the public starting point. Guns:

```
Gun Damage =
  PerkModifiers(BaseWeaponDamage
    * fDamageWeaponMult
    * GunConditionPenalty
    * SkillBonus)
  + CriticalDamageBonus
  - DamageAbsorbedByArmor
```

Melee and unarmed add their actor values and an arm-condition term:

```
Melee Damage =
  PerkModifiers(BaseWeaponDamage
    * fDamageWeaponMult
    * MeleeConditionPenalty
    * SkillBonus
    + MeleeDamageActorValue
    + MeleeArmConditionPenalty)
  + CriticalDamageBonus

Unarmed Damage =
  PerkModifiers(BaseWeaponDamage
    * fDamageWeaponMult
    * MeleeConditionPenalty
    + UnarmedDamageActorValue
    + MeleeArmConditionPenalty)
  + CriticalDamageBonus
```

`[documented: GECK Weapon Damage Formula]`

The named terms:

- `SkillBonus = fDamageSkillBase + fDamageSkillMult * skill / 100`. Defaults `0.5` and `0.5`: half damage at skill 0 and full damage at 100. `[documented: GECK Weapon Damage Formula]`
- `MeleeDamageActorValue = fAVDMeleeDamageStrengthMult * (fAVDMeleeDamageStrengthOffset + Strength)`, default `0.5 * Strength`. `[documented: GECK Weapon Damage Formula]`
- `UnarmedDamageActorValue = fAVDUnarmedDamageBase + fAVDUnarmedDamageMult * Unarmed`, defaults `0.5` and `0.05`. The Fallout Wiki gives the same `Unarmed / 20 + 0.5` form. `[documented: GECK Complete List of GameSettings; Fallout Wiki, Unarmed Damage]`
- `MeleeArmConditionPenalty = BaseWeaponDamage * (fDamageArmConditionBase - 1 + fDamageArmConditionMult * ArmCondition) / 2`, defaults `0.2` and `0.8`. `[documented: GECK Weapon Damage Formula]`
- `CriticalDamageBonus` is the weapon's `Crit Dmg` through the `Calculate My Critical Hit Damage` perk entry point, multiplied by 1 only on a critical. `[documented: GECK Weapon Damage Formula; fopdoc WEAP CRDT]`

The public page's `GunConditionPenalty`, `MeleeConditionPenalty` and `DamageAbsorbedByArmor` are Fallout 3-style terms. New Vegas hard-codes the condition factor and uses DR/DT instead of an armour rating, so the GECK formula must be composed with the New Vegas armour rules below, not used as a drop-in Fallout 3 formula. `[documented: GECK Weapon Damage Formula — "Unused in Fallout: New Vegas"; Fallout Wiki, Equipment Condition]`

The damage recorded on the weapon is per shot, not per projectile. A shotgun's pellets share it; a burst's rounds each use it. `[documented: GECK Weapons — Damage and # Projectiles; GECK Projectile]` `[hypothesis]` The split is even across the projectiles, so a 7-pellet shell with 70 damage gives 10 per pellet before multipliers.

A base damage of zero before perk modifiers counts as a miss even if the projectile physically hits: no blood, no hit sound, no critical. A perk that reduces damage to zero after the base step does not suppress the critical roll. `[documented: GECK Weapon Damage Formula — Notes]`

### Damage resistance and damage threshold

New Vegas uses both:

```
Damage_DR    = BasicDamage * (100 - min(DR, 85)) / 100
Damage_Final = max(Damage_DR - DT_adjusted, BasicDamage * 0.20)
DT_adjusted  = max(0, DT * AmmoDT_mult - AmmoDT)
```

`[documented: Fallout Wiki, Damage Threshold (Fallout: New Vegas); Fallout Wiki, Damage Resistance (Fallout: New Vegas)]`

- DR is a percentage, capped at 85. Values above 80 have no further effect because the 20 percent floor takes over. `[documented: Fallout Wiki, Damage Threshold]`
- DT is a flat subtraction after DR. The final health damage never falls below 20 percent of the basic attack. `[documented: Fallout Wiki, Damage Threshold; GECK `fMinDamMultiplier` default 0.2]`
- Ammo can multiply DT and subtract from it. `AMEF` supports both, and the public guide describes hollow point as raising DT and armour-piercing as lowering it. `[documented: fopdoc AMEF; Fallout Wiki, Fallout: New Vegas Combat]`
- Difficulty is applied after DR and DT, so armour keeps its relative value at higher difficulty. `[documented: Fallout Wiki, Damage Threshold — Difficulty]`
- Critical damage is applied before DT, because it is part of the attack's base damage. `[documented: Fallout Wiki, Damage Threshold — Difficulty; GECK Weapon Damage Formula — Critical hit damage]`
- DT is a New Vegas stat but is absent from the fopdoc effect actor-value list; armor, perks and effects supply it. `[documented: fopdoc Actor Values; GECK Stats List — Fallout: New Vegas]`

The public guide's full sequence is a general guide, not an exact engine trace:

```
Dam        = Dmg * Skill * Cond * Power + Bonus
Dam_adj1   = (Dam * Special + isCrit * CritDmg * CritPerks) * DR
Dam_adj2   = max(Dam_adj1 * 0.20, Dam_adj1 - DT_adjusted)
Final      = Dam_adj2 * SA * LM * AM * DM * Perks * Chems
```

`[documented: Fallout Wiki, Fallout: New Vegas Combat]`

The public formula places DR inside the critical multiplication and DT outside it. **Hypothesis.** Location, sneak, ammo, difficulty, perks and chems sit after DT. The public sources do not pin every term's position; a fixed-state damage probe should settle the order. `[hypothesis]`

### Condition

Weapon condition is a fraction of the item's maximum health, not a percentage from 0 to 100. `[documented: Fallout Wiki, Equipment Condition]`

New Vegas weapon damage:

```
Dam(skill=100) = Base * (0.5 + min(0.5 * Condition / 0.75, 0.5))
```

Full damage at 75 percent condition and above; half damage at 0 percent. The GECK's `fDamageGunWeapCondBase` and `fDamageGunWeapCondMult` are documented as unused in New Vegas, and the calculation is hard-coded. `[documented: Fallout Wiki, Equipment Condition; GECK Weapon Damage Formula]`

Armour protection:

```
DR or DT = Base * (0.66 + min(0.34 * Condition / 0.5, 0.34))
```

Full protection at 50 percent condition and above; about two thirds at 0 percent. A broken armour piece cannot be equipped; if it is still worn, its DT and DR are coerced to zero. `[documented: Fallout Wiki, Equipment Condition]`

Other condition effects:

- Weapons lose a flat `0.2` item health per shot; ammo `Weapon Condition Mod` effects change that. `[documented: GECK Complete List of GameSettings — fDamageToWeaponValue; fopdoc AMEF; Fallout Wiki, Equipment Condition]`
- Reload jamming uses `fWeaponConditionReloadJam1` to `10`, which default to `1.00`, `0.75`, `0.50`, `0.25`, `0.10` and then zero. A weapon at 75 percent condition or better never jams on reload. `[documented: GECK Complete List of GameSettings; Fallout Wiki, Equipment Condition]`
- Condition also scales rate of fire through `fWeaponConditionRateOfFire1` to `10`, defaulting from `0.82` to `1.00`. `[documented: GECK Complete List of GameSettings; GECK Settings — Rate of Fire]`
- The `Spread` field on the weapon is unused in New Vegas, and `fWeaponConditionSpread1` to `10` default to zero, so condition does not change spread in vanilla. `[documented: GECK Weapons; GECK Complete List of GameSettings]`
- Armour takes condition damage from hits. The public formula uses `fDamageToArmorPercentage` (default `0.35`) with the hit's damage, DT and DR, and only the armour on the hit location takes it. The exact formula is contested; see the open decisions. `[documented: GECK Complete List of GameSettings; Fallout Wiki, Equipment Condition]` `[hypothesis]` The 0.35 share is applied to the damage the armour absorbed, not to the raw attack.
- VATS is documented as not adding weapon durability damage in New Vegas, even though the GECK still lists `fVATSDamageToWeaponMult = 5`. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.; GECK VATS Settings]` **Conflict.** Read the shipped setting and probe one VATS burst.

### Criticals

Critical chance:

```
Critical Hit Chance =
  PerkModifiers(ConditionPenalty * CritChanceActorValue * WeaponMultiplier)
  + VATSBonus
```

- `ConditionPenalty` is always 1 in New Vegas; the condition-critical setting was removed. `[documented: GECK Critical Hit Chance Formula]`
- `CritChanceActorValue = fAVDCritLuckBase + fAVDCritLuckMult * Luck`, defaults `0` and `1`, so Luck percent. `[documented: GECK Critical Hit Chance Formula]`
- `WeaponMultiplier` is the weapon's `Crit % Mult`. For automatic weapons it is divided by the weapon's fire rate; an assault rifle with multiplier 1 and fire rate 8 gives 0.125 per shot. `[documented: GECK Critical Hit Chance Formula; GECK Weapons]`
- `VATSBonus = fVATSCriticalChanceBonus * IsUsingVATS`. The GECK page lists 15; the Fallout Wiki reports 5 in New Vegas. The shipped setting is the authority. `[documented: GECK Critical Hit Chance Formula; Fallout Wiki, Critical Hit]` **Conflict.**
- The chance is clamped to 0–100. `[decomp lead: CF — the critical chance is clamped before the per-mille roll]` **Hypothesis.** The engine stores the chance as a percentage and compares a 0–999 roll against chance times ten; the public formula alone does not expose the roll granularity.

Critical damage:

- The weapon's `Crit Dmg` is added to the attack before DR/DT. It does not ignore armour. `[documented: GECK Weapon Damage Formula — Critical hit damage; Fallout Wiki, Fallout: New Vegas Combat]`
- `Better Criticals` modifies only the critical portion through `Calculate My Critical Hit Damage`; it is not a multiplier on the whole hit. `[documented: GECK Weapon Damage Formula; fopdoc PERK entry points]`
- `CRDT` can carry a `SPEL` effect with an `On Death` flag, which is how disintegration, gooification and similar critical effects are attached. `[documented: fopdoc WEAP CRDT]`
- A weapon with `Crit % Mult = 0` cannot critically hit, including on a sneak attack. `[documented: GECK Weapons]`

Sneak attacks:

- A successful attack while the target has not detected the attacker is a guaranteed critical, unless the weapon cannot crit. `[documented: Fallout Wiki, Sneak Attack Critical]`
- Damage is multiplied by 2 for ranged and 5 for melee or unarmed. The GECK names `fCombatDamageBonusSneakingMult = 2` and `fCombatDamageBonusMeleeSneakingMult = 5`; `fDamageSneakAttackMult = 4` is unused. `[documented: GECK Weapon Damage Formula — Sneak attack damage; GECK Complete List of GameSettings]`
- Only the player makes sneak attacks in vanilla. `[documented: GECK Weapon Damage Formula]`
- Explosions are not sneak attacks. `[hypothesis]` The public pages do not say this explicitly, but the critical and sneak rules are written around weapon hits, and an explosion has no single attacker-to-target line.
- Multi-projectile weapons can roll the critical per projectile. Outside VATS, each pellet adds its own critical damage; in VATS, a shotgun applies the critical damage to one pellet, which is the documented shotgun VATS bug. `[documented: Fallout Wiki, Sneak Attack Critical; Fallout Wiki, Fallout: New Vegas V.A.T.S. — Bugs]`

**Conflict.** The GECK VATS page lists `fVATSCriticalChanceBonus = 15` and `fVATSPlayerDamageMult = 0.1`, which are Fallout 3 values; the Fallout Wiki reports 5 percent and 75 percent for New Vegas. The page is a port with legacy defaults. The shipped game settings and a VATS probe must decide both. `[documented: GECK VATS Settings; Fallout Wiki, Fallout: New Vegas V.A.T.S.]` `[hypothesis]` The shipped values are 5 and 0.75.

### Body-part and location damage

Each `BPTD` part carries a damage multiplier, health percent, limb-condition actor value, to-hit chance and flags:

- `Severable`, `Explodable`, `IK Data`, `IK Data - Biped Data`, `IK Data - Is Head`, `IK Data - Headtracking`, and `To Hit Chance - Absolute`. `[documented: fopdoc BPTD]`
- Part types: torso, two head slots, two left-arm slots, two right-arm slots, three left-leg slots, three right-leg slots, brain and weapon. `[documented: fopdoc BPTD]`
- The limb condition actor values are PerceptionCondition, EnduranceCondition, LeftAttackCondition, RightAttackCondition, LeftMobilityCondition, RightMobilityCondition and BrainCondition. `[documented: fopdoc Actor Values]`
- The default body part condition setting is `fAVDDefaultBodyPartCondition = 100`. `[documented: GECK Complete List of GameSettings]`

The weapon's `Limb Dmg Mult` multiplies damage to limbs. The GECK notes that a value of zero or less is believed to revert to the default multiplier, but marks this unconfirmed. `[documented: GECK Weapons]`

Location multipliers are data, not one universal headshot rule. Most humanoid head parts use 2x; some creatures have different values, and some limbs are tougher or weaker. `[documented: Fallout Wiki, Fallout: New Vegas Combat — Location multiplier]` `[hypothesis]` The location multiplier is applied to health damage after DT, while the limb-condition damage uses the part's damage multiplier separately. The public guide places `LM` after DT; the engine path is not published.

Crippling effects:

| Part | Effect |
| --- | --- |
| Head | -4 Perception and reduced accuracy; the player also gets periodic Concussion blur and tinnitus. `[documented: Fallout Wiki, Crippled Limbs (Fallout: New Vegas)]` |
| Torso | More frequent flinching; can interrupt attacks, including in VATS. `[documented: Fallout Wiki, Crippled Limbs (Fallout: New Vegas)]` |
| Arms | Reduced weapon accuracy and more sway; a crippled right arm reduces one-handed melee damage by 10 percent, one crippled arm with a two-handed weapon or unarmed reduces damage by 5 percent, both by 10 percent. `[documented: Fallout Wiki, Crippled Limbs (Fallout: New Vegas)]` |
| Legs | Reduced mobility; both legs disable the special unarmed moves outside VATS and slow the actor further. `[documented: Fallout Wiki, Crippled Limbs (Fallout: New Vegas)]` |
| Weapon | The held weapon is ruined or knocked away; an explosive ordnance explodes. `[documented: Fallout Wiki, Crippled Limbs (Fallout: New Vegas)]` |

**Conflict.** The GECK arm-condition formula with defaults `0.2` and `0.8` reduces one-handed damage by 40 percent at a fully crippled arm, while the Fallout Wiki reports 10 percent. The GECK text says the term reduces damage by "up to 10 percent"; the formula and the prose do not agree. A fixed-state melee probe must settle the term. `[documented: GECK Weapon Damage Formula; Fallout Wiki, Crippled Limbs (Fallout: New Vegas)]`

### Damage types and resistances

The actor-value list exposes Damage Resistance, Poison Resistance, Radiation Resistance, Fire Resistance, Electric Resistance, Frost Resistance, Energy Resistance, EMP Resistance and a Damage value. `[documented: fopdoc Actor Values]` Only some have a shipped damage source in vanilla. **Hypothesis.** Most weapon, melee and explosion damage is generic; the elemental resistances matter only where an effect or creature attack names them, and a scripted damage effect can target any actor value. `[hypothesis]`

Radiation is the exception with a full path: an explosion can carry radiation level, dissipation time and radius, and water types and actor effects can add radiation. `[documented: fopdoc EXPL; GECK WaterType]` See [Physics](physics.md#water).

## Accuracy, spread and bursts

### Spread

New Vegas replaced the Fallout 3 gun-spread settings. The new model has two parts:

- **Player spread** — sway from skill, movement, stance, aiming, crippled arms and unmet requirements.
- **Weapon spread** — the weapon's `Min Spread`, reduced by `Decrease Spread` mods and multiplied by ammo spread effects.

`[documented: GECK Gun Spread Formula (New Vegas); Fallout Wiki, Fallout: New Vegas Weapon Spread]`

```
UnaimedPenalty        = fUnaimedSpreadPenalty * !isAiming
RunningPenalty        = fRunningSpreadPenalty * isRunning * isMoving
WalkingPenalty        = fWalkingSpreadPenalty * !isRunning * isMoving
StandingPenalty       = fStandingSpreadPenalty * !isSneaking
ArmConditionPenalty   = one of the four fCrippledArm*SpreadPenalty terms
SkillBonusMultiplier  = 1 - fWobbleToSkillConversion * skill / 100

PlayerSpread = max[fMinGunSpreadValue,
  SkillBonusMultiplier
  * (UnaimedPenalty
     + (WalkingPenalty or RunningPenalty) / ModifyAimingMoveSpeed
     + StandingPenalty
     + ArmConditionPenalty
     + SkillReqPenalty
     + StrReqPenalty)]

WeaponSpread = WeaponMinSpread - DecreaseSpreadModBonus
FinalSpread  = SplitBeamBonus * AmmoSpreadMultiplier
               * (PlayerSpread + WeaponSpread)
```

`[documented: GECK Gun Spread Formula (New Vegas); Fallout Wiki, Fallout: New Vegas Weapon Spread]`

Setting defaults:

| Setting | Default | Use |
| --- | --- | --- |
| `fRunningSpreadPenalty` | 0.2 | Running penalty |
| `fStandingSpreadPenalty` | 0.1 | Standing instead of crouching |
| `fUnaimedSpreadPenalty` | 0.2 | Not aiming |
| `fWalkingSpreadPenalty` | 0.1 | Walking penalty |
| `fCrippledArm1HSpreadPenalty` | 0.2 | One-handed, right arm crippled |
| `fCrippledArm2HSpreadPenalty` | 0.4 | One-handed, both arms crippled |
| `fCrippledArms1HSpreadPenalty` | 0.4 | Two-handed, one arm crippled |
| `fCrippledArms2HSpreadPenalty` | 0.6 | Two-handed, both arms crippled |
| `fWobbleToSkillConversion` | 0.5 | Skill reduces player spread |
| `fMinGunSpreadValue` | 0.01 | Minimum player spread |
| `fWeapStrengthReqPenalty` | 0.025 | Per Strength point below the requirement |
| `fWeapSkillReqPenalty` | 0.01 | Per skill point below the requirement; documented as ineffective in vanilla |

`[documented: GECK Gun Spread Formula (New Vegas); Fallout Wiki, Fallout: New Vegas Weapon Spread]`

Notable rules:

- `Spread` on the weapon does nothing; only `Min Spread` is used. `Min Spread` is the median angle, and projectiles deviate from 0 to twice that value. `[documented: GECK Weapons]`
- The skill requirement penalty uses the Strength setting in vanilla, a bug. `[documented: GECK Gun Spread Formula (New Vegas)]`
- NPC spread adds `fNPCMaxGunWobbleAngle` (default 15) and is not capped by the player minimum in the same way. `[documented: GECK Gun Spread Formula (New Vegas)]`
- The community measurement converts one player-spread unit to about 5.955 degrees, and weapon spread non-linearly:

```
1 PSp unit = 5.955 degrees
1 WSp unit = ((0.0125 * WSp^2) + (0.125 * WSp)) * 5.955
TotalDeviation = (PSp + WSpCurve) * 5.955
```

`[documented: GECK Gun Spread Formula (New Vegas) — Spread in-game]` **Hypothesis.** These degrees are measured from impact distributions, not published by the engine, and the cone's width versus half-angle must be checked before use. The Fallout Wiki's summary of the same page uses a `0.0175` factor instead of `5.955`; the two are not equivalent and the probe must decide which measurement is real.

- Aiming down sights, crouching and standing still reduce player spread. Running, walking, being airborne and crippled arms increase it. `[documented: Fallout Wiki, Aim Down Sights; GECK Gun Spread Formula (New Vegas)]`
- `Calculate Gun Spread` (perk entry point 34) modifies player spread only, not weapon spread. `Modify Aiming Move Speed` divides the walking or running penalty, floored at 1. `[documented: GECK Gun Spread Formula (New Vegas); fopdoc PERK]`

### Bursts and multi-projectile shots

- The `Is Automatic` flag makes a weapon fire continuously while the attack control is held. `[documented: fopdoc WEAP Flags 1; GECK Weapons]`
- For automatic weapons, `Fire Rate` is shots per second. For single-shot weapons, the attack animation and `Attack Multiplier` set the cycle. `[documented: GECK Weapons]`
- `Ammo Use` is the rounds consumed per shot. `# Projectiles` is the number of projectiles per shot. `[documented: GECK Weapons; fopdoc WEAP DATA/DNAM]`
- A burst consumes one round per shot and rolls damage, spread and critical per projectile. `[documented: Fallout Wiki, Critical Hit; Fallout Wiki, Sneak Attack Critical]` `[hypothesis]` A burst's recoil is presentation only in vanilla; the accuracy model is spread and sway, not a recoil climb. The public pages do not publish a recoil term.
- `Short Burst` and `Long Burst` are weapon flags used by VATS. `fVATSShotBurstTime` (0.43) and `fVATSShotLongBurstTime` (1.75) set the burst window. `[documented: fopdoc WEAP Flags 2; GECK VATS Settings]`
- `DNAM` also carries `Attack Shots/Sec`, which the GECK describes as shots per second, and `Semi-Automatic Fire Delay Min/Max` for NPC semi-automatic pacing. The relationship between `Fire Rate` and `Attack Shots/Sec` is not published. `[documented: GECK Weapons; fopdoc WEAP DNAM]` `[hypothesis]` One is the animation-derived rate and the other the effective rate; the loaded data and a frame-count probe decide.
- Condition scales rate of fire through the `fWeaponConditionRateOfFire` brackets, so a damaged automatic weapon fires slower. `[documented: GECK Complete List of GameSettings]`

### Projectiles

The projectile type controls flight:

| Type | Behaviour |
| --- | --- |
| Missile | Straight-line bullet or rocket. `[documented: GECK Projectile]` |
| Lobber | Grenade, rock, mine or other thrown object; it arcs and can bounce. `[documented: GECK Projectile]` |
| Beam | Energy or beam weapon; hits instantly regardless of projectile speed. `[documented: GECK Projectile]` |
| Flame | Fire projectile; not stopped by striking an actor, otherwise behaves like a missile. `[documented: GECK Projectile]` |
| Continuous Beam | Development leftover; a high-fire-rate beam is the practical substitute. `[documented: GECK Projectile]` |

Fields that change combat:

- `Hitscan` ray-traces instantly; the visual NIF is used only in VATS, and damage is still delayed by distance divided by speed. `[documented: GECK Projectile]`
- `Gravity`, `Speed` and `Range` control flight and reach. `[documented: fopdoc PROJ]`
- `Impact Force` is the push on the body hit; its unit and falloff are not public. `[documented: GECK Projectile]` **Hypothesis.** It maps to an impulse at the impact point.
- `Explosion` plus `Explosion - Alt. Trigger` allows a proximity and/or timer explosion. `[documented: fopdoc PROJ; GECK Projectile]`
- `Pins Limbs`, `Pass Through Small Transparent`, `Can Be Picked Up`, `Can Be Disabled`, `Detonates`, `Supersonic` and `Rotation` change hit and interaction rules. `[documented: fopdoc PROJ Flags]`
- `Bouncy Multiplier` controls bounce. `[documented: fopdoc PROJ]`

The weapon's `On Hit` field selects normal formula behaviour, dismember only, explode only, or neither. `[documented: fopdoc WEAP On Hit Values]`

Ammo can replace the weapon's projectile and projectile count. A non-zero ammo projectile count replaces the weapon's count; the damage is per shot and is shared across the projectiles. `[documented: GECK Projectile — Explosion worked example; GECK Weapons; fopdoc AMMO]`

### Explosions

An explosion has `Force`, `Damage`, `Radius`, `IS Radius`, radiation level/dissipation/radius, an image-space modifier, an impact data set, sounds and a placed impact object. `[documented: fopdoc EXPL; GECK Explosion]`

Flags:

| Flag | Effect |
| --- | --- |
| Always Use World Orientation | Ignore the projectile's impact orientation; align to the world. |
| Knock Down - Always | Always knock down living actors. |
| Knock Down - By Formula | Use the knockdown formula. |
| Ignore LOS Check | Ignore line of sight from the blast to the target. |
| Push Explosion Source Ref Only | Push only the source reference. |
| Ignore Image Space Swap | Keep the flash even at close range. |

`[documented: GECK SetExplosionFlag; GECK Explosion]`

Orientation:

- If `Always Use World Orientation` is not set, a beam explosion is normal to the surface it hits; a missile explosion is at right angles to its angle of incidence. `[documented: GECK Explosion — Notes]`
- The physics page owns the impulse and radial query; this page owns the damage and knockdown. `[Physics](physics.md#explosions)`

Knockdown:

```
Knockdown Chance =
  (Health Damage * fKnockdownDamageMult + fKnockdownDamageBase)
  / (fKnockdownAgilMult * (Agility * 10) + fKnockdownAgilBase)
```

Defaults: `fKnockdownDamageMult = 0.3`, `fKnockdownDamageBase = 0`, `fKnockdownAgilMult = 1`, `fKnockdownAgilBase = 0`. `[documented: GECK Explosion Knockdown Formula; GECK Complete List of GameSettings]`

The two thresholds are separate:

- Damage above `fKnockdownBaseHealthThreshold` (default 75) percent of base health always knocks down.
- Damage above `fKnockdownCurrentHealthThreshold` (default 50) percent of current health triggers the formula.

`[documented: GECK Settings — fKnockdownBaseHealthThreshold, fKnockdownCurrentHealthThreshold]`

An explosion can damage destructible objects, apply radiation, place an impact object and apply its `EITM` enchantment to every actor damaged. `[documented: fopdoc EXPL; GECK Explosion]`

### Mines

Mines are placed projectiles, not scripted activators. They live under Special Effects > Projectile; the inventory mine is a weapon that places one. `[documented: GECK Bethsoft Tutorial — Mines; GECK Projectile — Placed mines are considered projectiles]`

- A mine uses the `Lobber` type and usually the `Explosion`, `Alt. Trigger`, `Can Be Disabled` and `Can Be Picked Up` flags. `[documented: fopdoc PROJ; GECK Projectile]`
- Proximity is the trigger radius. Timer is the delay. The timer is modified by the triggering actor's Explosives skill: `fMinesDelayMin + Timer * Explosives / 100`. Creatures are treated as having no skill. `[documented: GECK Projectile — Timer; GECK Complete List of GameSettings — fMinesDelayMin, fMineExteriorRadiusMult]`
- `fMineAgeMax` controls how long a placed mine persists, and `fMineExteriorRadiusMult` scales the proximity radius outdoors. `[documented: GECK Complete List of GameSettings; GECK Settings — Mine Settings]`
- `Can Be Disabled` allows disarming, awards `iMineDisarmExperience` (default 5) and plays the disable sound. `[documented: GECK Projectile; GECK Complete List of GameSettings]`
- The `Calculate Mine Explode Chance` perk entry point runs when an actor comes within proximity of an armed mine and modifies the detonation chance. `[documented: GECK Entry Point; fopdoc PERK]`
- Mines cannot be used in VATS; they show 0 percent. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.]`
- Placed mines can be shot and detonated. `[documented: GECK Projectile — Placed mines are projectiles]` `[decomp lead: PROJ — a mine has a destructible record and a destruction explosion]` **Hypothesis.** The destruction stage disables the mine and spawns a separate explosion rather than using the mine's normal explosion.
- Ownership/faction on a placed mine keeps the placing faction from triggering it. `[documented: GECK Bethsoft Tutorial — Mines]`
- An exploding-projectile mine with `Alt. Trigger` can be reverse-pickpocketed; it goes live in the target's inventory after `fProjectileInventoryGrenadeTimer` and kills regardless of health. `[documented: GECK Projectile — Notes]`

### Melee and unarmed

- Reach is `fCombatDistance * actor scale * weapon Reach`. The GECK default for `fCombatDistance` is 128. `[documented: GECK Weapons; GECK Complete List of GameSettings]` **Hypothesis.** The shipped masters may override the default; read the loaded value.
- All melee and unarmed power attacks double base damage. All melee and unarmed non-sneak VATS attacks also double base damage. `[documented: Fallout Wiki, Fallout: New Vegas Combat; Fallout Wiki, Special Attack (Fallout: New Vegas)]`
- Power attack direction is chosen by movement and uses `fDamagePowerAttackStandBonus = 3`, `ForwardBonus = 2`, `BackBonus = 2`, `SideBonus = 2`; the GECK also lists `fDamagePowerAttackBonus = 2`, whose consumer is unconfirmed. `[documented: GECK Complete List of GameSettings]` `[hypothesis]` Those settings multiply the attack damage; the names imply it but the public page does not spell out the composition.
- Melee special attacks require Melee Weapons 50. Unarmed gets Uppercut and Stomp at 50 and Cross at 75; all cost 20 AP. `[documented: Fallout Wiki, Special Attack (Fallout: New Vegas); Fallout Wiki, Fallout: New Vegas V.A.T.S.]`
- Special attacks have data-driven damage and AP modifiers. Examples: Grand Slam 200 percent damage and +10 AP; Back Slash 70 percent damage and -5 AP; Mauler 50 percent damage, +10 AP and a knockdown chance; Stomp double damage but only on a knocked-down target; Cross 10 percent damage and 2.5x limb damage. `[documented: Fallout Wiki, Special Attack (Fallout: New Vegas)]`
- Crippled legs disable the learned unarmed special moves outside VATS. `[documented: Fallout Wiki, Crippled Limbs (Fallout: New Vegas)]`
- Weapon condition, arm condition and Strength requirement affect melee damage and spread; the Strength requirement also affects throwing distance for spears, not grenades. `[documented: GECK Weapon Damage Formula; GECK Weapons; GECK Gun Spread Formula (New Vegas)]`
- Blocking is a melee decision for AI and a player action; a block reduces incoming melee damage and can stagger the attacker. The AI decision itself is owned by [AI and navmesh](ai-navmesh.md#combat-goals-and-tactics). `[documented: GECK Combat Style; Fallout Wiki, Fallout: New Vegas Combat]`

## Body parts, crippling and dismemberment

### Body-part data

`BPTD` is the table. Each part has:

- `Part Name`, `Part Node`, `VATS Target`, `IK Data - Start Node`.
- `Damage Multiplier`, `Health Percent`, `Actor Value`, `To Hit Chance` and the `To Hit Chance - Absolute` flag.
- `Severable` and `Explodable` flags, with separate debris count, debris form, explosion, debris scale, impact data set and decal count.
- `Gore Effects` translation and rotation, a limb replacement model and scale, and a ragdoll link.

`[documented: fopdoc BPTD; GECK Body Part]`

The part's actor value is the limb-condition value that damage writes. The default body-part condition is 100. `[documented: fopdoc Actor Values; GECK Complete List of GameSettings]`

### Crippling

A part is crippled when its condition reaches zero. The condition pool is separate from health. `[documented: GECK Stats List; Fallout Wiki, Crippled Limbs (Fallout: New Vegas)]`

Public consequences are in the table in the body-part damage section. Two additional rules matter for parity:

- Crippling any part makes the actor pause to clutch it or reel. `[documented: Fallout Wiki, Crippled Limbs (Fallout: New Vegas)]`
- Explosive and melee attacks cannot target individual parts in VATS; the target is treated as a whole. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.]`

### Dismemberment and explosion

The data side is `BPTD` plus the weapon's `On Hit` mode and the critical effect:

- `Severable` and `Explodable` parts carry their own debris, explosion, impact and decal data. `[documented: fopdoc BPTD]`
- `On Hit` can be normal, dismember only, explode only, or neither. `[documented: fopdoc WEAP On Hit Values]`
- A critical effect `SPEL` on the weapon can trigger on death. `[documented: fopdoc WEAP CRDT]`
- The projectile `Pins Limbs` flag and the `Gore Visuals` effect flag affect the presentation. `[documented: fopdoc PROJ Flags; fopdoc MGEF Flags]`
- The shipped settings include `iCombatDismemberPartChance` and `iCombatExplodePartChance`. `[documented: GECK Settings — Integer Numeral Game Settings]` **Hypothesis.** They are the hit-time chances; the death path uses a separate roll and the `On Hit` mode modifies both. `[hypothesis]`
- The execution path — hiding the limb, spawning gore, swapping the limb replacement model, starting the ragdoll — is owned by [Actors and animation](actors-animation.md#dismemberment-and-explosion). This page owns the damage and chance that trigger it.

**Hypothesis.** Dismemberment is not only a death feature. A weapon with `On Hit = Dismember Only` can sever on a living hit, and an explodable part can explode on a hit if its chance roll succeeds. The GECK body-part fields describe both, but the public pages do not give the exact hit-time thresholds. `[hypothesis]`

## Active effects and magic

### What magic is in Fallout: New Vegas

Fallout: New Vegas has the magic records but not player spellcasting. The GECK states that actor effects are equivalent to Oblivion spells, but "actors are no longer capable of casting them"; actors can still hold them in a spell list, which is useful for abilities. `[documented: GECK Actor Effect]`

The practical uses are:

- **Actor effects** (`SPEL`) — abilities, diseases, addictions, poisons, scripted effects and actor-effect spells applied by a script or an item.
- **Object effects** (`ENCH`) — weapon and apparel enchantments, applied on a hit or while equipped.
- **Ingestibles** (`ALCH`) — food, drink, chems and medicine that apply self effects, with addiction and withdrawal data.
- **Base effects** (`MGEF`) — the reusable archetype and flags behind every effect.
- **Magic projectiles** — visual and target effects that can use bolt, spray or fog projectile shapes.
- **Explosion enchantment** — an `EXPL` can carry an `EITM` object effect applied to every actor damaged.

`[documented: GECK Actor Effect, Base Effect, Ingestible; fopdoc SPEL, ENCH, ALCH, MGEF, EXPL]`

### Records and application

`SPEL` types: Actor Effect, Disease, Power, Lesser Power, Ability, Poison, Addiction. The `SPEL` cost and level fields are unused, as are the `MGEF` base cost and magic school. `[documented: fopdoc SPEL, MGEF]`

`ENCH` is an object effect; the type is weapon or apparel. `[documented: fopdoc ENCH; GECK FAQ]`

`ALCH` carries weight, value, food/medicine flags, a withdrawal `SPEL`, an addiction chance and a consume sound. `[documented: fopdoc ALCH]`

Each effect item has:

- `Magnitude`, `Area`, `Duration` and `Type` (Self, Touch, Target).
- An `Actor Value`.
- A `CTDA` condition list.

`[documented: fopdoc Effect subrecord]`

Application paths:

- `AddSpell` / `AddSpellNS` grants an actor effect at runtime. `[documented: GECK Actor Effect; GECK AddSpell]`
- `CastImmediate` / `CastImmediateOnSelf` applies an actor effect immediately. `[documented: GECK Actor Effect; GECK CastImmediate]`
- An ingestible applies its self effects when consumed; its withdrawal effect is granted on addiction. `[documented: GECK Ingestible; fopdoc ALCH]`
- A weapon's `EITM` object effect applies on a hit; an armour's `EITM` applies while equipped. `[documented: fopdoc WEAP EITM, ARMO EITM; GECK FAQ]`
- An explosion's `EITM` applies to every actor damaged by the blast. `[documented: fopdoc EXPL EITM; GECK Explosion]`
- A `PERK` ability entry can grant a permanent `SPEL`; this is how many traits, perks and equipment abilities are implemented. `[documented: fopdoc PERK; GECK FAQ]`

### Resolution

- **Resistance.** A hostile effect with a `Resistance Type` is reduced by the actor's resistance. Magnitude is reduced and rounded down; if the effect has `No Magnitude`, duration is reduced instead. `[documented: GECK Base Effect; GECK Effect Item]`
- **Hostile only.** Only effects marked `Hostile` can be resisted. `[documented: GECK Base Effect — Flags]`
- **Script effects.** `Script Effect Always Applies` keeps a script-archetype effect at full magnitude and duration regardless of resistance. `[documented: GECK Actor Effect; fopdoc SPEL Flags]`
- **Area.** Area is a radius. A solid object between the effect and an actor blocks it unless the effect has `Area Effect Ignores LOS`. `[documented: GECK Actor Effect; GECK Effect Item]`
- **Conditions.** Conditions are evaluated when the effect is applied and re-evaluated every `fActiveEffectConditionUpdateInterval`, default 1.00 second. Excessive conditions are documented as a performance risk. `[documented: GECK Effect Item; GECK FActiveEffectConditionUpdateInterval]`
- **Duration and death.** A normal effect expires after its duration. `No Death Dispel` lets it persist on a dead actor; otherwise it is dispelled on death. `[documented: GECK Base Effect — Flags]`
- **Pools.** `Recover` makes the effect temporary and restores the value when it expires; without it the effect writes the damage pool. `[documented: GECK Base Effect — Flags]` See [Actors and animation](actors-animation.md#actor-values).
- **Types.** Disease ignores duration and lasts until cured. Ability ignores duration, hides unconditioned effects and lasts until removed. Poison is removed by Cure Poison. Addiction ignores duration and is suspended while the causing ingestible is active. `[documented: GECK Actor Effect]`
- **Stacking.** The public pages do not define one general stacking rule. A repeated ingestible appears to extend or refresh its own effect rather than add a second magnitude; different source forms with the same base effect can coexist. `[hypothesis]` The actor-effect application replaces or refreshes a matching effect instead of stacking magnitudes. Probe one ingestible used twice and two different ingestibles sharing a base effect.
- **Ingestible duration.** Positive ingestible effects scale their duration through Survival or Medicine using `fMagicSurvivalSkillBase` / `fMagicSurvivalSkillMult` and `fMagicMedicineSkillBase` / `fMagicMedicineSkillMult`. `[documented: GECK Settings — Ingestible Settings]`

### Archetypes and flags

Archetypes include Value Modifier, Script, Dispel, Cure Disease, Invisibility, Chameleon, Light, Lock, Open, Bound Item, Summon Creature, Paralysis, Cure Paralysis, Cure Addiction, Cure Poison, Concussion, Value and Parts, Limb Condition and Turbo. `[documented: fopdoc MGEF; GECK Base Effect]`

`Value and Parts` changes an actor value and all limb conditions together; `Limb Condition` changes all limbs at once. These are how stimpaks, doctor's bags and Hydra heal limbs. `[documented: GECK Base Effect]`

Flags that matter:

`Hostile`, `Recover`, `Detrimental`, `Self`, `Touch`, `Target`, `No Duration`, `No Magnitude`, `No Area`, `FX Persist`, `Gory Visuals`, `Display Name Only`, `Use skill`, `Use attribute`, `Painless`, `Spray projectile`, `Bolt projectile`, `No Hit Effect`, `No Death Dispel`. `[documented: fopdoc MGEF Flags; GECK Base Effect]`

### Casting and impact

- There is no player-facing spellcasting loop. The player uses ingestibles, equipment and scripted effects; actors receive abilities and actor effects. `[documented: GECK Actor Effect]`
- A target effect can use a magic projectile. The base effect supplies the projectile shape (ball, bolt, spray, fog), a speed multiplier, a light and visual/audio effects. `[documented: GECK Base Effect — Visual Effects; fopdoc MGEF Flags]`
- The magic projectile types are Ball, Bolt, Spray and Fog. `[documented: GECK Complete List of GameSettings — sMagicProjectileType*]`
- `ScriptEffectStart`, `ScriptEffectUpdate` and `ScriptEffectFinish` are the effect-script blocks. They run on the target, not the caster. `[documented: GECK Begin; GECK ScriptEffectStart]`
- An ammo impact script's `ScriptEffectStart` runs before the ammo applies damage and other effects. A weapon enchantment effect runs after the weapon hits. `[documented: GECK ScriptEffectStart — Notes]`
- `OnMagicEffectHit` runs when an actor is hit by a magic effect, optionally filtered by effect. `[documented: GECK Begin]`
- `GetHitAttacker`, `GetHitProjectile`, `GetHitWeapon`, `GetHitHealthDamage` and `GetHitLimbDamage` are available in an ammo impact script's `ScriptEffectStart`, in addition to `OnHit`/`OnHitWith`. `[documented: GECK GetHitAttacker, GetHitProjectile]`
- Magic visuals are effects NIFs, effect shaders, lights and sounds. The GECK notes that the two effect-shader fields on the base effect appear nonfunctional and that existing effects apply shaders by script. `[documented: GECK Base Effect — Visual Effects]`
- The Pip-Boy's active-effects tab lists active actor effects. Ability effects with a condition are treated as non-permanent for the player and become visible there. `[documented: GECK Actor Effect]`

**Hypothesis.** The engine still has a magic caster and magic target layer for non-player effects, but the shipped game does not expose a player cast action. The observable surface is effect application, not a spellcasting ability with a cost. `[decomp lead: MAG — caster/target objects exist and effects are applied through them]` `[hypothesis]`

## VATS

### Entry, time and camera

VATS pauses or slows the game, scans for targets, and lets the player queue attacks against body parts. It uses Action Points. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.]`

- Targets beyond `fVATSMaxEngageDistance` (default 5000) are not valid. `[documented: GECK VATS Settings]`
- Offscreen threats are indicated by left and right arrows during the scan. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S. — tutorial]`
- The player cannot move or dodge while in VATS. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.]`
- VATS slows enemies; in New Vegas, enemies not actively targeted are slowed less than the target. `[documented: Fallout Wiki, Fallout: New Vegas Combat — Changes]`
- The global time multiplier resets to 1.0 when VATS closes. `[documented: GECK SetGlobalTimeMultiplier]` See [Runtime](runtime.md#menu-pause-gates).
- The camera, image-space transition and target pan use `fVATSImageSpaceTransitionTime` (0.15), `fVATSLimbSelectCamPanTime` (0.30), `fVATSCameraCutAwayDistance` (30) and `fVATSCameraDollyMin` (1536). `[documented: GECK Complete List of GameSettings; GECK VATS Settings]`

### Action Points

```
Initial AP = 65 + 3 * Agility
Base cap   = 95
```

`[documented: Fallout Wiki, Action Points (Fallout: New Vegas)]`

- AP regenerates to full in about 16.66 seconds by default; the `Action Points Restore Rate` is 0.060, the inverse of the period. Perk AP does not change the period; `Nerves of Steel` reduces it by 20 percent. `[documented: Fallout Wiki, Action Points (Fallout: New Vegas)]`
- A weapon's VATS AP cost comes from its `VATS` struct `AP` field, or from the weapon's override. A reload costs 10 AP when the last round in a clip is queued. `[documented: fopdoc WEAP VATS; Fallout Wiki, Action Points (Fallout: New Vegas)]`
- `Math Wrath`, `Fast Shot`, `Trigger Discipline`, `Plasma Spaz` and `Beautiful Beatdown` modify AP cost multiplicatively. Rounding applies to the final queued total, not to each shot. `[documented: Fallout Wiki, Action Points (Fallout: New Vegas)]`
- Unarmed special attacks cost 20 AP regardless of weapon. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.]`
- The AP pool is also read by perks and scripts; this page only owns the VATS queue. `[documented: Fallout Wiki, Action Points (Fallout: New Vegas); fopdoc PERK]`

### Modes

| Mode | Rules |
| --- | --- |
| Ranged | Select a body part. Queue one or more shots. Each part shows a hit chance and a condition bar. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.]` |
| Melee | Full-body only; no part selection. Must be within melee reach, extended by `fVATSMeleeReachMult` (2) and capped by `fVATSMeleeMaxDistance` (300). `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.; GECK VATS Settings]` |
| Unarmed | Full-body; Uppercut, Stomp and Cross special attacks at the skill thresholds, 20 AP each. `[documented: Fallout Wiki, Special Attack (Fallout: New Vegas)]` |
| Grenades and thrown | Full-body. A thrown explosive can be targeted in flight after it is thrown; the PC build has a documented 0 percent bug for thrown explosives. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.; GECK Engine Bugs]` |
| Mines | Cannot be used in VATS; 0 percent. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.]` |

VATS commands also include reload and throw grenade; `GetVATSValue` exposes the current action, weapon, target, distance, targeted part and target list to conditions and the `Calculate To-Hit Chance` perk entry point. `[documented: GECK GetVATSValue; fopdoc PERK]`

### Hit chance

The public pages publish the settings but not the full formula:

- `fVATSMaxChance = 95`. `[documented: GECK VATS Settings]`
- `fVATSHitChanceMult = 1`, `fVATSSkillFactor = 1`, `fVATSSpreadMult = 0.5`, `fVATSMeleeChanceMult = 1`. `[documented: GECK VATS Settings]`
- `fVATSDistanceFactor` is documented as not existing in New Vegas. Whether the shipped setting is read is unresolved. `[documented: GECK VATS Settings]` `[hypothesis]`
- Each body part has a base `To Hit Chance`; the `To Hit Chance - Absolute` flag changes whether it is a percentage or an absolute value. `[documented: fopdoc BPTD]`
- The weapon's `Base VATS To-Hit Chance` is the chance to hit the weapon in another actor's hands, before distance, gun skill and screen percentage. `[documented: GECK Weapons]`
- `Concentrated Fire` adds `iVATSConcentratedFireBonus` (5) percent per consecutive shot on the same part. `[documented: GECK VATS Settings]`

**Hypothesis.** The hit chance is an area comparison: the target's on-screen area is compared with the cone the weapon's spread subtends at the target range, then scaled by weapon condition, base to-hit chance, skill and stealth, and clamped to `fVATSMaxChance`. `[decomp lead: CF — the VATS chance function computes a cone radius from spread and range, a target area from target size, an area ratio, a condition/screen weight, an ammo/base chance and a stealth multiplier, then clamps to the maximum]` `[hypothesis]` The public pages do not publish this formula; a range sweep is the probe.

Melee and unarmed use a simpler rule: within reach, the chance is treated as 100 percent; outside reach, zero. `[decomp lead: CF — melee returns the maximum chance inside `fCombatDistance`, otherwise zero]` **Hypothesis.** The public tutorial says "you will need to be close to have a chance", which is consistent but not a formula.

### Damage and criticals in VATS

- Melee and unarmed VATS attacks double the weapon's base damage. `[documented: Fallout Wiki, Fallout: New Vegas Combat]`
- The player takes 75 percent of normal damage while VATS is active, not 10 percent as in Fallout 3. `[documented: Fallout Wiki, Fallout: New Vegas Combat — Changes]`
- The VATS critical chance bonus is 5 percent, not 15 percent. `[documented: Fallout Wiki, Critical Hit]` **Conflict.** The GECK VATS page still lists 15.
- VATS does not add weapon durability damage. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.]` **Conflict.** The GECK VATS page still lists `fVATSDamageToWeaponMult = 5`.
- Automatic weapons always fire a burst in VATS, even if the target dies mid-burst. The burst length comes from `fVATSShotBurstTime` (0.43) or `fVATSShotLongBurstTime` (1.75) when the weapon has the long-burst flag. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.; GECK VATS Settings; fopdoc WEAP Flags 2]`
- A shotgun critical in VATS applies the critical damage to one pellet only, a documented bug. `[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S. — Bugs]`

### VATS UI events

The UI consumes:

- The target list and offscreen threat arrows.
- A per-target list of body parts with hit chance and condition bars.
- The AP meter and the queued-action cost.
- The weapon, ammo and condition state.
- "Low AP", "no ammo" and "zero chance" messages.
- The camera cut, slow motion and image-space transition.
- The critical-hit and crippled-limb corner messages.
- The kill camera on the last enemy of a group.

`[documented: Fallout Wiki, Fallout: New Vegas V.A.T.S.; GECK Complete List of GameSettings — sVATSMessage*, sVats*; FNV Manual — Kill Cam Mode]`

## Ammunition, reloading and weapon switching

- The HUD's first number is the rounds loaded in the weapon; the second is the rounds carried besides the loaded clip. `[documented: FNV Manual — The Game Screen; FNV Manual — Items Menu]`
- The player reloads automatically when the loaded rounds are used up, if compatible ammo is carried. `[documented: FNV Manual — Weapons]`
- Equipping a weapon reloads it from the carried ammunition. A weapon does not come out with the rounds it had when it was last holstered. `[observed: public gameplay reports]`
- The loaded rounds from the previous weapon return to the carried ammo pool, so switching does not create or destroy rounds. `[hypothesis]` Probe: fire 3 rounds from a 12-round 10mm at a known reserve, switch to a second weapon and back, and compare the total of loaded and carried rounds before and after.
- The ammo type list is ordered. The loaded type is the first carried entry, else the list's first entry. `[observed]` Probe: carry only hollow-point ammo for a weapon whose list starts with standard, equip it, and read the loaded type.
- Changing the ammo type in the Pip-Boy or with the ammo hotkey reloads the weapon with the new type. `[documented: Fallout Wiki, Fallout: New Vegas Ammunition — Loading]`
- Each carried weapon instance has its own condition and loaded ammo. `[hypothesis]` Probe: carry two 10mm pistols, damage one, fire the other, and compare their condition and loaded counts.
- Reload timing follows the weapon's reload animation. Per-shell weapons load one round at a time, and firing interrupts the reload. `[documented: public weapon guide; GECK Weapons — Reload Anim]` `[hypothesis]` The exact per-shell list needs a weapon-by-weapon probe.

## Difficulty and Hardcore

### The five difficulty settings

Difficulty changes damage dealt and damage received. It is not Hardcore.

| Setting | Difficulty | Player damage to enemies | Enemy damage to player |
| --- | --- | --- | --- |
| `fDiffMultHPByPCVE` | Very Easy | 200% | — |
| `fDiffMultHPByPCE` | Easy | 150% | — |
| `fDiffMultHPByPCN` | Normal | 100% | — |
| `fDiffMultHPByPCH` | Hard | 75% | — |
| `fDiffMultHPByPCVH` | Very Hard | 50% | — |
| `fDiffMultHPToPCVE` | Very Easy | — | 50% |
| `fDiffMultHPToPCE` | Easy | — | 75% |
| `fDiffMultHPToPCN` | Normal | — | 100% |
| `fDiffMultHPToPCH` | Hard | — | 150% |
| `fDiffMultHPToPCVH` | Very Hard | — | 200% |

`[documented: Fallout Wiki, Difficulty/Fallout: New Vegas]`

- The multipliers apply after DR and DT, so armour is not made less effective by difficulty. `[documented: Fallout Wiki, Damage Threshold — Difficulty]`
- Critical damage is part of the attack before DT, so a critical is also multiplied by difficulty after armour. `[documented: Fallout Wiki, Damage Threshold — Difficulty]`
- The settings are named `ByPC` and `ToPC`, which implies they are player-scoped. NPC-to-NPC damage may use the base values. `[documented: Fallout Wiki, Difficulty/Fallout: New Vegas]` `[hypothesis]` A companion-versus-NPC probe would confirm it.
- `fDifficultyDamageMultiplier`, `fDifficultyDefaultValue`, `fDifficultyMaxValue` and `fDifficultyMinValue` are listed as unused legacy settings; the five `fDiffMultHP*` settings are the used path. `[documented: GECK Unused Game Settings]`
- The five `fDiffMultXP*` settings default to 100 percent. `[documented: Fallout Wiki, Difficulty/Fallout: New Vegas]`
- XP is documented two ways: the shipped manual says difficulty modifies kill XP, while the Fallout Wiki's table lists all five XP multipliers at 100 percent. `[documented: FNV Manual — Gameplay; Fallout Wiki, Difficulty/Fallout: New Vegas]` **Conflict.** Probe one kill at Very Easy and Very Hard.

### Hardcore

Hardcore is a separate toggle and can be changed at any time. It does not change the five damage multipliers. `[documented: Fallout Wiki, Hardcore Mode]`

| Normal | Hardcore |
| --- | --- |
| Stimpaks heal instantly. | Stimpaks heal over time and cannot mend limbs. |
| RadAway removes radiation instantly. | RadAway removes radiation over time. |
| Doctor's Bags heal all limbs fully. | Doctor's Bags heal limbs partially. |
| Stimpaks or any bed heal crippled limbs. | Only a doctor, Doctor's Bag, certain owned beds, Hydra, Healing Poultice, Weapon Binding Ritual or Auto-Doc heal crippling. |
| Ammunition is weightless. | Ammunition has weight. |
| Companions cannot die; they are knocked out. | Companions can die. |
| No dehydration, starvation or sleep deprivation. | H2O, FOD and SLP meters rise and impose penalties up to death. |

`[documented: Fallout Wiki, Hardcore Mode]`

Need thresholds:

| Need | 200 | 400 | 600 | 800 | 1000 |
| --- | --- | --- | --- | --- | --- |
| H2O | -1 END | -1 PER, -2 END | -2 PER, -1 INT, -3 END | -2 PER, -3 END, -2 AGL, -1 INT | death |
| FOD | -1 STR | -2 STR, -1 CHR | -3 STR, -1 PER, -2 CHR | -3 STR, -2 PER, -2 CHR | death |
| SLP | -1 AGL | -1 INT, -2 AGL | -2 INT, -1 END, -3 AGL | -2 INT, -2 END, -3 AGL | death |

`[documented: Fallout Wiki, Hardcore Mode — Status Effects]`

The rates are about 12 H2O per hour, 4.75 FOD per hour and 2.4 SLP per hour of game time. `[documented: Fallout Wiki, Hardcore Mode]`

For combat parity, Hardcore changes sustain and recovery, not the damage formula. The exception is the crippled-limb recovery path: a limb that cannot be healed by a stimpak stays crippled and keeps its accuracy, movement and melee penalties. `[documented: Fallout Wiki, Hardcore Mode; Fallout Wiki, Crippled Limbs (Fallout: New Vegas)]`

## Combat-facing UI and script events

### HUD and messages

- The HUD shows health, AP, ammo, weapon condition, a crosshair and a compass with hostile markers. `[documented: FNV Manual — HUD; GECK Complete List of GameSettings — iHUDMaxCompassNPCTicks]`
- An enemy health bar appears during VATS and after damage. The DT shield icon appears when the hit is at or below the target's DT, and stays for about 3 seconds; a broken shield means armour-piercing has overcome DT. `[documented: Fallout Wiki, Damage Threshold (Fallout: New Vegas)]`
- Critical hits and crippled limbs produce top-left corner messages. `[documented: GECK Complete List of GameSettings — sCriticalStrike, sHeadDamagedMessage, sLeftArmDamagedMessage; Fallout Wiki, Fallout: New Vegas V.A.T.S. — tutorial]`
- Public mods add floating damage numbers and a separate hit marker, which suggests the vanilla HUD does not have them. `[hypothesis]` The health bar and DT shield are the damage readout.
- The kill camera has three modes: Cinematic, Player View and None. It runs on the last enemy of a group. `[documented: FNV Manual — Gameplay; GECK Complete List of GameSettings — fKillCameraTime, fKillCameraCooldown]`
- `fKillCameraTime` defaults to 3.5 seconds and `fKillCameraCooldown` to 20 seconds. `[documented: GECK Complete List of GameSettings]`

### Script blocks and event handlers

| Event | Fires when | Notes |
| --- | --- | --- |
| `OnHit` | An actor is hit, optionally filtered by attacker | Runs after the hit. On a weapon script, runs when the weapon hits any actor, optionally filtered. `[documented: GECK OnHit; GECK Begin]` |
| `OnHitWith` | The scripted target is hit by a weapon, optionally filtered | Runs after damage. Does not work on a weapon. `[documented: GECK OnHitWith]` |
| `OnFire` | A scripted weapon is fired | New Vegas only. `[documented: GECK Begin]` |
| `OnDeath` | The scripted actor is killed, optionally filtered by killer | Runs after `fDyingTimer` (2 seconds in vanilla). `[documented: GECK OnDeath]` |
| `OnStartCombat` | The actor enters combat, optionally with a target | Runs once. `[documented: GECK Begin; GECK OnStartCombat]` |
| `OnCombatEnd` | The actor drops out of combat | Runs once. `[documented: GECK OnCombatEnd]` |
| `OnMagicEffectHit` | The actor is hit by a magic effect, optionally filtered | `[documented: GECK Begin]` |
| `ScriptEffectStart` / `Update` / `Finish` | A magic effect starts, ticks or ends | Runs on the target. `[documented: GECK Begin; GECK ScriptEffectStart]` |

The NVSE event handlers have different timing:

- `OnHit` and `OnHitWith` event handlers run **before** damage, unlike the object-script blocks. `[documented: GECK NVSE Event Handling]`
- `OnDeath` passes the killed actor and killer. `[documented: GECK NVSE Event Handling]`
- `OnStartCombat` does not re-fire when loading a save where combat was already active. `[documented: GECK NVSE Event Handling]`
- `GetHitAttacker`, `GetHitProjectile`, `GetHitWeapon`, `GetHitHealthDamage` and `GetHitLimbDamage` read the current hit from `OnHit`, `OnHitWith` or an ammo impact script. `[documented: GECK GetHitAttacker, GetHitProjectile]`
- The JIP `SetOnHitEventHandler` also runs before damage and exposes the struck actor as `this`; it fires once per shotgun pellet and up to three times for an explosion. `[documented: GECK SetOnHitEventHandler]`
- JIP adds hit, health-damage and crippled-limb event handlers; these are extensions, not vanilla block types. `[documented: GECK SetOnHitEventHandler; JIP LN NVSE documentation]`

Event ordering is the hard part. The public documentation establishes:

- An ammo impact script's `ScriptEffectStart` runs before the ammo damage.
- A weapon enchantment effect runs after the weapon hit.
- The object-script `OnHit`/`OnHitWith` run after damage.
- The NVSE `OnHit`/`OnHitWith` handlers run before damage.
- `OnDeath` waits for `fDyingTimer`.
- An explosion can produce several hit events: projectile, no reference and explosion. `[documented: GECK GetHitProjectile — Notes]`

**Hypothesis.** A single trigger pull can therefore emit: ammo impact script (pre-damage), NVSE OnHit (pre-damage), damage application, object OnHit (post-damage), explosion events, death timer and OnDeath. The exact frame relationship and the order between the corner message, the kill camera and `OnDeath` need a named-boundary capture. `[hypothesis]`

## Determinism and tolerances

Combat has more random inputs than any other subsystem:

- The critical roll.
- The spread cone.
- Projectile scatter, tracer chance and debris.
- Explosion fragment spread and impulse.
- AI hit, burst, cover and flee chances.
- Loot and condition rolls.

`[documented: GECK Complete List of GameSettings]` See [Runtime](runtime.md#random-numbers).

The random service is mapped in [Runtime](runtime.md#random-numbers). A fixed seed and a fixed input timeline must reproduce the same result on the same build and platform; cross-platform comparisons use bounded tolerances. See [ADR 0009](../adr/0009-engine-parity-contract.md).

Suggested comparison classes:

- **Exact:** hit/miss, critical yes/no, death yes/no, AP total, a body part's crippled state at a fixed state.
- **Bounded:** damage within one point, projectile impact within a small distance, spread angle within a measured tolerance, explosion impulse direction.
- **Statistical:** pellet distribution, burst spread, debris and multi-body explosions.

See [Acceptance](acceptance.md#tolerances) for the comparison model. `[hypothesis]` The one-point damage bound is enough for integer health; the public formulas contain floating-point steps and rounding that are not fully documented.

## Candidate checks before design

1. **Damage order.** Fix weapon, ammo, skill, condition, target DR/DT and difficulty. Record the health delta for a normal hit, a critical hit, a sneak critical and a headshot. Confirms DR-before-DT, the 20 percent floor, and whether location/sneak/difficulty sit before or after DT.
2. **Condition curves.** Use one weapon at 100, 75, 50, 25 and 1 percent condition and one armour at the same values. Confirms the damage and DT curves and the jam/rate-of-fire brackets.
3. **Arm-condition term.** Cripple one and both arms with a one-handed and a two-handed melee weapon. Confirms whether the penalty is the formula's 20/40 percent or the wiki's 5/10 percent.
4. **Critical chance.** Set Luck, weapon multiplier, fire rate and VATS state. Record the hit rate over many trials. Confirms the automatic division, the VATS bonus and the 0–100 clamp.
5. **Spread degrees.** Fire a fixed weapon from a rest at a wall at several ranges. Measure the impact distribution and compare with the `5.955` conversion and the WSp curve. The Fallout Wiki summary uses a different `0.0175` factor; the probe must decide which conversion is real.
6. **VATS hit chance.** Sweep range, skill, condition, target size and body part. Record the displayed chance and the actual hit rate. Confirms the area-ratio hypothesis, the 95 cap and the melee 100/0 rule.
7. **VATS damage and criticals.** Compare player-taken damage in and out of VATS; compare critical rate in and out; fire a shotgun in VATS. Confirms 75 percent, +5 percent, one-pellet critical and no extra durability.
8. **AP.** Queue one, two and three shots with and without Math Wrath/Fast Shot/Trigger Discipline. Confirms per-shot decimal cost and final-total rounding; queue a reload.
9. **Melee and power attacks.** Record reach at fixed actor scale, the standing/forward/back/side power-attack multipliers, the special-attack damage and AP, and the crippled-leg lockout.
10. **Body parts and crippling.** Hit each part at a fixed damage. Record health damage, limb condition, cripple threshold, the head/torso/arm/leg effects and the weapon-drop/explode rule.
11. **Dismemberment.** Use a weapon with each `On Hit` mode and a high-damage critical on a severable and an explodable part. Record hit-time versus death-time severing, debris and the limb replacement.
12. **Explosion knockdown.** Hit a fixed Agility actor at several health fractions and distances. Confirms the formula, the two thresholds and the Always/By Formula/Never flags.
13. **Mines.** Place a mine, approach with different Explosives skill, disarm it, shoot it and reverse-pickpocket it. Confirms proximity, timer scaling, disarm XP, destruction and the inventory timer.
14. **Magic effects.** Apply one effect twice, apply two effects sharing a base effect, apply a hostile effect with and without resistance, and let a condition turn off at the interval. Confirms stacking, resistance rounding and the 1-second condition tick.
15. **Magic impact order.** Use an ammo impact script, a weapon enchantment and an explosion enchantment. Record the order of `ScriptEffectStart`, damage, `OnHit` and `OnMagicEffectHit`.
16. **Difficulty.** Record player-to-enemy and enemy-to-player damage at all five settings with fixed DR/DT. Record kill XP at Very Easy and Very Hard. Confirms the table and the XP conflict.
17. **Hardcore.** Record stimpak healing over time, limb healing, ammo weight, companion death and each need threshold. Confirms the sustain changes without a damage-formula change.
18. **UI and event order.** Capture the health bar, DT shield, critical/crippled messages, kill camera, NVSE pre-damage event, object post-damage event and `OnDeath`. Confirms the event order and the 3-second shield.

## Open decisions

1. **Damage order after DT.** The public guide puts location, sneak, ammo, difficulty, perks and chems after DT, but does not prove the order. Which terms are before DR, between DR and DT, and after DT? `[hypothesis]`
2. **Arm-condition penalty.** The GECK formula with defaults produces 20/40 percent at one/two crippled arms, while the wiki reports 5/10 percent. Which is the shipped behaviour, and does the term apply to base damage or to the final hit? `[hypothesis]`
3. **Location multiplier.** Is the body-part damage multiplier applied to health damage, limb-condition damage, or both? Does it sit before or after DT? `[hypothesis]`
4. **Critical and DR/DT.** The GECK says critical damage does not ignore DR and is added before armour; the public guide applies DR to the critical and DT after it. Confirm the exact order and whether `Better Criticals` multiplies only the critical portion. `[hypothesis]`
5. **VATS hit chance.** The full formula is not public. Is the area-ratio model correct? What do `fVATSHitChanceMult`, `fVATSSkillFactor`, `fVATSStealthMult` and `fVATSDistanceFactor` actually scale? `[decomp lead]` `[hypothesis]`
6. **VATS setting conflicts.** The GECK page lists 15 percent critical, 0.1 player damage and 5x weapon damage; the Fallout Wiki reports 5 percent and 75 percent and no extra durability. Which values are in the shipped settings, and which settings are dead Fallout 3 leftovers? `[hypothesis]`
7. **Sneak timing.** Is the sneak check made when the shot leaves or when it lands? Does an explosion ever count as a sneak attack? Does a multi-projectile weapon roll the multiplier once or per projectile? `[hypothesis]`
8. **Burst criticals.** The public pages disagree on whether an automatic VATS burst rolls one critical or one per bullet, and the shotgun VATS bug applies one critical to one pellet. What is the exact per-projectile rule? `[hypothesis]`
9. **Projectile hit order.** Does the projectile hit event precede the explosion event, the body-part damage and the `OnHit` block? How many `OnHit` events does one explosion produce? `[decomp lead]` `[hypothesis]`
10. **Explosion falloff and orientation.** The force curve is not public; the orientation rules are public but the exact normal/right-angle construction and the LOS buffer are not. What is the damage falloff inside the radius? `[hypothesis]`
11. **Mine rules.** Which faction/ownership check spares an actor? Is the Explosives skill read at placement or at detonation? What is the exact disarm formula and the `Calculate Mine Explode Chance` contribution? `[hypothesis]`
12. **Dismemberment thresholds.** What damage, critical or `On Hit` mode severs or explodes a living limb? Are the `Explodable` chance and debris count per hit or per death? `[hypothesis]`
13. **Active-effect stacking.** Does a repeated actor effect refresh, replace or stack? Do two different ingestibles sharing a base effect stack? How does the save store the remaining duration? `[hypothesis]`
14. **Magic resistance.** Which resistance actor value does each effect use, and how is the magnitude rounded? Does `Script Effect Always Applies` bypass only resistance or also conditions? `[hypothesis]`
15. **Magic in the shipped game.** Which shipped effects actually use bolt/spray/fog projectiles, and which are only script effects? Is there any NPC casting path that the player can observe? `[hypothesis]`
16. **Difficulty scope.** Does difficulty affect NPC-to-NPC damage, companion damage and kill XP? The settings are player-scoped by name, but the manual says XP changes. `[hypothesis]`
17. **Hardcore and combat.** Do the Hardcore needs penalties stack with crippled-limb penalties? Does a Hardcore stimpak's heal-over-time tick use the same effect timer as a normal actor effect? `[hypothesis]`
18. **UI event order.** The object `OnHit` is after damage; the NVSE `OnHit` is before. Where do the corner message, the DT shield, the kill camera and `OnDeath` sit relative to those? `[hypothesis]`
19. **Spread degrees.** The GECK page's in-game measurement uses `5.955` degrees per spread unit; the Fallout Wiki's summary uses `0.0175`. Which conversion is correct, and is the quoted degrees figure a cone diameter or a half-angle? `[hypothesis]`
20. **Elemental damage.** Which shipped effects and creature attacks use Fire, Poison, Electric, Frost, Energy and EMP resistance, and which resistances are legacy? `[hypothesis]`

## Sources

### Public documentation

- GECK Wiki: [Weapon Damage Formula](https://geckwiki.com/index.php/Weapon_Damage_Formula), [Critical Hit Chance Formula](https://geckwiki.com/index.php/Critical_Hit_Chance_Formula), [Gun Spread Formula (New Vegas)](https://geckwiki.com/index.php/Gun_Spread_Formula_(New_Vegas)), [VATS Settings](https://geckwiki.com/index.php/VATS_Settings), [Explosion](https://geckwiki.com/index.php/Explosion), [Explosion Knockdown Formula](https://geckwiki.com/index.php?title=Explosion_Knockdown_Formula), [Projectile](https://geckwiki.com/index.php/Projectile), [Body Part](https://geckwiki.com/index.php/Body_Part), [Armor](https://geckwiki.com/index.php/Armor), [Weapons](https://geckwiki.com/index.php/Weapons).
- GECK Wiki: [Base Effect](https://geckwiki.com/index.php/Base_Effect), [Actor Effect](https://geckwiki.com/index.php/Actor_Effect), [Effect Item](https://geckwiki.com/index.php/Effect_Item), [Ingestible](https://geckwiki.com/index.php/Ingestible), [ScriptEffectStart](https://geckwiki.com/index.php/ScriptEffectStart), [AddSpell](https://geckwiki.com/index.php/AddSpell), [CastImmediate](https://geckwiki.com/index.php/CastImmediate).
- GECK Wiki: [Begin](https://geckwiki.com/index.php/Begin), [OnHit](https://geckwiki.com/index.php/OnHit), [OnHitWith](https://geckwiki.com/index.php/OnHitWith), [OnDeath](https://geckwiki.com/index.php/OnDeath), [OnStartCombat](https://geckwiki.com/index.php/OnStartCombat), [OnCombatEnd](https://geckwiki.com/index.php/OnCombatEnd), [GetHitAttacker](https://geckwiki.com/index.php/GetHitAttacker), [GetHitProjectile](https://geckwiki.com/index.php/GetHitProjectile), [NVSE Event Handling](https://geckwiki.com/index.php?title=NVSE_Event_Handling), [SetOnHitEventHandler](https://geckwiki.com/index.php?title=SetOnHitEventHandler).
- GECK Wiki: [Complete List of GameSettings](https://geckwiki.com/index.php?title=Complete_List_of_GameSettings), [Settings](https://geckwiki.com/index.php/Settings), [SetExplosionFlag](https://geckwiki.com/index.php?title=SetExplosionFlag), [Entry Point](https://geckwiki.com/index.php/Entry_Point), [Form Type IDs](https://geckwiki.com/index.php/Form_Type_IDs), [GetVATSValue](https://geckwiki.com/index.php/GetVATSValue), [SetGlobalTimeMultiplier](https://geckwiki.com/index.php/SetGlobalTimeMultiplier), [Bethsoft Tutorial — Mines](https://geckwiki.com/index.php/Bethsoft_Tutorial_Non-NPC_population).
- GECK Wiki: [Stats List](https://geckwiki.com/index.php/Stats_List), [Unused Game Settings](https://geckwiki.com/index.php/Unused_Game_Settings), [WaterType](https://geckwiki.com/index.php/WaterType), [Engine Bugs (Fallout: New Vegas)](https://geckwiki.com/index.php?title=Engine_Bugs_%28Fallout_New_Vegas%29), [Combat Style](https://geckwiki.com/index.php/Combat_Style), [FAQ](https://geckwiki.com/index.php/FAQ).
- JIP LN NVSE: [SetOnHitEventHandler](https://geckwiki.com/index.php?title=SetOnHitEventHandler), [SetOnHealthDamageEventHandler](https://geckwiki.com/index.php?title=SetOnHealthDamageEventHandler), [SetOnCrippledLimbEventHandler](https://geckwiki.com/index.php?title=SetOnCrippledLimbEventHandler) — public extension documentation for the combat event handlers.
- fopdoc: [WEAP](https://tes5edit.github.io/fopdoc/FalloutNV/Records/WEAP.html), [ARMO](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ARMO.html), [AMMO](https://tes5edit.github.io/fopdoc/FalloutNV/Records/AMMO.html), [AMEF](https://tes5edit.github.io/fopdoc/FalloutNV/Records/AMEF.html), [PROJ](https://tes5edit.github.io/fopdoc/FalloutNV/Records/PROJ.html), [EXPL](https://tes5edit.github.io/fopdoc/FalloutNV/Records/EXPL.html), [SPEL](https://tes5edit.github.io/fopdoc/FalloutNV/Records/SPEL.html), [ENCH](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ENCH.html), [MGEF](https://tes5edit.github.io/fopdoc/FalloutNV/Records/MGEF.html), [ALCH](https://tes5edit.github.io/fopdoc/FalloutNV/Records/ALCH.html), [BPTD](https://tes5edit.github.io/fopdoc/FalloutNV/Records/BPTD.html), [PERK](https://tes5edit.github.io/fopdoc/FalloutNV/Records/PERK.html), [Effect](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/Effect.html), [IPDS](https://tes5edit.github.io/fopdoc/FalloutNV/Records/IPDS.html), [Actor Values](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Values/Actor%20Values.html).
- Fallout Wiki: [Fallout: New Vegas Combat](https://fallout.wiki/wiki/Fallout:_New_Vegas_Combat), [Damage Threshold](https://fallout.wiki/wiki/Damage_Threshold_(Fallout:_New_Vegas)), [Damage Resistance](https://fallout.wiki/wiki/Damage_Resistance_(Fallout:_New_Vegas)), [Critical Hit](https://fallout.wiki/wiki/Critical_Hit), [Critical Chance](https://fallout.wiki/wiki/Critical_Chance_(Fallout:_New_Vegas)), [Sneak Attack Critical](https://fallout.wiki/wiki/Sneak_Attack_Critical), [Equipment Condition](https://fallout.wiki/wiki/Equipment_Condition).
- Fallout Wiki: [Fallout: New Vegas V.A.T.S.](https://fallout.wiki/wiki/Fallout:_New_Vegas_V.A.T.S.), [Action Points](https://fallout.wiki/wiki/Action_Points_(Fallout:_New_Vegas)), [Special Attack](https://fallout.wiki/wiki/Special_Attack_(Fallout:_New_Vegas)), [Crippled Limbs](https://fallout.wiki/wiki/Crippled_Limbs_(Fallout:_New_Vegas)), [Weapon Spread](https://fallout.wiki/wiki/Fallout:_New_Vegas_Weapon_Spread), [Aim Down Sights](https://fallout.wiki/wiki/Aim_Down_Sights), [Difficulty](https://fallout.wiki/wiki/Difficulty/Fallout:_New_Vegas), [Hardcore Mode](https://fallout.wiki/wiki/Hardcore_Mode), [Unarmed Damage](https://fallout.wiki/wiki/Unarmed_Damage_(Fallout:_New_Vegas)).
- Fallout: New Vegas manual: [Gameplay options](https://images.fallout.wiki/b/bf/FNV_Manual.pdf) — difficulty, Hardcore Mode and Kill Cam Mode. `[documented: FNV Manual]`

### Repository documents

- [Physics](physics.md) — projectile flight, explosion impulse, collision layers and raycasts.
- [Actors and animation](actors-animation.md) — actor values, weapon animation, death, ragdoll and limb execution.
- [AI and navmesh](ai-navmesh.md) — combat goals, cover, flee, detection and target selection.
- [Acceptance](acceptance.md) — scenario layers, event comparison and tolerances.
- [Runtime](runtime.md) — frame order, AI and combat phase, random streams and pause gates.
- [Formats and DLC](formats-dlc.md) — record families and load order.
- [ADR 0009](../adr/0009-engine-parity-contract.md) — engine parity contract and value provenance.

### Decompilation leads

Unit paths are relative to the reference source root and locate a behaviour only; none is a name to copy into code:

- `fallout_shared/combatformulas.cpp`, `combatformulas_weapon.h`, `combatformulas_actor.h` — weapon damage, armour condition, critical chance, VATS chance, knockback and damage multipliers.
- `fallout/ai/combat/hitdata.cpp`, `hitdata_o2_variant_od_oy_noo2_variant.cpp` — hit data, critical strike, limb damage and dismemberment decisions.
- `fallout/interface/menus/vatsmenu.cpp`, `fallout/ai/combat/vats.cpp` — VATS target list, AP, chance display and command data.
- `fallout/ai/combat/projectile.cpp`, `missileprojectile.cpp`, `beamprojectile.cpp`, `flameprojectile.cpp`, `grenadeprojectile.cpp` — projectile flight, impact, explosion trigger and mine handling.
- `fallout/ai/combat/explosion.cpp`, `fallout_shared/bgsexplosion.cpp` — blast damage, knockdown and impulse leads.
- `fallout_shared/bgsbodypart.cpp`, `bgsbodypartdata.cpp` — body-part defaults, damage multiplier, condition actor value and severable/explodable data.
- `fallout_shared/magic/magicformulas.cpp`, `magicsystem.cpp`, `spellitem.cpp`, `fallout/magic/magiccaster.cpp`, `magictarget.cpp` — effect cost, resistance, application and magic projectile leads.
- `fallout/ai/actor.cpp`, `highprocess.cpp`, `lowprocess.cpp` — hit application, crippling, dismemberment, death, combat state and HUD messages.

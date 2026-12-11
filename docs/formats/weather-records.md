# Weather, climate and global records

`WTHR` supplies the sky and lighting colours. `CLMT` selects the weather pool and
the day boundaries. `GLOB` gates weather entries through a float value. A
worldspace points at its climate with `CNAM`.

## `WRLD` climate

`WRLD` / `CNAM` is the climate FormID. The parent worldspace climate is inherited
when the parent-use flag `PNAM & 0x0010` is set. Exterior cells use the
worldspace climate; an interior uses its own `XCCM` only when it behaves like an
exterior.

## `WTHR`

| Field | Layout | Meaning |
| --- | --- | --- |
| `NAM0` | 240 bytes | Ten colour groups, six RGBA slots each |
| `FNAM` | six `float32` | Day near, day far, night near, night far, day power, night power |
| `DATA` | 15 bytes | Wind, cloud speeds, transition delta, sun glare and damage, precipitation and thunder bytes, classification, lightning RGB |

`NAM0` groups are stored in this order:

1. Sky upper
2. Fog
3. Unused
4. Ambient
5. Sunlight
6. Sun
7. Stars
8. Sky lower
9. Horizon
10. Unused

Each group holds six slots in `Sunrise`, `Day`, `Sunset`, `Night`, `HighNoon`,
`Midnight` order. A colour is `red`, `green`, `blue`, `alpha` bytes; shipped
weather alpha is zero. The sky colour blend only selects the first five slots:
`Sky::FillColorBlend` uses Sunrise, Day, Sunset, Night and HighNoon. The sixth
`Midnight` slot is stored but never read by that path, and shipped records often
leave it zero or carry only a sentinel colour. Do not expose it as a sky preset.

`DATA` is 15 bytes:

| Offset | Field |
| --- | --- |
| 0 | Wind speed |
| 1 | Cloud speed, lower |
| 2 | Cloud speed, upper |
| 3 | Transition delta |
| 4 | Sun glare |
| 5 | Sun damage |
| 6 | Precipitation begin fade-in |
| 7 | Precipitation end fade-out |
| 8 | Thunder begin fade-in |
| 9 | Thunder end fade-out |
| 10 | Thunder frequency |
| 11 | Classification |
| 12 | Lightning red |
| 13 | Lightning green |
| 14 | Lightning blue |

## `CLMT`

`WLST` is an array of 12-byte entries:

| Field | Type |
| --- | --- |
| Weather | `FormID` |
| Chance | `int32` |
| Global | `FormID`, or zero |

`TNAM` is six bytes: sunrise begin, sunrise end, sunset begin, sunset end,
volatility, and packed moon bits with the phase length. The default bytes are
`36, 48, 108, 120, 0, 0x83`.

A weather entry is eligible when its chance is positive and its optional global
is non-zero. The first eligible entry is the deterministic pick for the current
world streaming slice. Chance weighting and hourly weather changes are later
work.

A weather change blends from the previous weather to the new one. `DATA[3]` is
the transition delta: the duration is `fWeatherTransMin + (fWeatherTransMax -
fWeatherTransMin) * delta / 255` game hours. The shipped defaults are `0.01`
and `0.25`, and New Vegas weathers store `255`, so a change takes 15 game
minutes. Sky colours and both fog distance pairs blend by the elapsed fraction.

## `GLOB`

`FLTV` holds the current float value. The weather slice reads it only to decide
whether a gated weather entry is active.

## Shipped example

`WastelandNV` uses `NVDefaultClimate` (`0x0008809B`). Its list contains
`NVWastelandClearNight` gated by `VNight` (`FLTV 0`) and `NVWastelandClear` at
100 percent with no global. The active weather is therefore
`NVWastelandClear`, whose day sky-upper colour is `(50, 71, 135)`, horizon
`(221, 233, 236)`, fog `(150, 168, 190)`, and fog range `(-10, 200000)`.

The renderer uses the sky-upper, horizon and sky-lower slots as the three
gradient colours, the fog slot as the background clear colour and distance-fog
colour, the ambient slot as ambient light, and the sunlight slot as directional
light. The original fills ten `SkyColor` slots in the same order and copies
three of them into the sky shader's `Color0` to `Color2` constants.

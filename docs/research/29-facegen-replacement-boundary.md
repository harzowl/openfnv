# FaceGen replacement boundary

This research answers [#29](https://github.com/harzowl/openfnv/issues/29): whether faces
can be reproduced from the shipped data without the FaceGen SDK, what cannot be
reproduced, and what visual test measures the result. Findings come from the pinned
`momusdigital/fnv_decomp` checkout, the public FaceGen SDK file-format documentation,
and the record formats already documented in `docs/formats/esm.md`; they remain
hypotheses until a retail capture confirms them. No decompiler identifiers or code are
copied here.

## 1. What the game owns

The ticket counts 320 game-owned FaceGen functions and a three-function SDK
matrix-helper surface. In the manifest, the game-owned functions group as follows:

| Family            | Functions | Responsibility                                                                                                                            |
| ----------------- | --------: | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Manager           |       116 | Initialise FaceGen, load/lookup models and tri/egm/egt data, named expression/phoneme/modifier tables, palettes, texture/model allocation |
| Model             |        45 | One head model's source data, mesh/texture parts and lifetime                                                                             |
| Animation data    |        50 | Per-face keyframe channels, expressions, phonemes, modifiers and custom morph weights                                                     |
| Face nodes        |        38 | Scene nodes that carry the generated face mesh/texture and update it                                                                      |
| Morph data        |        27 | Build differential and statistical morph sets from `.tri`/morph data, expression/phoneme/modifier/hair mapping                            |
| Keyframes         |        27 | Key values, weighted attributes, interpolation and blending                                                                               |
| Morph application |        14 | Apply differential/statistical vertex morphs and vertex-buffer updates                                                                    |
| Image lifetime    |         1 | FaceGen image allocation/release                                                                                                          |

The three SDK helpers are only small matrix-template primitives. The proprietary FaceGen
library core is absent from the reconstruction and cannot be linked into a GPL project;
the observable morph math, however, sits on the game side and the data-driven part is
described by public file formats.

## 2. Data a face is made from

- **Head mesh and skin:** the playable races use the shipped human head mesh, skeleton
  and skin texture, with separate male/female heads. Race/sex determine the base model
  and attachment slots; all four playable races share the human head geometry layout.
- **Face values on records:** race and actor-base records carry shape and texture
  FaceGen value arrays in standard deviations of the FaceGen sample: symmetric shape
  modes, asymmetric shape modes and texture modes. Choosing a preset copies the
  preset's values into the player record; the race contributes its own baseline.
- **Morph basis files:** the head `.egm` carries shape-mode coefficients over mesh
  vertices (symmetric and asymmetric sets); the `.egt` carries texture-mode
  coefficients over texture pixels (including body skin-tone mapping); the `.tri`
  carries speech, expression and blink differential/statistical morphs. A face combines
  base geometry/texture plus the weighted basis modes.
- **Named controls:** the shipped `si.ctl` controls file describes shape, asymmetry and
  texture controls as named linear directions over the basis, plus race/age/gender
  directions. The game applies a control by projecting its value onto those directions
  and moving the record's FaceGen values; the SDK is not needed to evaluate the linear
  combination. The exact sign, offset and range convention must be matched against the
  oracle before sliders are exposed.
- **Runtime expression data:** expressions, phonemes and modifiers are named morph sets
  built from the `.tri` differential arrays, with statistical entries replacing
  differential entries of the same name. `.lip` files feed phoneme/expression weights
  through this runtime; the channel/time contract belongs to #31.
- **Pre-baked head assets:** named NPCs can have shipped baked face textures and models
  under the game's face-mod folders, while the player and arbitrary generated presets
  do not. A replacement must use the shipped baked assets where the data names them and
  generate faces where it does not; whether the original mixes both for every NPC is an
  oracle question.

## 3. Decision

Faces are reproducible from the shipped data without the FaceGen SDK.

- Implement an independent generator in the formats/model layers:
  - a FaceGen data reader for `.egm`, `.egt`, `.tri` and `.ctl`;
  - a head generator that evaluates symmetric/asymmetric shape modes on the head mesh,
    texture modes on the skin texture, race/sex baseline and preset values;
  - a runtime morph applier that adds expression/phoneme/modifier/custom deltas to the
    generated mesh/texture with the same channel ordering used by #31;
  - renderer input as the final head mesh vertices/normals and generated skin texture,
    with the existing skeleton/biped slot system owning attachment.
- Use shipped baked head assets for records that name them; generate the player and
  presets from the same data path. There is no proprietary runtime dependency and no
  requirement to reproduce the SDK's internal object layout.
- Keep morph evaluation in project code, not shaders alone, so the generated vertices,
  normals and texture pixels can be sampled and compared directly. GPU upload is a
  renderer detail.
- Race/sex and all face-preset data remain ordinary game data: the four playable races,
  male/female heads, facial hair, brows, eyes and hair colour are selected from records.
  Full named-slider parity is a later UI layer over the same `si.ctl` evaluator; the
  opening slice only needs race/sex, head/hair/eye preset and live 3D preview.
- Body-shape morphing is out of scope because the shipped base assets provide no body
  shape basis; body skin texture modes are included. Hair physics and facial animation
  authoring are out of scope; shipped `.tri`/`.lip` data is consumed.

## 4. Boundary with other subsystems

- #31 owns animation timing, bone poses and the per-tick exposure of morph weights.
  #29 owns the meaning and evaluation of those weights over face geometry/texture.
- #526 owns the character-identity fields and the opening appearance presets.
- #527 owns the live 3D preview, actor rendering and skeleton attachments. It consumes
  the generated head mesh/texture and does not reimplement morph math.
- #413/#416 own the menu flow; sliders use the #29 control evaluator when the full
  control surface lands.
- Save data stores the record's FaceGen value arrays and race/sex/preset selections, not
  baked vertices or generated texture bytes.

## 5. Visual and numeric tests

The parity gate has two layers: data/numeric tests in the repository and a maintainer
visual test; visual comparison remains diagnostic under ADR 0007.

- **Data tests:** decode a synthetic `.egm`/`.egt`/`.tri`/`.ctl` fixture, check mode
  counts, vertex/texel indices, control direction lengths and that applying a single
  mode with weight 1 and then -1 restores the base exactly. Apply known combinations and
  compare generated vertex positions, normals and texture pixels against golden values.
  On retail data, check that every playable race/sex has a basis and that every opening
  preset's referenced modes resolve.
- **Retail numeric probes:** from a fixed save, sample generated head vertices and
  texture values for a small set of presets (one per race/sex and two asymmetric or
  extreme presets) through the game's own exposed state or a controlled capture path;
  compare against the generator at 0.1 game-unit vertex tolerance and 1/255 texture
  channel tolerance after the interpolation rule is matched. Normals compare by angular
  tolerance of 1 degree.
- **Named visual test `facegen-presets`:** the maintainer captures the four races and
  both sexes at preset 1 plus the most extreme symmetric and texture presets from fixed
  front, three-quarter and profile cameras with neutral lighting and plain background.
  OpenFNV renders the same camera/size/material and compares silhouettes and landmarks:
  initial tolerance is silhouette intersection-over-union of at least 0.98, eye/nose/
  mouth anchor mean error at most 2 pixels at 512×512, and mean generated-skin colour
  absolute error at most 2/255 per channel on the head mask. Differences caused only by
  the renderer's shader/lighting are removed by rendering the same generated albedo
  under the neutral harness; they are not a waiver for wrong geometry or texture.
- **Expression/lip check:** a fixed dialogue line with its `.lip` is sampled for all 33
  channels; this is the #31 animation trace, not a pixel test.
- **Failure policy:** wrong mode count, missing basis, wrong race/sex baseline, wrong
  texture composition or wrong control sign is a parity failure. GPU floating-point
  rounding inside the final transform is permitted within the tolerances above.

## 6. Open oracle questions

1. Exact order of race baseline, preset values and control directions, and whether the
   saved values are the sum or the delta from race baseline.
2. Normal and tangent recomputation rule after shape morphing, plus wrinkle/detail
   modulation texture application.
3. Texture-mode interpolation and sRGB/linear space; body skin-tone modes versus head
   texture modes.
4. Which NPC records use shipped baked heads/textures and which combine baked texture
   with runtime geometry.
5. Precise `si.ctl` control range/offset and the repeated/duplicate control labels.
6. Whether `.tri` statistical entries replace differential entries at load for every
   morph class and how custom morph slots are populated.

# Parity ledger

The ledger is [`parity/ledger.tsv`](../../parity/ledger.tsv): one row per unique function address in the pinned reference. It makes coverage measurable and stops a function from being silently dropped.

## Pin

| Field               | Value                                                              |
| ------------------- | ------------------------------------------------------------------ |
| Repository          | `momusdigital/fnv_decomp`                                          |
| Commit              | `091be58e3187654bc499bb8827dd26da43e92f06`                         |
| Game                | Fallout: New Vegas 1.4.0.525, Steam app 22380                      |
| Manifest            | `build/units.json`                                                 |
| Manifest SHA-256    | `2480b5f982db573f3385413d001a9c060836254dfeb84636dbc254db5225fcac` |
| Units               | 2,989 manifest entries, 2,979 distinct source paths                |
| Function rows       | 68,667                                                             |
| Unique functions    | 68,657                                                             |
| Duplicate addresses | 10                                                                 |

The pin is in [`parity/pin.toml`](../../parity/pin.toml). Updating it is a reviewed change: regenerate the ledger, regenerate the baseline and run the checker.

## Scope classification

The rules are in [`parity/classification.toml`](../../parity/classification.toml).

| Scope        | Rule                                         |  Count |
| ------------ | -------------------------------------------- | -----: |
| `game`       | Everything not matched by another rule       | 22,001 |
| `middleware` | Havok, Gamebryo, SpeedTree and zlib prefixes | 11,086 |
| `generated`  | `src/generated/`                             | 21,936 |
| `staging`    | `src/staging/`                               | 13,302 |
| `unmapped`   | `src/unmapped/`                              |    332 |

The six official add-ons add no executable units. DLC parity is plugin and archive loading plus acceptance scenarios, tracked by the DLC tickets.

## Columns

| Column      | Meaning                                                                                                       |
| ----------- | ------------------------------------------------------------------------------------------------------------- |
| `address`   | The function's 32-bit address in the pinned build, lower-case `0x` plus eight hex digits.                     |
| `unit`      | A stable 12-hex id: the prefix of the SHA-256 of the reference source path. The path itself is not published. |
| `area`      | The top-level subsystem: `fallout`, `fallout_shared`, `gamebryo`, `havok`, `zlib` and so on.                  |
| `scope`     | `game`, `middleware`, `generated`, `staging` or `unmapped`.                                                   |
| `status`    | The coverage state.                                                                                           |
| `rust_path` | The repository file that implements or replaces the function. Empty until covered.                            |
| `test`      | The test that proves it, or a test path under the repository. Empty until covered.                            |
| `note`      | The reason for an exclusion or a triage row.                                                                  |

## Statuses

| Status        | Meaning                                          | Required fields             |
| ------------- | ------------------------------------------------ | --------------------------- |
| `not-started` | In scope, no implementation yet.                 | None.                       |
| `partial`     | A tested subset exists; the note names the gaps. | `rust_path`, `test`, `note` |
| `implemented` | A Rust implementation exists.                    | `rust_path`, `test`         |
| `verified`    | The retail oracle confirms the implementation.   | `rust_path`, `test`         |
| `replacement` | A middleware replacement covers the function.    | `rust_path`, `test`         |
| `excluded`    | Compiler or linker output, outside game scope.   | `note`                      |
| `triage`      | Staging or unmapped code with no subsystem yet.  | `note`                      |

Rules the checker enforces:

- `generated` rows are always `excluded`.
- `staging` and `unmapped` rows are always `triage` until they are reclassified into a real scope.
- `game` rows are `not-started`, `partial`, `implemented`, `partial-verified` or `verified`.
- `middleware` rows are `not-started`, `partial`, `partial-verified`, `replacement` or `verified`.
- A `partial` row names the test for the implemented subset and the missing behaviour in `note`. It is progress, not parity.
- `partial-verified` and `verified` need an entry in [`parity/confirmations.toml`](../../parity/confirmations.toml): end-user, date, scope (`partial` or `full`) and evidence. Only the maintainer adds one, after the end-user reports the result. A partial confirmation changes only that function; every other row stays as it was.
- A covered row has an existing `rust_path` and a non-empty `test`.
- An excluded or triage row has no `rust_path`, no `test` and a `note`.

## Per-function tests

Every row marked `partial`, `implemented`, `partial-verified`, `verified` or `replacement` names a test. The test must exercise that function's observable behaviour; compiling the function or rendering a scene is not enough unless that is its behaviour. A `partial` test covers the subset the row claims and the note names the rest.

- Rust test: `<path>::<test_name>`.
- Oracle test: `<scenario>#<label>`.
- One test may cover several functions only when it asserts each function's output. Every row names it.
- Visual comparison is diagnostic. Use it when the maintainer reports a visual mismatch; it is not a required gate.
- The checker requires a non-empty `test` and, when the value contains a path, checks that the file exists. Review and the oracle verify the assertion itself.

The rule is [ADR 0006](../adr/0006-per-function-parity-evidence.md).

## Unit ids

The public ledger does not publish reference source paths or symbol names. A unit is a 12-hex prefix of the SHA-256 of its source path. To map the ids back locally:

```sh
python3 tools/parity/ledger.py generate \
  --reference "$OPENFNV_REFERENCE_DIR" \
  --unit-map .scratch/parity-unit-map.tsv
```

Keep the unit map in `.scratch` or another private directory. Never commit it, a reference source path or a symbol name.

## Updates and confirmations

The pre-commit hook runs `ledger.py check`, which validates the rows and the confirmations. A commit-msg hook requires either a staged `parity/ledger.tsv` or a `Parity:` trailer when a Rust file named by a covered row changes:

```text
feat: look with the mouse

Parity: reviewed
```

Use `Parity: reviewed` when the behaviour and the claim are unchanged; otherwise update the row and commit it. `Parity: <addresses>` also works as a record.

## Workflow

Generate from the pinned checkout:

```sh
python3 tools/parity/ledger.py generate --reference "$OPENFNV_REFERENCE_DIR"
```

Mark an implementation in the TSV row: set `status`, `rust_path` and `test`; a `partial` row also needs `note`. The generator preserves those fields when the ledger is regenerated; it only resets them when a function's unit, area or scope changes.

Update the coverage ratchet and check the result:

```sh
python3 tools/parity/ledger.py baseline
python3 tools/parity/ledger.py check
```

CI runs `check`. The baseline is exact: any coverage change updates [`parity/baseline.toml`](../../parity/baseline.toml) in the same pull request. A change that lowers coverage fails the check.

## Current coverage

| Status             |  Count |
| ------------------ | -----: |
| `not-started`      | 33,039 |
| `partial`          |      3 |
| `implemented`      |     44 |
| `partial-verified` |      0 |
| `verified`         |      0 |
| `replacement`      |      1 |
| `excluded`         | 21,936 |
| `triage`           | 13,634 |

`verified` is the only count that means "matches the retail game exactly". `partial-verified` means a confirmed subset of one function; it never verifies another function. `implemented` and `partial` are progress toward it.

The ledger is the output of [issue #2](https://github.com/harzowl/openfnv/issues/2). The first implementation rows land with the first skeleton.

# Phase 5 report: data core and parity harness

Phase 5 ticket: #233. Approval is still required from the user; this page is the gate package.

## What is in place

- Rust formats: load-order winner map and official-content FormID policy (`openfnv-formats`).
- `openfnv data-audit`: deterministic plugin, archive, signature, record, GMST and gameplay-coverage counts.
- Python `tools/parity/`:
  - `canonical.py`: structural dump and independent reader;
  - `coverage.py`: bounded counts without retaining records;
  - `schemas.py`: manifest, scenario, tolerance and known-difference validation;
  - `evidence.py`: deterministic run records with a private store;
  - `fingerprint.py`: streamed hashes and content fingerprint;
  - `l0.py` and `cli.py`: L0 comparison, scenario policy and negative control.
- The parity harness is not in the Rust workspace or the game binary.

## Verified on the reference install

`openfnv data-audit` reports:

- 10 plugins and 22 archive files: 21 content archives plus the invalidation marker;
- 107 record signatures and 629,788 indexed records;
- 650 GMST records;
- 2,721 combat, 12,505 item, 51,319 quest/dialogue, 3,715 script and 4,918 audio records;
- 121 menu XML, 61,330 voice and 60,702 lip assets.

`python3 -m tools.parity coverage --dir <Data>` reports:

- 10 plugins;
- 629,788 records;
- 107 signatures;
- 108,528 groups;
- 3,056,284 subrecords.

The Python coverage and Rust audit agree on the record and signature totals. The parser handles shipped zlib streams without an Adler-32 trailer and short trailing subrecord padding.

## Open L0 probes

These are not settled by the phase report:

- D2: the retail runtime load order, as opposed to the recorded master/timestamp order.
- D3: runtime activation through `.nam`, `sTestFile1..10` and `Plugins.txt`.
- D4: missing-master behaviour.
- D5/D6: pre-order pack ownership and the Gun Runners' Arsenal out-of-range record. The rule is implemented as a hypothesis and needs an oracle check.
- D7: whether a shipped install uses the localized string-table path.
- D8/D9: BSA v104 folder-offset semantics and the mounted archive priority, including `Update.bsa`.
- D10: record-schema disagreements between public sources.

## User test

1. Run `openfnv data-audit` and check the counts above.
2. Run `python3 -m tools.parity coverage --dir "$OPENFNV_GAME_DATA_DIR"` and check the counts above.
3. Run `python3 -m unittest discover -s tools/parity/tests`; 25 tests pass.
4. Run `python3 -m tools.parity l0 --oracle <Data> --candidate <Data> --negative-control` on a small plugin set or a fixture; the negative control is rejected.
5. Review this report and the open L0 probes.

The full L0 comparison of all ten plugins remains a tool run; the full-set evidence here is the bounded coverage count and the Rust audit agreement.

## Exit checklist

- [ ] The audit and coverage counts match the reference values.
- [ ] The Python tool tests pass.
- [ ] The negative control is rejected.
- [ ] The open L0 probes are accepted as phase gates.
- [ ] The user approves Phase 5 before Phase 6 starts.

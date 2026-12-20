# Opening state trace

The complete retail opening is checked as an ordered JSON-lines state trace in
`crates/openfnv-game/tests/fixtures/opening-goodsprings.trace.jsonl`. The test
`opening_state_trace_matches_oracle_fixture` plays the opening from the retail
`FalloutNV.esm` data with the same keyboard/mouse-free modal and dialogue choices
used by the opening suite, saves the stage-55 autosave, creation checkpoint and
post-exit checkpoint, leaves Doc Mitchell's house and stops in Goodsprings. It
then compares every emitted line with the committed fixture.

The trace records project state only, matching the oracle fields in
[README.md](README.md): no retail path, capture, save or screenshot is committed.

- `start`: initial cell, stage and disabled-control bit mask.
- `stage`: every VCG01 stage transition with HUD display flag, disabled-control
  mask and displayed objective text.
- `dialogue`: each displayed response line in order.
- `topics`: each shown topic menu with choices and the selected index.
- `modal` / `message`: character-creation screens and message-box titles/buttons.
- `save`: each autosave, creation and exit checkpoint with stage and cell.
- `final`: Goodsprings cell `0x000daebb` and worldspace `0x000da726`, VCG01 stage
  200, VMQ01 stage 10, game hour 8, HUD flag, Hardcore flag, name, sex, tag skills,
  trait forms, player position and starting inventory counts.

When an intentional opening behaviour change requires updating the fixture, run
the retail test with `OPENFNV_UPDATE_TRACE=1` and review the complete diff before
committing it. The pure trace-format tests and fixture-shape checks run in the
default gate without retail data; the full comparison runs when the game data is
configured.

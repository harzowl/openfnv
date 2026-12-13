# Running the oracle

The maintainer runs the retail game. The project does not automate the graphical launch, and an agent must never start the game on the user's desktop.

## Rules

- The maintainer starts the game, mutes it if desired, and loads the scenario's save.
- The harness prepares the job in the capture directory; the capture plugin runs it.
- An agent prepares jobs, waits for the trace and compares traces. It does not launch the game, send input, or change the user's Steam configuration.
- Captures, saves and screenshots stay in a private directory outside the repository.
- A crash, a missing window or a black frame is a failed capture, not a result.

## Evidence

The capture plugin writes observations as JSON lines and may capture images separately. Each artefact is named by scenario, step and time, and hashed. The comparison tool reads the hash, not a hand-copied value. Screenshots are diagnostic; they do not decide pass or fail unless a scenario explicitly marks a visual check.

The harness code is in [`tools/oracle/`](../../tools/oracle/README.md): the scenario format, the runner and the comparator. A query step can name the decomp function it exercises, so the comparator reports a pass or fail per function.

Exact launch and capture paths are environment-specific. Keep them in local notes, not in the repository.

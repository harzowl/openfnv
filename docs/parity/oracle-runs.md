# Running the oracle

The retail game is a test tool. It must never take the desktop from the person using the machine.

## Rules

- Run the game inside a nested, headless compositor or virtual display. Do not launch it on the live desktop.
- Run it muted. Mute the game's audio sink before launch and restore the previous state afterwards.
- Keep the game window off the user's workspace. A headless Sway session or an equivalent compositor is the working pattern.
- Store every capture, save and screenshot in a private directory outside the repository.
- Stop the game and the compositor when the scenario ends. Do not leave a process running in the background.
- Treat a crash, a missing window or a black frame as a failed capture, not as a result.

## Evidence

The runner writes observations as JSON lines and captures images separately. Each artefact is named by scenario, step and time, and hashed. The comparison tool reads the hash, not a hand-copied value.

Exact launch commands are environment-specific. Keep them in local notes, not in the repository.

The harness code is in [`tools/oracle/`](../../tools/oracle/README.md): the scenario format, the runner and the comparator. A query step can name the decomp function it exercises, so the comparator reports a pass or fail per function.

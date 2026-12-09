# Contributing

## One issue, one branch, one PR

1. Pick an issue.
2. Branch from `main`: `<type>/<issue>-<slug>`, for example `chore/19-repo-workflow`.
3. Do the work.
4. Open a PR whose body starts with `Closes #<issue>`.
5. Merge when the issue's done condition is met.

Do not push to `main`. A PR is merged when the issue is done, not while work is still open.

## Branches

Types: `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `research`, `style`, `test`.

The slug is lowercase words separated by hyphens.

## Commits

`type(scope): description`, 72 characters max. Body required; say why, not what.

Scopes: `formats`, `engine`, `render`, `physics`, `game`, `input`, `assets`, `cli`, `docs`, `ci`, `deps`, `xtask`, `repo`.

## Code

- Rust and Bevy.
- No duplicated logic. Shared helpers live in a crate, not copied into callers.
- Comments only when a senior developer would ask why.
- Blank lines separate ideas and nested blocks.
- No original game assets. No copied code or identifiers.
- Dependencies must be GPLv3-compatible.

## Hooks

Enable the tracked hooks once per clone:

```sh
git config core.hooksPath .githooks
```

The pre-push hook rejects pushes to `main` and branch names that do not match the pattern.

## Tests

Logic, 3D, and visuals need reproducible checks, not vibes.

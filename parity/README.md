# Parity data

- [`pin.toml`](pin.toml) — the pinned reference revision and manifest hash.
- [`classification.toml`](classification.toml) — how a unit becomes a scope.
- [`ledger.tsv`](ledger.tsv) — one row per unique function address.
- [`baseline.toml`](baseline.toml) — the coverage ratchet.

The guide is [docs/parity/ledger.md](../docs/parity/ledger.md). Do not commit the unit map, a reference source path or a symbol name.

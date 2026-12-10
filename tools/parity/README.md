# Parity tools

Development tools for dataset, evidence and L0 comparisons. They are Python
standard-library scripts, not part of the game binary.

- `canonical.py` — deterministic structural dump of a plugin, with an
  independent reader for comparison.

Run the tests:

```sh
python3 -m unittest discover -s tools/parity/tests
```

The tools never print or store a host path. Passed paths are reduced to file
names in output and evidence.

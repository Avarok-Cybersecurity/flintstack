# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-31

### Added

- `collapse`: folds the output of `perf script`, DTrace, macOS `sample`, `xctrace`, VTune, Visual
  Studio and GHC, merges direct recursion, and finds the format by itself (`guess`).
- `flamegraph`: interactive SVG flame graphs, icicle graphs and flame charts, with zoom and search.
- `differential`: two profiles in one graph.
- The public API, features, options and output of inferno 0.12.8; its 220 tests pass unmodified.
- The program `flintstack`, with a command for each of inferno's eleven programs.
- No `unsafe`; three dependencies; Rust 1.71.

### Differences from inferno 0.12.8

- Random colours start afresh for every graph, so equal input gives an equal file.
- Input that makes inferno panic gives an error.
- See [docs/COMPAT.md](docs/COMPAT.md) for every row.

[Unreleased]: https://github.com/Avarok-Cybersecurity/flintstack/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Avarok-Cybersecurity/flintstack/releases/tag/v0.1.0

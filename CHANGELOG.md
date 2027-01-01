# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1] - 2027-01-01

The code is that of 0.1.0; the documentation changed.

### Changed

- The benchmarks include recordings of real programs, and the headline comes from one of them.
- Every line that shows how to depend on the crate pins it exactly.

### Added

- `docs/DEPENDENCIES.md`: the 3 dependencies, and why each one stays.
- A check that the library runs inside WebAssembly and draws the same bytes there.
- `docs/should-you-replace-inferno.md`: who should switch, and who should not.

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

[Unreleased]: https://github.com/Avarok-Cybersecurity/flintstack/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/Avarok-Cybersecurity/flintstack/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/Avarok-Cybersecurity/flintstack/releases/tag/v0.1.0

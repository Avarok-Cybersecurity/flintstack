<div align="center">

<picture>
<source media="(prefers-color-scheme: dark)" srcset="assets/mark-ondark.svg"> <img src="assets/mark.svg"
alt="flintstack" height="72">
</picture>

# flintstack

**A drop-in replacement for inferno: interactive flame graphs and profiler stack folding in Rust.**

Folds the output of `perf`, DTrace, macOS `sample`, `xctrace`, VTune, Visual Studio and GHC, and draws it as an SVG
with zoom and search. The API and the output are those of the inferno crate 0.12, whose 220 tests pass unmodified.
MIT OR Apache-2.0, no `unsafe`, 3 dependencies where inferno has 46, runs in WebAssembly, Rust 1.71.

[![crates.io](https://img.shields.io/crates/v/flintstack?style=flat-square&color=b42318)](https://crates.io/crates/flintstack)
[![docs.rs](https://img.shields.io/docsrs/flintstack?style=flat-square)](https://docs.rs/flintstack)
[![CI](https://img.shields.io/github/actions/workflow/status/Avarok-Cybersecurity/flintstack/ci.yml?branch=main&label=CI&style=flat-square)](https://github.com/Avarok-Cybersecurity/flintstack/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square)](#license)
[![MSRV](https://img.shields.io/badge/MSRV-1.71-155e75?style=flat-square)](#compatibility)
[![dependencies](https://img.shields.io/badge/dependencies-3%20(inferno%2046)-155e75?style=flat-square)](docs/DEPENDENCIES.md)
[![drop-in](https://img.shields.io/badge/inferno%200.12.8-suite%20passing-b42318?style=flat-square)](docs/COMPAT.md)
[![speed](https://img.shields.io/badge/real%20recording%20to%20SVG-2.30%C3%97%20faster%20than%20inferno-155e75?style=flat-square)](#benchmarks)

[Quick start](#quick-start) · [Migrating from inferno](#migrating-from-inferno) · [Benchmarks](#benchmarks) ·
[Limits](#what-this-does-not-prove) · [FAQ](#questions-people-ask) · Website: [flintstack.avarok.net](https://flintstack.avarok.net)

</div>

---

<img src="assets/example.svg" alt="A flame graph of flintstack itself, recorded with macOS sample while it folds perf output and draws it: about 60% of the samples are in the folding, 40% in the drawing" width="100%">

**What it is.** flintstack turns what a sampling profiler prints into a flame graph. `collapse` reads the profiler's
own format and writes one line per distinct stack; `flamegraph` draws those lines as one SVG file that any browser
opens, with zoom, search and reset; `differential` compares two profiles. It is a library and one program. It is a
drop-in replacement for the [inferno](https://crates.io/crates/inferno) crate 0.12: rename the dependency and change
nothing else.

**How fast.** <!-- headline:start -->2.30× faster than inferno 0.12.8 from 9.75 MB of `perf script` output recorded from the Rust compiler to the finished SVG (15.0 ms against 34.5 ms, 4 threads)<!-- headline:end -->.
The full tables, with the workloads where it gains less, are under [Benchmarks](#benchmarks).

## Quick start

The program:

```sh
cargo install flintstack

perf record --call-graph dwarf ./my-program
perf script | flintstack collapse-perf | flintstack flamegraph > graph.svg
```

`flintstack collapse-guess` finds the format by itself; `flintstack --help` lists all commands.

The library:

```toml
[dependencies]
flintstack = { version = "=0.1.1", default-features = false, features = ["multithreaded"] }
```

```rust
use flintstack::collapse::{perf, Collapse};
use flintstack::flamegraph::{from_reader, Options};

let mut folded = Vec::new();
perf::Folder::from(perf::Options::default()).collapse(&input[..], &mut folded)?;

let mut options = Options::default();
options.title = "Where the time goes".to_string();
let mut svg = Vec::new();
from_reader(&mut options, &folded[..], &mut svg)?;
```

[`examples/perf_to_svg.rs`](examples/perf_to_svg.rs) is the whole program, which CI runs.

## Migrating from inferno

One line in Cargo.toml and no source change. The pin is exact, so no later version reaches you before you choose it:

```diff
 [dependencies]
- inferno = "0.12"
+ inferno = { package = "flintstack", version = "=0.1.1" }
```

`default-features` and `features = ["multithreaded", "nameattr", "cli"]` mean the same. The programs keep working under
their old names through a link:

```sh
ln -s "$(command -v flintstack)" ~/.local/bin/inferno-flamegraph
```

`pprof`, `flamegraph` (`cargo flamegraph`) and `dua-cli` build with that line changed, and each of their own tests ends
as it does with inferno; CI repeats this on every change. Coming from inferno 0.10 or 0.11, code that names `quick_xml::Error` has to use
`std::io::Error`. Differences a caller can notice:

| | inferno 0.12.8 | flintstack |
|---|---|---|
| random colours | go on from one graph to the next | the same for equal input |
| input it cannot handle | sometimes a panic | an error |
| order of a comparison's lines | changes from run to run | sorted |
| [dependencies](docs/DEPENDENCIES.md), all levels, default features | 46 | 3: `log`, `memchr`, `rgb` |
| programs | eleven | one, which answers to all eleven names |

Every public item has a row in [docs/COMPAT.md](docs/COMPAT.md).

## Benchmarks

flintstack against inferno 0.12.8, the crate it replaces, with the same input, options and output. The first
table uses recordings of real programs ([`record.sh`](scripts/bench/record.sh)); the run checks that both outputs are the
same. The other profiles are generated: stacks of 20 to 70 frames; "distinct stacks": nearly every sample has its own. Method: [docs/design/05-bench.md](docs/design/05-bench.md). Reproduce:
`node scripts/bench/drive.mjs --max-load 2 --recordings <dir>`.

<!-- bench:start (generated by scripts/bench-charts.mjs; do not edit) -->
Machine: AMD EPYC 9V74 80-Core Processor, 4 logical cores, 16 GB, Linux 7.0.0-1024-azure x64, rustc 1.101.0 (4fe83d837 2026-12-22). One-minute load average before the runs: 1.53 to 2.38. Each cell is the median of 5 fresh processes; each process reports the median of 5 runs after a warm-up, from input in memory to output in memory. "memory" is what the first run added to the process at its peak. Raw data: [`bench/results/2027-01-01-amd-epyc-9v74-80-core-processor.jsonl`](bench/results/2027-01-01-amd-epyc-9v74-80-core-processor.jsonl).

### Recordings of real programs

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-real-dark.svg">
  <img src="assets/bench-real.svg" alt="Recordings of real programs: MB per second for each workload, from the times in the table below" width="100%">
</picture>

| workload | input | threads | flintstack 0.1.0 | inferno 0.12.8 | faster | memory | memory, inferno |
|---|---:|---:|---:|---:|---:|---:|---:|
| Rust compiler to SVG | 9.75 MB | 4 | 15.0 ms | 34.5 ms | 2.30× | 7.09 MB | 7.57 MB |
| whole machine to SVG | 7.70 MB | 4 | 9.86 ms | 24.8 ms | 2.52× | 5.77 MB | 5.37 MB |
| Python to SVG | 2.66 MB | 4 | 3.29 ms | 11.1 ms | 3.37× | 3.08 MB | 3.05 MB |
| git to SVG | 1.82 MB | 4 | 2.17 ms | 6.41 ms | 2.95× | 2.20 MB | 2.13 MB |
| SQLite to SVG | 1.54 MB | 4 | 1.69 ms | 5.06 ms | 2.99× | 1.97 MB | 1.99 MB |
| Rust compiler, folded | 9.75 MB | 4 | 12.5 ms | 22.4 ms | 1.79× | 6.92 MB | 5.86 MB |
| whole machine, folded | 7.70 MB | 4 | 8.37 ms | 17.2 ms | 2.05× | 5.78 MB | 3.33 MB |
| Python, folded | 2.66 MB | 4 | 2.72 ms | 6.66 ms | 2.45× | 3.07 MB | 2.76 MB |
| git, folded | 1.82 MB | 4 | 1.87 ms | 4.45 ms | 2.38× | 2.22 MB | 2.00 MB |
| SQLite, folded | 1.54 MB | 4 | 1.43 ms | 3.55 ms | 2.48× | 1.95 MB | 1.99 MB |

### Drawing flame graphs

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-svg-dark.svg">
  <img src="assets/bench-svg.svg" alt="Drawing flame graphs: MB per second for each workload, from the times in the table below" width="100%">
</picture>

| workload | input | threads | flintstack 0.1.0 | inferno 0.12.8 | faster | memory | memory, inferno |
|---|---:|---:|---:|---:|---:|---:|---:|
| perf to SVG | 81.1 MB | 4 | 132 ms | 396 ms | 3.01× | 98.3 MB | 109 MB |
| perf to SVG | 81.1 MB | 1 | 183 ms | 613 ms | 3.35× | 85.8 MB | 108 MB |
| folded to SVG | 35.4 MB | 1 | 51.1 ms | 207 ms | 4.05× | 50.5 MB | 62.0 MB |
| distinct stacks to SVG | 39.5 MB | 1 | 50.0 ms | 237 ms | 4.74× | 39.6 MB | 81.1 MB |
| small folded to SVG | 0.20 MB | 1 | 1.43 ms | 5.38 ms | 3.75× | 1.25 MB | 1.15 MB |
| compare two profiles | 44.5 MB | 1 | 43.2 ms | 53.5 ms | 1.24× | 49.7 MB | 48.9 MB |

### Folding profiler output

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/bench-fold-dark.svg">
  <img src="assets/bench-fold.svg" alt="Folding profiler output: MB per second for each workload, from the times in the table below" width="100%">
</picture>

| workload | input | threads | flintstack 0.1.0 | inferno 0.12.8 | faster | memory | memory, inferno |
|---|---:|---:|---:|---:|---:|---:|---:|
| perf | 81.1 MB | 4 | 84.8 ms | 208 ms | 2.45× | 62.5 MB | 108 MB |
| perf | 81.1 MB | 1 | 135 ms | 402 ms | 2.99× | 45.7 MB | 108 MB |
| perf, distinct stacks | 81.2 MB | 4 | 88.1 ms | 210 ms | 2.39× | 66.3 MB | 122 MB |
| perf, distinct stacks | 81.2 MB | 1 | 145 ms | 409 ms | 2.81× | 51.3 MB | 121 MB |
| perf, small | 0.40 MB | 4 | 0.82 ms | 2.01 ms | 2.45× | 1.11 MB | 1.03 MB |
| perf, small | 0.40 MB | 1 | 0.81 ms | 1.78 ms | 2.19× | 0.60 MB | 0.70 MB |
| guess (perf) | 81.1 MB | 4 | 88.9 ms | 211 ms | 2.37× | 62.3 MB | 109 MB |
| guess (perf) | 81.1 MB | 1 | 139 ms | 387 ms | 2.78× | 45.7 MB | 108 MB |
| DTrace | 60.7 MB | 4 | 72.6 ms | 181 ms | 2.49× | 57.3 MB | 84.9 MB |
| DTrace | 60.7 MB | 1 | 111 ms | 314 ms | 2.84× | 43.2 MB | 84.4 MB |
| xctrace | 19.7 MB | 1 | 133 ms | 351 ms | 2.64× | 66.2 MB | 118 MB |
| recursive | 40.4 MB | 4 | 48.3 ms | 69.8 ms | 1.44× | 72.3 MB | 84.1 MB |
| recursive | 40.4 MB | 1 | 49.9 ms | 88.5 ms | 1.77× | 40.6 MB | 40.6 MB |
<!-- bench:end -->

## What this does not prove

- **Little to parse, little to gain.** Comparing two profiles is 1.24× faster and merging recursion 1.44× with
  4 threads. Both read long lines that are mostly different from each other.
- **Memory is not always lower.** Folding a large `perf` profile takes about half as much. Most of the real recordings
  folded with 4 threads, comparing two profiles and drawing a small one take more than inferno.
- **One kind of machine.** The table comes from one virtual machine with 4 logical cores. Ratios vary with the CPU,
  the number of cores and the profile.
- **Real recordings gain less than generated ones.** They repeat less: 2.30× to 3.37× to the finished SVG, and folding alone
  from 1.79×. Five recordings from one machine are not every program.
- **The recording is not faster.** flintstack starts where the profiler stops. For a profile of a few hundred
  kilobytes both crates are done in a few milliseconds.
- **"Equal output" means tested output.** inferno's tests, 128 recorded cases and random comparisons agree byte for
  byte. That is evidence, not a proof. Known differences are in [docs/COMPAT.md](docs/COMPAT.md).
- **It is new.** Version 0.1 has no history in production.

## Compatibility

- Rust 1.71 or newer, on Linux, macOS and Windows. The library needs no program and no C code.
- The features are inferno's: `multithreaded` (threads by default), `nameattr` (attributes per function), `cli` (the
  program). All three are on by default.
- Item by item: [docs/COMPAT.md](docs/COMPAT.md). How equal output is checked:
  [docs/design/04-proof.md](docs/design/04-proof.md).

## How it works

- **Folding.** The raw text of a line is looked up in a table first. A line seen before is a 4-byte number at once,
  and nothing in it is parsed again. A stack is a sequence of such numbers, counted with one hash.
- **Threads** each take a block of the input and share nothing until the end, when their tables are merged.
- **Drawing.** Sorted stacks become frames in one pass, and the SVG is written as bytes with integer arithmetic
  for the numbers.

Design notes: [docs/DESIGN.md](docs/DESIGN.md).

## Questions people ask

**Is flintstack a drop-in replacement for inferno?** Yes, for inferno 0.12: rename the dependency as shown above. All
220 tests of inferno 0.12.8 pass unmodified, and random input gives the same bytes from both on every change.

**Why not contribute to inferno instead?** A fix belongs there. A licence and a new core don't fit in a pull request; [this
article](docs/should-you-replace-inferno.md) makes the case against flintstack first and then answers it.

**How do I make a flame graph of a Rust program?** Record with `perf record --call-graph dwarf`, then
`perf script | flintstack collapse-perf | flintstack flamegraph > graph.svg`. On macOS, `sample <pid> -file out.txt` and
`flintstack collapse-sample out.txt`. `cargo flamegraph` does both steps.

**Can I use it in a commercial or closed-source project?** Yes: flintstack is licensed MIT OR Apache-2.0 at your
option. inferno is licensed under CDDL-1.0, which has conditions for its source files when they are distributed.

**Is the script in the SVG safe to open?** It is part of the file, loads nothing and sends nothing. With
`--no-javascript` the file has no zoom and no search.

**Does it work with folded stacks from other tools?** Yes: any tool that writes `root;caller;leaf count` lines.

## Contributing and security

See [CONTRIBUTING.md](CONTRIBUTING.md) (clean-room rules apply) and [SECURITY.md](SECURITY.md) for private reports.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT license](LICENSE-MIT) at your option.
Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in flintstack by you, as
defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions. See
[NOTICE](NOTICE) for how it was written. Flame graphs were invented by
[Brendan Gregg](https://www.brendangregg.com/flamegraphs.html).

---
<!-- more-software:begin -->Enjoy superior, free, open-source, non-GPL licensed software? Consider following Thomas Braun
([GitHub](https://github.com/tbraun96) ◆ [thomaspbraun.com](https://thomaspbraun.com) ◆ [LinkedIn](https://linkedin.com/in/tpbraun) ◆ [Medium Blog](https://blog.thomaspbraun.com/)).
Here's a list of more software: [leafmark](https://leafmark.avarok.net) (PDF to Markdown) ◆ [scribal](https://scribal.avarok.net) (HTML to Markdown) ◆ [perennial](https://perennial.avarok.net) (persistent collections) ◆ [tinto](https://tinto.avarok.net) (terminal colours) ◆ [heic-rs](https://heic-rs.avarok.net) (HEIC codec) ◆ [heapdex](https://heapdex.avarok.net) (indexed priority queue) ◆ [glance](https://glance.avarok.net/) (accessibility checker) ◆ [swath](https://swath.avarok.net) (image processing) ◆ [contourist](https://contourist.avarok.net) (bitmap to SVG tracing) ◆ [figtrim](https://figtrim.avarok.net) (short float formatting) ◆ [hueline](https://hueline.avarok.net) (ANSI to HTML) ◆ [spanwise](https://spanwise.avarok.net) (intervals for Python) ◆ [vtgrid](https://vtgrid.avarok.net) (terminal screen for Python) ◆ [geocrumb](https://geocrumb.avarok.net) (geohashes for Python) ◆ [leaptick](https://leaptick.avarok.net) (time scales and epochs) ◆ [atlas](https://atlasinference.io) (LLM inference engine) ◆ [dgx-vllm](https://github.com/Avarok-Cybersecurity/dgx-vllm) (vLLM for DGX) ◆ [Citadel Workspace](https://work.avarok.net) (post-quantum workspace) ◆ [Citadel Protocol SDK](https://avarok.net) (post-quantum encryption SDK) ◆ [vortex](https://vortex.avarok.net) (worker pool) ◆ [zstd-rs](https://zstd-rs.avarok.net) (Zstandard codec) ◆ [rsadb](https://rsadb.avarok.net) (Android Debug Bridge client) ◆ [lattice-db](https://avarok-cybersecurity.github.io/lattice-db/) (graph and vector database) ◆ [rillz](https://github.com/Avarok-Cybersecurity/rillz) (small-frame lossless codec) ◆ [geoharness](https://geo.avarok.net) (site build and deploy) ◆ [ccox](https://github.com/Avarok-Cybersecurity/ccox) (code compliance checks) ◆ [atsgate](https://ats.express) (resume scorer)<!-- more-software:end -->

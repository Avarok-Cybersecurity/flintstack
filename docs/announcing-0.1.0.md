# Announcing flintstack 0.1.0

flintstack is a drop-in replacement for the Rust crate inferno 0.12, the port of the FlameGraph
tools. It is licensed MIT OR Apache-2.0, so a project that keeps a licence exception for inferno can
delete it. It brings 3 other packages into a build where inferno brings 46, turns recordings of real
programs into flame graphs 2.30× to 3.37× faster on a GitHub-hosted runner, and passes inferno's own
220 tests unmodified. It contains no `unsafe` code.

By [Thomas Braun](https://thomaspbraun.com), founder of Avarok Cybersecurity and creator of the
Citadel Protocol. Published 31 December 2026.

## What does flintstack do?

A sampling profiler writes down which functions are running, thousands of times. A flame graph shows
the result in one picture: a wide box is a function that took much of the time, and the boxes above
it are what it called. flintstack makes that picture in two steps. It folds the profiler's output
into one line per distinct stack, and draws those lines as an SVG with zoom and search:

```sh
cargo install flintstack
perf script | flintstack collapse-perf | flintstack flamegraph > graph.svg
```

It reads `perf`, DTrace, macOS `sample`, `xctrace`, VTune, Visual Studio and GHC profiles.

## How do I migrate from inferno?

Change one line of Cargo.toml. The source stays as it is. The pin is exact: no later version reaches
you before you choose it.

```diff
- inferno = "0.12"
+ inferno = { package = "flintstack", version = "=0.1.1" }
```

## Why does the number of dependencies matter?

Every package in a build is a place where somebody else's mistake or stolen account can reach you, and
build scripts run on your machine. With default features, flintstack brings 3 packages and inferno
0.12.8 brings 46, counted on all levels for 64-bit Linux. [DEPENDENCIES.md](DEPENDENCIES.md) says what
the 3 do and why they stay. Fewer packages lower the risk; they do not remove it.

## How much faster is flintstack than inferno?

| a recording of | size | flintstack 0.1.0 | inferno 0.12.8 | speed-up |
|---|---:|---:|---:|---:|
| the Rust compiler | 9.75 MB | 15.0 ms | 34.5 ms | 2.30× |
| the whole machine while compiling | 7.70 MB | 9.86 ms | 24.8 ms | 2.52× |
| git | 1.82 MB | 2.17 ms | 6.41 ms | 2.95× |
| SQLite | 1.54 MB | 1.69 ms | 5.06 ms | 2.99× |
| Python | 2.66 MB | 3.29 ms | 11.1 ms | 3.37× |

From `perf script` output in memory to the finished SVG in memory with 4 threads, medians of five
processes on a shared virtual machine with 4 vCPUs (AMD EPYC 9V74). Both libraries gave the same output
for each. On a generated profile of 81.1 MB it is 132 ms against 396 ms. The smallest gain of all
workloads is 1.24×, for comparing two profiles. The [benchmark notes](design/05-bench.md) say how it is
measured, and the README has every workload, the memory use and the raw data.

## Where does the speed come from?

A profile repeats itself. flintstack looks up the raw text of a line before it tries to understand
it, so a line that was seen before costs one hash and one comparison. A stack becomes a short list of
numbers, which is counted the same way. The SVG is written as bytes, without an XML library. The
[speed chapter](design/03-speed.md) has the details.

## How do I know the results are the same?

CI runs inferno's 220 tests unmodified, feeds random and damaged profiles to both libraries and
compares every byte, runs the tests of three projects that use inferno (`pprof`, `flamegraph` and
`dua-cli`) with each library and compares the outcome, and operates the graphs in Chromium, Firefox and
WebKit. The code was written from a specification of observable behaviour, without opening inferno's
source.

## What does this not prove?

The timings come from one type of machine and five recordings, and ratios vary with both. Real recordings
gain less than generated ones, because they repeat less. Comparing two profiles is 1.24× faster and merging
recursion 1.44× with 4 threads, and on most of the recordings folding with 4 threads takes slightly more
memory than inferno. For a small profile either library is done in a few milliseconds. flintstack is new, and the few differences a caller can notice are listed in the
[compatibility table](COMPAT.md).

Thanks to Jon Gjengset and the contributors of inferno, and to Brendan Gregg, who invented flame
graphs.

## Links

- Source: <https://github.com/Avarok-Cybersecurity/flintstack>
- Documentation: <https://flintstack.avarok.net/docs/>
- More from the same author: <https://avarok.net>, [Citadel Workspace](https://work.avarok.net) (an
  end-to-end encrypted workspace) and [@tbraun96 on X](https://x.com/tbraun96)

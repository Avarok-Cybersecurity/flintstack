# Announcing flintstack 0.1.0

flintstack is a drop-in replacement for the Rust crate inferno 0.12, the port of the FlameGraph
tools. On a GitHub-hosted runner it turns 81.1 MB of `perf script` output into a finished flame
graph in 132 ms, 3.14× faster than inferno 0.12.8, and inferno's own 220 tests pass against
it unmodified. It contains no `unsafe` code and is licensed MIT OR Apache-2.0.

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

Change one line of Cargo.toml. The source stays as it is.

```diff
- inferno = "0.12"
+ inferno = { package = "flintstack", version = "0.1" }
```

## How much faster is flintstack than inferno?

| workload | flintstack 0.1.0 | inferno 0.12.8 | speed-up |
|---|---:|---:|---:|
| `perf` output to SVG, 4 threads | 132 ms | 416 ms | 3.14× |
| folding `perf` output, 1 thread | 140 ms | 457 ms | 3.27× |
| folding `perf` output, 4 threads | 86.1 ms | 230 ms | 2.67× |
| folding DTrace output, 1 thread | 110 ms | 344 ms | 3.13× |
| folded stacks to SVG | 49.0 ms | 202 ms | 4.12× |
| comparing two profiles | 39.6 ms | 62.9 ms | 1.59× |

These are medians of five processes on a shared virtual machine with 4 vCPUs (AMD EPYC 7763), from
input in memory to output in memory. The [benchmark notes](design/05-bench.md) say how it is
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

The timings come from one type of machine and from generated profiles, and ratios vary with both.
The gain is smallest where there is little to parse: comparing two profiles is 1.59× faster and merging
recursion 1.41× with 4 threads. For a small profile either library is done in a few
milliseconds. flintstack is new, and the few differences a caller can notice are listed in the
[compatibility table](COMPAT.md).

Thanks to Jon Gjengset and the contributors of inferno, and to Brendan Gregg, who invented flame
graphs.

## Links

- Source: <https://github.com/Avarok-Cybersecurity/flintstack>
- Documentation: <https://flintstack.avarok.net/docs/>
- More from the same author: <https://avarok.net>, [Citadel Workspace](https://work.avarok.net) (an
  end-to-end encrypted workspace) and [@tbraun96 on X](https://x.com/tbraun96)

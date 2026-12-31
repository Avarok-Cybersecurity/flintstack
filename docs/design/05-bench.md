# Benchmarks

`bench/` is a program that runs one workload with one library in one process:

```sh
cd bench
cargo run --release -- list
cargo run --release -- perf-to-svg flintstack 8
```

It makes the input in memory (`gen/`, fixed seed), runs once to warm up, then five times, and prints
one JSON line with the median. Input is read from memory and output goes to memory, so no disk is
measured. Both libraries are called through the same public functions with their default options;
the number of threads is set to the same value for both.

`scripts/bench/drive.mjs` runs every combination in five fresh processes, in random order, waits while
the machine is busy and records the load on every line. Published numbers come from the workflow
`Benchmarks`, which runs on a machine of GitHub that anyone can use. `scripts/bench-charts.mjs` writes
the tables and charts in the README from the raw lines, and CI fails if they do not match.

| Workload | Input |
|---|---|
| `perf` | `perf script` output: many samples of the same paths |
| `perf-wide` | the same with mostly distinct stacks |
| `perf-small` | the same, 100 samples |
| `guess-perf` | `perf`, through `guess` |
| `perf-to-svg` | `perf`, folded and then drawn |
| `dtrace`, `xctrace`, `recursive` | the other large formats |
| `svg`, `svg-wide`, `svg-small` | folded stacks to SVG |
| `diff` | two folded profiles merged |

"Memory" is the growth of the process's peak (`VmHWM`) during the first run, on Linux only. It holds
the output but not the input.

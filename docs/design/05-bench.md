# Benchmarks

`bench/` is a program that runs one workload with one library in one process:

```sh
cd bench
cargo run --release -- list
cargo run --release -- perf-to-svg flintstack 8
```

It makes the input in memory (`gen/`, fixed seed) or reads a recording, runs once to warm up, then five times, and prints
one JSON line with the median. Input is read from memory and output goes to memory, so no disk is
measured. Both libraries are called through the same public functions with their default options;
the number of threads is set to the same value for both.

`scripts/bench/drive.mjs` runs every combination in five fresh processes, in random order, waits while
the machine is busy and records the load on every line. Published numbers come from the workflow
`Benchmarks`, which runs on a machine of GitHub that anyone can use. `scripts/bench-charts.mjs` writes
the tables and charts in the README from the raw lines, and CI fails if they do not match.

The `real-*` workloads are recordings that `scripts/bench/record.sh` makes with Linux perf: the Rust
compiler building this benchmark, the whole machine during the same build, git reading the history of
ripgrep, Python compiling its standard library, and SQLite sorting two million rows (stacks from debug
information). Before the timings, `drive.mjs` fails unless both libraries give the same output for each, the
script in the SVG aside. The recordings of the published run are in `bench/results/*-recordings.tar.zst`:

```sh
mkdir -p recordings && tar --zstd -xf bench/results/2027-01-01-recordings.tar.zst
node scripts/bench/drive.mjs --max-load 2 --recordings recordings
```

| Workload | Input |
|---|---|
| `real-rustc`, `-machine`, `-git`, `-python`, `-sqlite` | recordings, folded |
| `real-*-to-svg` | the same, folded and then drawn |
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

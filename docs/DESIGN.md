# Design

flintstack does two things: it folds what profilers print into one line per distinct stack, and it
draws folded stacks as an SVG. Both are streams of bytes in and bytes out.

| Note | What it covers |
|---|---|
| [01-interface.md](design/01-interface.md) | why the API is inferno's, and what was left open |
| [02-architecture.md](design/02-architecture.md) | modules, data flow, threads |
| [03-speed.md](design/03-speed.md) | where the time goes and what was done about it |
| [04-proof.md](design/04-proof.md) | how equal output is checked |
| [05-bench.md](design/05-bench.md) | how the benchmarks are measured |

Rules the code keeps:

- **No I/O in the core.** Everything takes a reader and a writer. Only `from_files`,
  `collapse_file` and the program open files.
- **No panic on input.** A profile is untrusted text. A fault is an `io::Error` of the kind
  `InvalidData`; two fuzz targets look for panics on every change.
- **No `unsafe`**, enforced with `#![forbid(unsafe_code)]`.
- **Runs in WebAssembly.** Without the `cli` and `multithreaded` features the library builds for
  `wasm32-unknown-unknown` and asks its host for nothing; CI compares its SVG with the native one.
- exception (no_std): the API is inferno's, which takes `std::io::BufRead` and `Write` and returns
  `std::io::Error`. A core without `std` could not be a drop-in replacement.
- **The same bytes for every number of threads**, and for every run.
- **Three small dependencies**: `log` and `rgb`, because their types are part of the API, and
  `memchr`.

## Fuzzing

`fuzz/` holds two cargo-fuzz targets. Each runs for two minutes on every change and for half an hour every week, with
overflow checks on, from the seeds and what earlier runs collected.

- `collapse`: any bytes in any of nine formats: the same answer for one thread and for four, also when it is long enough for them to share, which can be drawn.
- `flamegraph`: any bytes as folded stacks with any options: a complete SVG without unescaped text.

Without a target: the command line, palette map files, and attribute files.

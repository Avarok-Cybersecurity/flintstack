# How equal output is checked

| Check | Where | What it shows |
|---|---|---|
| 128 golden cases | `docs/spec/cases`, `tests/golden.rs` | input, options and the exact output of the original programs |
| Differential fuzzing | `oracle/` | random and mutated input for eleven areas goes through both libraries; every byte, or the error, has to be equal |
| inferno's own tests | `compat/run-upstream-suite.sh` | all 220 tests of inferno 0.12.8 pass, unmodified |
| Three dependents | `compat/run-dependents.sh` | `pprof`, `flamegraph` (`cargo flamegraph`) and `dua-cli` build with that one line changed, and each of their tests ends as with inferno (one of `pprof`'s fails with both); `flamegraph` draws the same graph |
| Browsers | `tests/browser` | zoom, search, reset and links in Chromium, Firefox and WebKit |
| Fuzzing | `fuzz/` | no panic on any bytes; one thread and four give the same result |
| API test | `tests/api.rs` | traits, defaults and typical calls |

All of them run in CI on every change. The oracle is a separate workspace, so that inferno never gets
into the crate's own dependency graph. The tests of inferno and the dependents are downloaded at a
pinned version when the check runs. None of them is part of this repository.

## What the comparison leaves out

The oracle skips input for which [COMPAT.md](../COMPAT.md) lists a difference: input that makes the
original panic, some malformed Visual Studio tables, damaged XML declarations. For seven formats it
compares that both report an error, not the wording. The script in the SVG is ours, so it is compared
by what it does, in the browsers.

## Reproduce

```sh
cargo test --workspace
cargo run --release --manifest-path oracle/Cargo.toml -- all 20000
bash compat/run-upstream-suite.sh /tmp/upstream
bash compat/run-dependents.sh /tmp/dependents
python3 fuzz/seeds.py && cargo +nightly fuzz run -a collapse
```

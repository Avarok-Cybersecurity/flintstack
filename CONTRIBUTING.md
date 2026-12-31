# Contributing to flintstack

Thanks for helping. Profiles that fold or draw wrongly, benchmark results from other machines, and
fixes are all welcome.

## Ground rules

- **Clean room.** flintstack is an independent implementation. Do not copy, paraphrase or consult
  the source code of inferno, FlameGraph or any other copyleft project when writing code here. Their
  public documentation and black-box behaviour are fine. If you have read their source recently,
  say so in the pull request and limit yourself to tests and documentation.
- **No `unsafe`.** The crate has `#![forbid(unsafe_code)]`; CI checks it.
- **Files stay at or under 250 lines.** Split along a real seam.
- **Tests first.** A bug fix starts with a failing test. A new check is shown to fail once
  (break the code, watch the test go red, restore) and the pull request says how.
- **Compatibility.** Output is inferno 0.12.8's, byte for byte. A deliberate difference needs a row
  in `docs/COMPAT.md` and a test.

## Before you open a pull request

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
bash scripts/guards.sh
cargo run --release --manifest-path oracle/Cargo.toml -- all 20000
```

`docs/design/04-proof.md` lists the other checks. If you claim a speed-up, include the JSON lines of
`node scripts/bench/drive.mjs --max-load 2` from before and after, run on the same idle machine.

A profile can hold names you would rather not publish. A few lines that show the fault are enough.

## Licence

flintstack is licensed under either of MIT or Apache-2.0 at your option. Unless you explicitly
state otherwise, any contribution intentionally submitted for inclusion in flintstack by you,
as defined in the Apache-2.0 licence, shall be dual licensed as above, without any additional
terms or conditions.

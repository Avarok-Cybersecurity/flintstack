# Dependencies

With default features, on all levels, run-time and build-time, on 64-bit Linux, counted 1 January 2027:

| | packages besides itself |
|---|---:|
| flintstack 0.1 | 3 |
| inferno 0.12.8 | 46 |

Count them: a project with the one dependency, then `cargo tree -e normal,build --prefix none | sort -u`.

Every package in a build is a place where somebody else's mistake or stolen account can reach you. Each
one that stays has a reason. None of the three has dependencies of its own in this configuration, a build
script or a procedural macro.

| Package | What it does here | Why it stays | Published by |
|---|---|---|---|
| [`log`](https://crates.io/crates/log) | Warnings about input it cannot read | inferno reports through it; programs that listen would go silent | The Rust project |
| [`memchr`](https://crates.io/crates/memchr) | Finds line ends and separators | Vector instructions need `unsafe`, which this crate forbids; the standard library offers no fast search for a byte | Andrew Gallant, a maintainer of ripgrep |
| [`rgb`](https://crates.io/crates/rgb) | The type `Color` in the public API | inferno's API has the same type, so callers' code keeps compiling | Kornel Lesiński |

What was written here instead: the command line, the hash tables, dividing the work between threads, number
formatting, and reading and writing XML.

Releases are published from [`release.yml`](../.github/workflows/release.yml) by trusted publishing: crates.io accepts
them from that workflow alone, without a stored token. An exact pin (`"=0.1.1"`) means that no later version
reaches you before you choose it; your `Cargo.lock` fixes the three packages above as well.

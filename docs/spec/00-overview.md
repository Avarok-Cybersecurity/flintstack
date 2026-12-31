# Overview

This folder specifies the observable behaviour of crates.io `inferno` 0.12.8, so that an
independent implementation (`flintstack`) can replace it. It was written from public
documentation and black-box experiments only; `SOURCES.md` lists them. It describes what a
caller, a user or a browser can observe. It says nothing about how the original is built.

## Scope

| File | Content |
|---|---|
| `01-api.md` | Public Rust items, signatures, derives, defaults, features, errors |
| `02-folded-input.md` | Folded stack grammar, sorting, merging, differential counts |
| `03-svg-layout.md` | The SVG, byte for byte, except the text of the script |
| `04-colors.md` | Every palette and colour rule |
| `05-interaction.md` | What the SVG does in a browser |
| `06-collapse-perf.md` | `perf script` collapser |
| `07-collapse-other.md`, `07b-collapse-other.md` | The other collapsers and format detection |
| `08-differential.md` | Comparing two folded profiles |
| `09-cli.md` | The 11 command line programs |
| `10-versions.md` | Differences between 0.12.8, 0.11.21 and 0.10.12 |
| `SOURCES.md` | Sources, licence verdict, what was not opened |
| `cases/` | Golden inputs and outputs |

## Terms

- **Frame**: one function name in a stack.
- **Stack**: frames from the root (first) to the leaf (last).
- **Folded line**: a stack joined by `;`, a space, and a count. "Collapsing" makes folded lines
  out of a profiler's own format.
- **Count / sample count**: the number on a folded line.
- **Total**: the sum of all counts that take part in a graph.
- **Differential line**: a folded line with two counts, before and after.
- **Delta**: after minus before.
- **Depth**: the root row `all` has depth 0; the first frame of a stack has depth 1.
- **Straight / inverted**: the root row at the bottom / at the top.
- **Annotation**: a suffix `_[k]` (kernel), `_[j]` (JIT), `_[i]` (inlined) or `_[w]` (waker).

## How claims are marked

Statements are verified by experiment on 0.12.8 (macOS, arm64) unless marked **not verified**.
Behaviour that looks like a mistake in the original is marked **Quirk**. The implementer decides
for each quirk; the golden cases contain the original's behaviour.

## Golden cases

`cases/<area>/<name>.in` is the input and `<name>.out` is standard output. Optional files:

- `<name>.args`: one command line argument per line. An argument `@x` stands for the file
  `<name>.x` in the same folder.
- `<name>.in2`: the second input (`diff` only).
- `<name>.err`: first line `exit N`, then standard error. Log prefixes are reduced to the level,
  so `[WARN  some::target] text` is stored as `WARN text`.
- `diff/*.out` is sorted by bytes, because the original's order changes between runs.
- In SVG outputs the script element is kept, but everything between its tags is removed,
  including the CDATA wrapper.

Each area uses the program with the same name: `flamegraph` is `inferno-flamegraph`, `diff` is
`inferno-diff-folded`, and every other area `x` is `inferno-collapse-x`.

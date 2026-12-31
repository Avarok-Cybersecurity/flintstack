# Compatibility with inferno

flintstack matches the public API and the programs of **inferno 0.12.8**. What is matched is written
down in [spec/](spec/); how it is checked is in [design/04-proof.md](design/04-proof.md). "Same" in
these tables means the same paths, signatures, traits and defaults, and output that is equal byte for
byte, except where a row says more.

## Library

| inferno 0.12.8 | flintstack | Notes |
|---|---|---|
| trait `collapse::Collapse`: `collapse`, `is_applicable`, `collapse_file`, `collapse_file_to_stdout` | same | `guess`'s `is_applicable` returns an answer; the original panics |
| `collapse::perf`: `Folder`, `Options` (8 fields) | same | |
| `collapse::dtrace`: `Folder`, `Options` | same | an inlined function without a name is written as an empty name |
| `collapse::sample`, `collapse::vtune`: `Folder`, `Options` | same | |
| `collapse::vsprof`: `Folder` | same | doubled quotes, a missing level and malformed numbers may be reported differently |
| `collapse::xctrace`: `Folder` | same | XML that is broken in a place that does not matter may pass |
| `collapse::ghcprof`: `Folder`, `Options`, `Source` | same | |
| `collapse::recursive`: `Folder`, `Options` | same | |
| `collapse::guess`: `Folder`, `Options` | same | every format gets one look at the input, in one pass |
| `differential`: `from_files`, `from_readers`, `Options` | same | lines come out sorted; the original's order changes from run to run |
| `flamegraph::from_files`, `from_lines`, `from_reader`, `from_readers` | same | |
| `flamegraph::Options`, every field, also `no_javascript` | same | |
| `flamegraph::Direction`, `TextTruncateDirection`, `Palette`, `defaults` | same | |
| `flamegraph::FuncFrameAttrsMap` | same | an attribute name that XML forbids is left out |
| `flamegraph::color`: every type, `parse_hex_color` | same | |
| features `cli`, `multithreaded`, `nameattr`; all three are the default | same | the names of optional dependencies (`clap`, `env_logger`, `crossbeam-utils`, …) are not features here |
| Rust 1.71, edition 2021 | same | |

**From 0.11 and 0.10.** In those versions the functions of `flamegraph` return `quick_xml::Result`.
Here, as in 0.12, they return `std::io::Result`: code that uses `?` into `Box<dyn Error>` or `anyhow`
compiles unchanged, code that names `quick_xml::Error` does not. 0.10 also has
`perf::Options::skip_after` as an `Option<String>`; it is a `Vec<String>` since 0.11.

## The SVG

| Part | Same? | Notes |
|---|---|---|
| Layout, frames, titles, labels, colours, attributes, percentages | same | |
| Random colours (without `hash`, `deterministic` or a palette map) | same for the first graph | they start afresh for every graph, so equal input gives an equal file; the original goes on where the last graph of the process stopped |
| The script | our own | zoom, search, reset, links that keep the view: the same controls, the same `id` and `class` names, the same URL parameters |
| Font names with `<` or `&` | differs | written as CSS escapes |

The script behaves as the original's does, with two exceptions: the text of the search prompt is
ours, and highlights are worked out again after a zoom.

## The program

One program, `flintstack`, has a command for each of inferno's eleven programs:
`flintstack flamegraph`, `flintstack diff-folded`, `flintstack collapse-perf` and so on. It also
answers to the old names, so a link is enough for existing scripts:

```sh
ln -s "$(command -v flintstack)" ~/.local/bin/inferno-flamegraph
```

| inferno 0.12.8 | flintstack |
|---|---|
| options, defaults, conflicts, exit codes 0, 1 and 2 | same |
| `--nameattr` with a missing file panics, exit code 101 | an ordinary error, exit code 1 |
| help text | our own wording; `--version` added |
| `RUST_LOG` takes a filter per module | `RUST_LOG` takes one level |
| closed output pipe | not an error |

## Differences in behaviour

| Input | inferno 0.12.8 | flintstack |
|---|---|---|
| Input that makes the original panic | panic | an error, or the part is ignored |
| perf: an event line without an event name | depends on earlier lines | counts as 1 |
| Folded stacks, `reverse_stack_order`: the first frame ends in a number | the number is read again as the count | the count is the last number of the line as it was given |
| A line with several faults | reports one of them | may report another one |

## The same, and worth knowing

These surprised us and are kept, because results have to stay comparable with older ones:

- `sample`, `vtune` and `vsprof` leave out some samples. In `vsprof` only the last row is written when
  the input ends, so its callers are missing. `sample` drops stacks that wait in a system call.
- `xctrace`: a row that only refers to an earlier backtrace is not counted.
- Control characters in function names are written to the SVG as they are, which XML does not allow.

A difference that is not in this file is a bug: please open an issue with the input.

# Sources

This specification was written by one party that never writes the implementation. Consulted
2026-12-31.

## Documentation

| Source | Version |
|---|---|
| `https://docs.rs/inferno/0.12.8/inferno/` item pages (not the source view) | 0.12.8 |
| `https://docs.rs/inferno/0.11.21/inferno/` item pages | 0.11.21 |
| `https://docs.rs/inferno/0.10.12/inferno/` item pages | 0.10.12 |
| `https://crates.io/api/v1/crates/inferno/{version}` and `/dependencies` | the three versions |
| `https://github.com/jonhoo/inferno`: `README.md`, `CHANGELOG.md`, `LICENSE` | tag v0.12.8 |
| `--help` of the 11 programs | 0.12.8 |

General knowledge of the public formats was used to write inputs: `perf script`, DTrace `ustack`,
macOS `sample`, VTune CSV, Visual Studio call tree CSV, `xctrace export` XML, GHC `.prof`, and the
published flame graph articles by Brendan Gregg.

## Experiments

- The programs of 0.12.8, installed from crates.io, run on inputs written for this purpose.
- Small Rust programs that call the public API of 0.12.8, 0.11.21 and 0.10.12, also with single
  features.
- A Python model of the SVG and the colours, compared with the original on 1,800 random inputs and
  on 20,000 names per palette.
- One real recording of macOS `sample` (macOS 27.4). The other formats were tested with written
  inputs. An attempt to record with `xctrace` failed on the test machine.
- Generated SVG files operated in headless Chromium with Playwright.

Everything between `<script` and `</script>` was removed before an SVG was looked at. Between two
runs only the fact that the script text changes with an option was recorded, not the text.

## Not opened

- any `.rs` file of inferno, or its copy in a local package registry
- the folders `src`, `tests`, `benches` and `flamegraph` of its repository
- the Perl scripts of FlameGraph
- the text of the script in the generated SVGs

All cases in `cases/` were written for this specification.

## Incidents

Panics of the original print a file name, a line number and, for assertions, the asserted
expression. This showed the following on the screen of the specifying party, without opening a file:

- `src/collapse/perf.rs:191`: `assertion failed: self.event_filter.is_some()` (seen twice)
- `src/collapse/vsprof.rs:111`: an assertion; its expression was cut off in the output
- `src/bin/flamegraph.rs:300`: the message about a missing attribute file, which is user-visible text

Log messages name their module, for example `inferno::flamegraph::attrs`. Compiler errors of the
test programs showed signatures only. None of this was used as design advice in the specification;
only the panics themselves are described.

**Prior knowledge.** Before this work the specifying party knew in general terms that flame graph
tools colour a name by a weighted hash of its first characters. The formulas in `04-colors.md` were
still derived from output colours and checked on 20,000 names per palette, as described there.

## Licence verdict

inferno is **CDDL-1.0**: the `license` field on crates.io says so for all three versions. Its
`LICENSE` file holds the CDDL 1.0 text, preceded by a note that exceptions are marked in single source
files. The CDDL is a file-based copyleft licence, so its code cannot be used in an
`MIT OR Apache-2.0` crate. Such a crate has to be written without that code. Names of public items,
option names, file formats and message texts are given here for compatibility. This is an engineering
assessment, not legal advice.

## Corrections found while implementing

The golden cases and the original agree. These statements in the text were too coarse, were corrected by further black-box
runs of the original programs, and are superseded by this list:

- dtrace: the argument list is cut at the last `(` or `<` that follows a `::`, before `->` is split. Without `::` nothing is cut.
- perf, `skip_after`: the name is compared after a hash was removed and escapes were decoded, with its arguments, before `->` is split.
- `sample`: a stack is not written if it ends in `read`, `__select`, `kevent`, `__psynch_cvwait`, `__semwait_signal`,
  `semaphore_wait_trap`, `mach_msg_trap`, `__workq_kernreturn`, `__wait4` or `__ulock_wait`. (`main-thread` ends in `read`.)
- VTune: the level is the number of spaces before the quote; spaces inside the quotes belong to the name.
- Visual Studio: a number needs a separator (space, `,` or `.`) between every three digits, or the error is
  `Missing thousands separator in number 'TEXT'`. A row is written when a row at its level or above follows; at the end of the
  input only the last row is written, so its callers are lost.
- xctrace: a row that only names a `tagged-backtrace` by `ref` is not counted, and an unknown `ref` there is no error.

# Command line programs

All need the feature `cli`. The full option texts can be read with `--help`; their wording is the
original's and need not be copied.

| Program | Input |
|---|---|
| `inferno-flamegraph` | any number of folded files |
| `inferno-diff-folded` | exactly two folded files |
| `inferno-collapse-perf`, `-dtrace`, `-sample`, `-vtune`, `-vsprof`, `-xctrace`, `-ghcprof`, `-recursive`, `-guess` | one file, or standard input |

## Common rules

- The result goes to standard output, messages to standard error.
- Without a path, standard input is read. `-` means standard input only for `inferno-flamegraph`,
  where it may be mixed with files. **Quirk:** the collapse programs and `inferno-diff-folded` look
  for a file named `-`.
- `-h`, `--help`: help on standard output, exit code 0. There is no `--version`.
- Options may come before or after paths; `--` ends the options. A value may follow `=` or a space.
  A value that starts with `-` needs `=`: `--minwidth=-1`.
- An option that takes one value cannot be repeated, except where noted.

| Exit code | Case |
|---|---|
| 0 | Success, also with warnings, and also when `-guess` finds no format |
| 1 | The library returned an error |
| 2 | Wrong usage: unknown option, bad value, missing path, conflict |
| 101 | Panic: see "Quirks" |

An error is shown as `Error: ` and the `Debug` form of the `io::Error`, for example
`Error: Custom { kind: InvalidData, error: "No stack counts found" }`,
`Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }`, or
`Error: Kind(InvalidData)`.

## Messages

All programs except `inferno-collapse-recursive` have:

- `-q`, `--quiet`: no log output. Wins over `-v`. The final `Error:` line still appears.
- `-v`, `--verbose`: repeatable. By default errors and warnings are shown; `-v` adds information
  messages. `-vv` and `-vvv` showed nothing more in the tested cases.

Form: `[WARN  target] message`, with the level padded to five characters. The environment variable
`RUST_LOG` works when neither `-q` nor `-v` is given.

## Collapse programs

| Program | Options (library option) |
|---|---|
| `-perf` | `--pid`, `--tid`, `--addrs`, `--jit`, `--kernel`, `--all` (= `--jit --kernel`), `--event-filter <STRING>`, `--skip-after <STRING>` (repeatable), `-n`/`--nthreads <UINT>` |
| `-dtrace` | `--includeoffset`, `-n`/`--nthreads <UINT>` |
| `-sample`, `-vtune` | `--no-modules` |
| `-ghcprof` | `--time` (default), `--ticks`, `--bytes`; each excludes the others |
| `-recursive`, `-guess` | `-n`/`--nthreads <UINT>` |
| `-vsprof`, `-xctrace` | none |

`--nthreads` has the number of logical cores as its default; 0 is accepted. The help text shows the
number.

## `inferno-diff-folded [OPTIONS] <PATH1> <PATH2>`

`-n`, `--normalize`; `-s`, `--strip-hex`. PATH1 is *before*, PATH2 is *after*.

## `inferno-flamegraph [OPTIONS] [PATH]...`

| Option | Library option | Default |
|---|---|---|
| `-c`, `--colors <STRING>` | `colors` | `hot` |
| `--bgcolors <STRING>` | `bgcolors` | from the palette |
| `--uicolor <#RRGGBB>` | `uicolor` | `#000000` |
| `--search-color <STRING>` | `search_color` | `#e600e6` |
| `--stroke-color <STRING>` | `stroke_color` | `none` |
| `--hash`, `--deterministic` | the same | off |
| `--colordiffusion` | `color_diffusion` | off |
| `--cp` | `palette_map`, see below | off |
| `-i`, `--inverted` | `direction` | off |
| `--truncate-text-right` | `text_truncate_direction` | off (left) |
| `--negate` | `negate_differentials` | off |
| `--no-sort` | `no_sort` | off |
| `--reverse` | `reverse_stack_order` | off |
| `--flamechart` | `flame_chart` | off |
| `--base <STRING>` (repeatable) | `base` | none |
| `--pretty-xml` | `pretty_xml` | off |
| `--countname`, `--nametype`, `--notes`, `--subtitle`, `--title <STRING>` | the matching field | as in `01-api.md` |
| `--factor`, `--fontwidth`, `--minwidth <FLOAT>` | `factor`, `font_width`, `min_width` | 1, 0.59, 0.01 |
| `--fontsize`, `--height`, `--width <UINT>` | `font_size`, `frame_height`, `image_width` | 12, 16, fluid |
| `--fonttype <STRING>` | `font_type` | `monospace` |
| `--nameattr <PATH>` | `func_frameattrs`, read from the file | none |

**Conflicts (exit 2)**, found by trying all pairs of 17 options: `--hash` with `--deterministic`;
`--colors` with `--colordiffusion`; and any two of `--no-sort`, `--reverse`, `--flamechart`.

**Title.** If the title is `Flame Graph` (by default or given), it is replaced by `Flame Chart` with
`--flamechart`, or else by `Icicle Graph` with `--inverted`. The library does not do this.

**`--cp`.** Reads `palette.map` in the working directory if it exists, uses its colours, and writes
the file again with the new names after the graph was made. After an error nothing is written.

**Bad values.** The message has the form `error: invalid value 'X' for '--opt <Y>': REASON`. For
colours REASON is the `FromStr` text of `01-api.md`, except for `--uicolor`:
`Expected a color in hexadecimal format, got: X`. For `--colors` the list of names is shown.

## Quirks

- `--nameattr` with a missing file panics (exit 101) with
  `Error reading PATH: Os { code: 2, ... }` instead of an ordinary error.
- `inferno-collapse-perf` and `-guess` can panic; see `06-collapse-perf.md` and
  `07b-collapse-other.md`.
- An empty input to `inferno-flamegraph` gives exit code 1, and an SVG with an error text is still
  written.
- `inferno-collapse-recursive` has neither `-q` nor `-v`.
- A closed output pipe is **not verified**.

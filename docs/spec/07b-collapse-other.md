# Other collapsers, part 2

The common rules are in `07-collapse-other.md`.

## Visual Studio (`collapse::vsprof`)

Input: the call tree summary of the built-in profiler, as CSV.

1. Empty input: `Ok`, empty output. Otherwise the first line, trimmed, must be exactly the header
   below. A byte order mark before it is accepted.

   `Level,Function Name,Number of Calls,Elapsed Inclusive Time %,Elapsed Exclusive Time %,Avg Elapsed Inclusive Time,Avg Elapsed Exclusive Time,Module Name,`

   If not, the message has four lines, and `FIRST` keeps its own line end:

   ```
   Expected first line to be header line
       HEADER
   but instead got
       FIRST
   ```

2. Each row: level, function name **in double quotes**, number of calls. The rest is not read. Blank
   lines are skipped. The level may be quoted or have spaces around it.
3. The count is the *number of calls*, not a time. Thousands separators are allowed:
   `"1,234"` is 1234. **Quirk:** other characters between the digits are dropped, so `1.5` is 15.
   A missing or empty number is 0.
4. Rows with count 0 are not written, but they are parents of deeper rows.
5. **Quirk:** the levels 0 and 1 are both the root level. The program name at level 0 is written as
   its own stack and is not a parent; a row at level 2 belongs to the last row at level 0 or 1.
6. **Quirk:** equal stacks are not added; the last count wins.
7. **Quirk (panic):** a level deeper by more than one step (for example 0 then 3, or 2 first) makes
   the original panic. An implementation should return an error; no golden case covers it.

Names are not changed.

| Problem | Message |
|---|---|
| Name not in quotes, or without its end | `Unable to parse function name from line:\nLINE` |
| Level or calls not a number | `Unable to parse integer from 'TEXT'` |

## xctrace (`collapse::xctrace`)

Input: the XML of `xcrun xctrace export` for the table `time-profile`. This section was tested with
hand-written XML in the documented shape, **not** with a real recording.

- Every `row` with a backtrace adds 1 to its stack. **Quirk:** the `weight` of the row is ignored.
  Rows without a backtrace are skipped.
- `backtrace` holds `frame` elements, leaf first. It may be inside a `tagged-backtrace`.
- An element is defined once with `id` and used again with `ref`. This holds for `backtrace` and
  `frame`, and for `tagged-backtrace`. Other elements are ignored.
- A frame is its `name` attribute with XML entities decoded; nothing else is changed. **Quirk:** a
  `;` in a name splits the frame later. The module is not used.
- A backtrace without frames gives a line with an empty stack.
- The schema name, the XML declaration and comments do not matter.
- Several `node` elements are read in one run.

| Problem | Message |
|---|---|
| The root element is not `trace-query-result`, or the input ends early or is empty | `Unexpected EOF` |
| Broken XML | `Read xml event failed: DETAIL` (DETAIL comes from the XML library) |
| Unknown reference | `Invalid backtrace ref id: N`, `Invalid frame ref id: N` |
| Definition used before it appears | the same message |
| A frame id defined twice | `Repeated frame id in xctrace output: FrameId(N)` |
| `backtrace` without `id` and `ref` | `No id found in attributes` |
| `frame` without `ref`, and without `id` or `name` | `Get ref_id or attributes of frame failed.` |
| An id that is not a whole number | `Unrecognized id: TEXT: ParseIntError { kind: InvalidDigit }` |

## GHC (`collapse::ghcprof`)

Input: a `.prof` report.

1. Lines are skipped until the header of the cost centre tree: a line that starts with
   `COST CENTRE` (blanks before it are allowed), has `MODULE` and `SRC`, and has `%time %alloc` twice.
   The short table at the top of the report does not fit. If there is no such line: warning
   `File ended before start of call graph`, `Ok`, empty output.
2. The one line after the header is skipped (it is blank in real reports).
3. Rows follow until a blank line or the end. The text after that is not read.

**Columns are found by position**, in characters, from the header:

| Value | Position |
|---|---|
| Cost centre | from the start to the column of `MODULE`; leading spaces are the level, one per level |
| Module | the first word from the column of `MODULE` |
| `%time` (own) | the first word from the column of the first `%time` |
| `ticks` | the first word after the end of the second `%alloc` |
| `bytes` | the first word after the end of `ticks` |

**Quirk:** a cost centre name that is wider than its column, or a source position that pushes the
numbers to the right, gives wrong names or wrong counts (often 0).

- Frame: `MODULE.COST CENTRE`, for example `Main.main`.
- Count: `PercentTime`: the percentage x 10, cut to a whole number (`10.4` is 104). `Ticks`, `Bytes`:
  the number itself, cut to a whole number. Negative values are 0.
- Every row is written, also with count 0. Equal stacks are added.

| Problem | Message |
|---|---|
| Header without the column | `Expected 'ticks' column but it was not present`, same for `'bytes'` |
| Level deeper by more than one, or first row not at level 0 | `Skipped indentation level at line:\nLINE` |
| No number at the position | `Invalid cost field: "TEXT"` (quoted) |

## Recursion (`collapse::recursive`)

Input: folded lines. In each stack, equal frames next to each other become one:
`a;b;b;b;c 3` becomes `a;b;c 3`. `a;b;a;b` stays. Then equal stacks are added.

- The count is the text after the last space, a whole number of 64 bits. Everything before it is the
  stack; it is not trimmed, so ` a;a` stays.
- **Any** other line, also a blank one or one with a fraction, stops with an error of kind
  `InvalidData` without its own message: it displays as `invalid data`.
- Lines with count 0 are written. A line starting with `#` is not special. CR LF works.
- A line with two counts is not understood as such: `a;a 1 2` has the frames `a` and `a 1`.

## Detection (`collapse::guess`)

The start of the input is offered to the collapsers for perf, dtrace, sample, vtune, vsprof,
xctrace and ghcprof. The first that answers `Some(true)` handles the whole input, with the message
`Using NAME collapser` at information level. Folded input is not detected.

- If none fits, `No applicable collapse implementation found for input` is logged at error level.
  **Quirk:** the result is still `Ok`, and the output is empty.
- **Quirk (panic):** empty input makes the original panic.
- **Quirk (time):** as long as no collapser is sure, detection reads on to the end of the input, and
  its time grows with the square of the size: about 2 s for 80 kB of comment lines, more than 8 s
  for 240 kB. An implementation should look at each line once or stop at a limit.

### `is_applicable` answers

| Collapser | `Some(true)` | `Some(false)` | `None` |
|---|---|---|---|
| dtrace | After the first blank line: frames that hold a backtick or start with `0x`, then a number | Another line there | No blank line, or no number yet |
| sample | A line starting `Call graph:`, later one starting `Total number in stack` | The second without the first | Otherwise |
| vtune | A line that starts with the header | never seen | Otherwise |
| vsprof | First line is the header | Otherwise, also for too little text | Empty text only |
| xctrace | An XML declaration, and `<trace-query-result` after it | never seen | Otherwise |
| ghcprof | A tree header line | never seen | Otherwise |
| recursive | never | Any text | never seen |
| guess | **Quirk:** the call panics | | |

"Never seen" means that no tested input gave this answer.

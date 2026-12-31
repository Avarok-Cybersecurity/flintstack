# Other collapsers, part 1: DTrace, `sample`, VTune

Part 2 (`07b-collapse-other.md`) covers Visual Studio, xctrace, GHC, recursion and detection.

Common to all: output lines are `stack count\n`, sorted by bytes. For input that is not UTF-8,
DTrace, recursion and detection return `InvalidData`, `stream did not contain valid UTF-8`; the
others replace the bad bytes by U+FFFD. Unless stated otherwise nothing is written when an error is returned. Errors are of
kind `InvalidData`; `LINE` stands for the input line. "Rust escapes" and "tidying" refer to
`06-collapse-perf.md`.

## DTrace (`collapse::dtrace`)

Input: the output of an aggregation on `ustack()` or `stack()`.

1. Everything up to and including the first blank line is the header. **Quirk:** input without
   header and blank line therefore loses its first stack. If the input ends in the header, the
   warning `File ended while skipping headers` is logged, the result is `Ok`, and the output is empty.
2. Then, blank lines are ignored everywhere. So a kernel stack and a user stack with a blank line
   between them make one stack.
3. A line that is only digits after trimming (64 bits) ends the stack and is its count. Every other
   line is a frame, leaf first.
4. If frames are left at the end without a count: `Input data ends in the middle of a stack.`

**Frames**

- Leading and trailing blanks are removed.
- The offset, from the last `+` to the end, is removed. **Quirk:** any text after `+` counts as an
  offset. With `includeoffset` the offset stays, except on the leaf.
- `a->b->c` becomes `a`, `b_[i]`, `c_[i]`.
- In ``module`function``, a Rust hash at the end of the function is removed, the Rust escapes are
  decoded, `;` becomes `:`, and arguments are cut as in tidying. Without a backtick the hash stays.
- A frame such as `--` or `0x7fff12` is kept as it is.

Equal stacks are added together. A count without frames gives a line with an empty stack (` 5`).
**Quirk.** The number of threads does not change the result.

Example (`cases/dtrace/basic`): a kernel stack `read`, `sys->enter->inner` above a user stack `read`,
`main` gives ``app`main;libc`read;kernel`sys;enter_[i];inner_[i];kernel`read 14``.

## macOS `sample` (`collapse::sample`)

1. Lines before the first line that starts with `Call graph:` are skipped. If there is none: warning
   `File ended before start of call graph`, `Ok`, empty output.
2. The graph ends at a line that starts with `Total number in stack`. If the input ends first:
   `File ended before end of call graph`.
3. Blank lines are skipped.
4. A graph line has four spaces, then two indentation characters per level, a count, a space, and
   the frame. Indentation characters are space, `+`, `!`, `:` and `|`.

| Problem | Message (`\n` is a line break) |
|---|---|
| Fewer than 4 spaces | `Stack line doesn't start with 4 spaces:\nLINE` |
| Level deeper by more than one | `Skipped indentation level at line:\nLINE` |
| Odd number of indentation characters | `Odd number of indentation characters for line:\nLINE` |
| No space after the count | `Unable to parse stack line:\nLINE` |
| Count is not a number | `Invalid samples field: TEXT` |

**What is written.** Only stacks that end at a line without children, with the count of that line.

- **Quirk:** the own samples of a line with children (its count minus the sum of its children) are
  lost.
- **Quirk:** if one stack appears twice, the last count replaces the first. They are not added.
- **Quirk:** a stack whose last frame ends in `main-thread` is not written.
- **Quirk:** an empty graph writes one line, a space and `0`.

**Frame name**

- Function = the text before the first `(`, trimmed at its end.
- Module = the text after the last `(in `, or the whole text if there is none, up to the next `)`.
  One `.dylib` at its end is removed.
- Result: ``module`function``; only the function with `no_modules`. Without any `)`, the function
  alone.
- A Rust hash is removed and the Rust escapes are decoded. A `;` in the input is **not** replaced
  (**Quirk**: it splits the frame later).
- **Quirk:** a line with brackets but without `(in ` uses its own text as module:
  `worker  (serial)` becomes ``worker  (serial`worker``. The thread lines of current macOS versions
  have this form, so every stack starts with such a frame.

## Intel VTune (`collapse::vtune`)

Input: CSV of the top-down report with the columns function stack, own CPU time, module.

1. Lines before the first line that starts with `Function Stack,CPU Time:Self,Module` are skipped.
   If there is none: warning `File ended before header`, `Ok`, empty output.
2. Each row is `function,seconds,module`. The module is everything after the second comma.
   Blank lines are skipped. CR LF works.
3. The function may be in double quotes; then it can hold commas. The level is the number of leading
   spaces of the function, inside the quotes; one space per level, 0 for the first row.
4. Count = seconds x 1000, rounded, halves up. Any number that Rust can parse as `f64` is accepted.
   Negative values and `nan` give 0; infinity gives the largest 64-bit number.
5. Every row with a count above 0 is written with its whole stack. The time is own time, so nothing
   is lost. **Quirk:** if one stack appears twice, the last count replaces the first.

Frame name: ``module`function``. Only the function if the module is empty or `no_modules` is set.
Names are not changed: `;`, arguments and hashes stay.

| Problem | Message |
|---|---|
| Level deeper by more than one | `Skipped indentation level at line:\nLINE` |
| Not three columns, or a quote without its end | `Unable to parse stack line:\nLINE` |
| Time is not a number | ``Invalid `CPU Time:Self` field: TEXT`` |

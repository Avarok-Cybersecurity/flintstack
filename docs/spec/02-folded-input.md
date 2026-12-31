# Folded input

This is the input of the flame graph functions and of `inferno-flamegraph`.

## Line grammar

A line is trimmed at both ends first. Then:

1. A blank line, or a line that starts with `# ` (hash and space), is ignored without a warning.
   `#x 3` is an ordinary stack named `#x`.
2. The text after the last ASCII space is the count. It must match `[0-9]+(\.[0-9]*)?` and its
   integer part must fit in 64 unsigned bits. No sign, exponent or leading dot; a tab does not
   separate.
3. The text before that space, trimmed at its end, is the stack.
4. If the stack itself ends in a space and another count, the line is differential: the first
   number is *before*, the second is *after*. The sample count is *after*, and
   `delta = after - before`. The remaining text, trimmed at its end, is the stack.
5. Any other line is invalid. It is skipped, and one warning gives the number of such lines at the
   end: `Ignored N lines with invalid format`. A line without a space (for example `#`) is invalid.

The stack is split at every `;`. Frames keep their inner and outer spaces, may be empty
(`a;;b`, `;c`, `d;` all have an empty frame), and may hold any other character.

A count with a non-zero fraction is cut to its integer part, and this warning is logged once:

> The input data has fractional sample counts that will be truncated to integers. If you need to retain the extra precision you can scale up the sample data and use the --factor option to scale it back down.

Counts such as `2.`, `2.0` or `2.00` give no warning. Either count of a differential line can warn.

Bytes that are not UTF-8 give an `InvalidData` error, `stream did not contain valid UTF-8`.

## Sources of lines

- `from_reader`, `from_readers`, `from_files` and `from_lines` give the same result for the same lines.
- Several inputs are joined with nothing between them. **Quirk:** if one input does not end in a
  newline, its last line and the first line of the next input become one line.
- In `from_files`, a path `-` is standard input; an empty list also means standard input. A second
  `-` reads nothing.

## Order

By default all lines are sorted by the bytes of the whole trimmed line, count included. This is
also true for `from_lines`, although the original's documentation says that its input must be sorted.

| Option | Effect |
|---|---|
| `no_sort` | Lines keep their order. The stack part of each line must not be smaller (by bytes) than that of the line before, or the result is `InvalidData`, `unsorted input lines detected`, with nothing written. Invalid lines and lines with count 0 take part in this check. |
| `reverse_stack_order` | The frames of each stack are reversed, then the lines are always sorted. With `no_sort` a warning is logged: ``Input lines are always sorted when `reverse_stack_order` is `true`. The `no_sort` option is being ignored.`` |
| `flame_chart` | The lines are taken last to first and are not sorted. Equal neighbours still merge. |

`reverse_stack_order` wins over `flame_chart`. With `no_sort` and several inputs, the joined lines
are checked as one input; they are not sorted together.

## Base functions

`base` is a list of names. It applies only in the default order (**Quirk:** it is ignored with
`no_sort`, `reverse_stack_order` and `flame_chart`).

- A line is kept only if one of its frames equals one of the names exactly. **Quirk:** the first
  and the last frame of the stack are never compared.
- A kept stack is cut so that it starts at the matching frame. If several frames match, the
  deepest one is used.
- A line without a match is dropped silently.

Example: with base `main`, `x;main;p;q 5` becomes `main;p;q 5`; `main;p 2` is dropped.

## Building frames

The lines are laid side by side on an axis that starts at 0; each takes a width equal to its
count. A row `all` (depth 0, internal name: empty string) covers everything.

- A line shares its leading frames with the previous line as far as the names are equal; these
  frames get wider. The remaining frames of the previous line end, and the remaining frames of the
  new line begin.
- A frame therefore merges only with its direct neighbour, not with an equal name elsewhere.
- A line with count 0 takes part, with width 0.
- The sum wraps at 64 bits in release builds. **Quirk.**

**Emission order.** Frames are written when they end. When several end together, the shallowest is
written first. The random colours depend on this order (`04-colors.md`).

## Culling

A frame is left out if `100 * width / total < min_width`. A frame exactly at the limit stays.
Culling does not change the position of other frames. The number of rows, and so the height, comes
from the deepest frame that is left. If `min_width` is above 100, a graph without frames is written.

## Differential input

- The *delta* of a line belongs to its last frame. Frames that the same line opens above it get
  delta 0. Frames that were open already keep what they had.
- **Quirk:** if a line opens no new frame (a repeated stack, or in a flame chart a stack that is a
  prefix of the open one), its delta is lost.
- A line with one count gives its new frames no delta at all: they get an ordinary colour, and no
  delta in the title. Both kinds of line can be mixed.
- The row `all` has delta 0 if the first line is differential, and no delta otherwise.
- The largest absolute delta scales the colours. It is at least 1 and covers every valid line,
  also those whose frames were culled or whose delta was lost.
- `negate_differentials` changes the sign of every delta, in the text and in the colour.

The widths always come from the *after* counts.

## No samples

If the total is 0 (no input, no valid line, all counts 0, or no line with a base function), the
error `No stack counts found` (`InvalidData`) is returned, the same text is logged at error level,
and a small SVG with a message is still written; see `03-svg-layout.md`.

Cases: `cases/flamegraph/` (`unsorted-invalid`, `empty-frames`, `base`, `flamechart`, `reverse`,
`mixed-diff`, `differential`, `min-width`, `no-sort-error`, `empty`).

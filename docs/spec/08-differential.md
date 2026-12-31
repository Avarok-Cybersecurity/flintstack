# Differential profiles

`differential::from_files` and `from_readers` compare two folded profiles and write lines with two
counts, `stack before after\n`, for the flame graph functions.

## Input lines

- The line is trimmed at its end only for the line break. The count is the text after the last space;
  it must be a whole number, or a number with a fraction. Signs, exponents and a leading dot are invalid.
- The rest is the stack. Spaces at its end are removed, spaces at its start stay.
- Any other line, also a blank one or a comment, is skipped with a warning of its own:
  `Unable to parse line: LINE`, a line break, and four spaces.
- **Quirk:** a space after the count makes the line invalid.
- Fractions are cut. The warning
  `The input data has fractional sample counts that will be truncated to integers` is logged once
  for each input.
- Lines with two counts are not understood: the first count becomes part of the stack.
- Bytes that are not UTF-8 are replaced by U+FFFD; there is no error.

## Result

- Equal stacks within one input are added.
- Every stack of either input gives one line. A stack that is missing in one input has 0 there.
  Lines with 0 and 0 are written.
- **The order of the lines is not defined** and changes from run to run. The golden cases are sorted
  by bytes; compare sorted output. The flame graph functions sort anyway.
- Two empty inputs give empty output and no error.

## Options

- `normalize`: each *before* count is multiplied by (sum of all after) / (sum of all before) and cut
  to a whole number. The sums cover all stacks. If the sum of before is 0, the counts stay 0. If the
  sum of after is 0, they become 0. Example: before `a 100, b 50, c 1`, after `a 30, b 10` gives
  `a 26 30`, `b 13 10`, `c 0 0`.
- `strip_hex`: every `0x` followed by at least one hexadecimal digit is replaced by `0x...`; stacks
  that become equal are added. `0X1` and `0x` alone stay. Digits end at the first other character:
  `x0x1y` becomes `x0x...y`.

## Errors

Only errors of the inputs, the files and the writer. A missing file gives `NotFound`.

## Use in a graph

Widths come from the second profile. To see functions that vanished, compare in the reverse order and
set `negate_differentials`; see `02-folded-input.md` and `04-colors.md`.

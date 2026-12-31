# perf collapser

Input: the text of `perf script`. Output: folded lines sorted by bytes, `stack count\n`, equal
stacks added together. The result does not depend on `nthreads` (0, 1, 2 and 16 tested).

## Reading

- A line that starts with `#` is ignored.
- Bytes that are not UTF-8 are replaced by U+FFFD; there is no error. CR LF line ends work.
- An event line starts a sample. The lines up to the next blank line are its frames, leaf first.
- The last sample counts also without a final blank line.
- A sample without frames gives no output.

## Event line

Example: `my prog 100/101 [000] 10.000001:     250000 cycles:u: `

1. **Process name**: the text up to the first token that consists of digits, or of digits, `/`
   and optional digits. Leading blanks are removed; each other space becomes `_`. Characters such
   as `;` stay.
2. **Numbers**: `P/T` is process and thread. A single number is the thread; the process is then `?`.
3. **Time**: everything up to the first `:` after the numbers.
4. **Event**: the text up to the next `:` (or the end). Its last token is the event name. If the
   token before it, separated by one space, is a whole number, it is the **period**; otherwise the
   period is 1. So `cycles:u:` has the name `cycles`.
5. **Rest**: after that `:`, an optional modifier up to the next space or `:` is skipped. If more
   text follows, it is a frame, and the sample ends with this line.

If there is no process number followed by a space, the line is reported as
`Weird event line: LINE` (warning) and ignored, and so are the lines after it until a line can be
read as an event line.

An event line without any `:` after the numbers is accepted and has no event name.

## Which samples count

- `event_filter: Some(name)`: only samples whose event name is equal to it.
- `None`: the first event name seen becomes the filter, with the information message
  `Filtering for events of type: NAME`. Samples of other events are ignored.
- An event line without a name is always accepted.
- If nothing matches, the output is empty and there is no error.

The count added for a sample is its period.

**Quirk (panic).** With no filter set, a blank line before the first recognised event, for example
a blank first line, makes the original panic. An implementation should ignore the line instead;
no golden case covers it.

## Root of the stack

The process name, then:

| Option | Root |
|---|---|
| none | `app` |
| `include_pid` | `app-PID` |
| `include_tid` (wins, implies the first) | `app-PID/TID` |

With a single number: `app-?` and `app-?/TID`.

## Frame line

Form: address, symbol, module in brackets, for example
`    ffffffff81000010 do_syscall_64+0x5b ([kernel.kallsyms])`.

- The module is the last bracket group. It holds no space and ends the line.
- An offset `+0x...` at the end of the symbol is removed.
- A symbol that starts with `(` is dropped. **Quirk:** this drops
  `(anonymous namespace)::f` as well.
- A line without this form is reported as `Weird stack line: LINE` (warning) and ignored.

### Unknown symbols

`[unknown]` becomes `[file name of the module]`, or stays `[unknown]` if the module is also
`[unknown]`. With `include_addrs` the address is added: `[libz.so.1 <7f00>]`. This happens only for
unknown symbols.

### Inlined functions

A symbol `a->b->c` gives three frames: `a`, `b_[i]`, `c_[i]`. The suffix `_[i]` does not depend on
an option.

### Annotations

| Option | Applies to modules | Suffix |
|---|---|---|
| `annotate_kernel` | starting with `[` (not `[unknown]`), ending in `.ko`, or with a file name that starts with `vmlinux` | `_[k]` |
| `annotate_jit` | `/tmp/perf-N.map`, or a file named `jitted-N-N.so` | `_[j]` |

- Only the first frame of an inlined group gets it.
- `_[j]` is not added twice. **Quirk:** `_[k]` is.

### Tidying names

Applied to each frame, in this order as far as it can be observed:

1. A Rust hash at the end, `h` and 16 hexadecimal digits, is removed with the `::` before it.
   **Quirk:** it is also removed without the `::`. A suffix such as `.llvm.123` after the hash
   prevents this.
2. Only if a hash was removed, the old Rust name escapes are decoded; see below.
3. `;` becomes `:`.
4. Everything from the first `(` on is removed, if that `(` is outside `<>` and `{}`. It is kept if
   the character before it is `.` (Go methods such as `foo.(*T).m`) or if it starts
   `(anonymous namespace)`. A closing bracket without an opening one stops the cut. Spaces before
   the cut stay. `operator()(int)` becomes `operator`.
5. If the process name starts with `java` and the name contains `/`, a leading `L` is removed.

### Rust escapes

A `_` at the start of the name is dropped if a `$` follows it. Then, from left to right:

- `..` becomes `::`. A single `.` stays.
- `$SP$` `@`, `$BP$` `*`, `$RF$` `&`, `$LT$` `<`, `$GT$` `>`, `$LP$` `(`, `$RP$` `)`, `$C$` `,`.
- `$u20$` space, `$u21$` `!`, `$u22$` `"`, `$u27$` `'`, `$u2b$` `+`, `$u3b$` `;`, `$u3d$` `=`,
  `$u5b$` `[`, `$u5d$` `]`, `$u7b$` `{`, `$u7d$` `}`, `$u7e$` `~`. All other values `$u00$` to
  `$uff$` are unknown.
- At the first `$` that does not begin one of these, decoding stops and the rest of the name stays
  as it is, including later `..` and known escapes.

Without a hash nothing is decoded: `no..hash$LT$` stays. Steps 3 and 4 work on the decoded name.

## `skip_after`

The names are compared with the raw symbol: offset removed, but before all other changes, so a Rust
hash must be included. Counting from the leaf, the first match becomes the root of the stack: its
callers and the process name are left out. Without a match the stack is unchanged.

## Detection (`is_applicable`)

- `Some(true)`: the text begins, after comment lines and blank lines, with an event line followed by
  a valid frame line.
- `None`: only comments, blank lines, or an event line without a frame yet.
- `Some(false)`: anything else.

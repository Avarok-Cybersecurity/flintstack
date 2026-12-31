# Speed

A profile repeats itself: many samples, far fewer different stacks, and few different functions. The
time goes into reading the same text again and again, so the work per repeated line decides.

## Folding

- **A line is looked up before it is understood.** The key is the raw text of the frame line after
  the address. If it was seen before, its number is known, and nothing is parsed: no symbol, module,
  offset or template argument. Parsing happens once per distinct line.
- **A stack is a sequence of 4-byte numbers.** Counting it is one hash and one comparison over that
  sequence; no string is built.
- **Text is built once per distinct stack**, at the end.
- **Sorting compares numbers.** The distinct frames are sorted as text once. After that a stack is
  compared by the ranks of its frames.
- **Threads get whole blocks**, not samples, and share nothing until the end.

The gain is smallest where little repeats or little is parsed: `recursive` and `differential` read
lines that are mostly different from each other, and the work is a hash table of whole lines.

- **Text is checked by the block**, once, instead of line by line.
- **Tables never move their contents.** They grow by chunks, so nothing is copied to make room, and a
  process that folds many profiles uses the same memory again.

## Drawing

- **No XML layer.** The writer appends bytes to one buffer. Text is copied in runs between the
  characters that have to be escaped, and most names have none.
- **Numbers are written by hand**: positions have four decimals and percentages two, which is integer
  arithmetic.
- **One pass, no map of frames.** Because the stacks are sorted, a frame is known to be complete when
  the next stack does not share it.

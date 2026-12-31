# Architecture

```mermaid
graph LR
    P["profiler output"] --> C["collapse::*"]
    C -->|"folded stacks"| M["flamegraph::merge"]
    M -->|"frames"| S["flamegraph::svg"]
    S --> O["SVG"]
    C -->|"two profiles"| D["differential"]
    D -->|"folded, two counts"| M
```

## Folding

`perf`, `dtrace` and `recursive` see large inputs and share one path:

1. `collapse/parallel.rs` reads blocks of about 1 MB per thread, cut at the end of a record. Input that
   is in memory already is used in place.
2. Each thread keeps a `Stacks`: a table from the raw text of a line to a number, a table from a
   sequence of numbers to a count, and the text of each number's frames.
3. `collapse/lines.rs` merges the threads' tables, sorts the stacks and writes the lines, on the
   same number of threads.

Threads live for one block (`std::thread::scope`), so nothing outlives a call.

The other formats are small or are trees; each is one pass that keeps the open path of frames.
`guess` looks at the first lines and then hands everything to the one format it found.

## Drawing

1. `flamegraph/lines.rs` splits lines into stack and count, and sorts them unless they are in order.
2. `flamegraph/merge.rs` walks over the sorted stacks. The common prefix with the previous stack
   stays open; the rest is closed and becomes frames. Frames too narrow to draw are dropped here.
3. `flamegraph/svg/` lays out and writes. `svg/frame.rs` writes one frame; it is the inner loop.
   `flame.js` is copied into the file.

## Shared parts

| File | What |
|---|---|
| `util/table.rs` | set of slices with dense numbers: open addressing, contents in chunks that never move |
| `util/hash.rs` | folded multiply over 8-byte words, seeded at random per call |
| `util/count.rs` | count per whole line, for `recursive` and `differential` |
| `util/number.rs` | integers and fixed-point numbers as text |
| `util/mod.rs` | lines, trimming and text checks for whole blocks |

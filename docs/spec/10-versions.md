# Differences between versions

Compared: 0.12.8 with 0.11.21, and 0.11.21 with 0.10.12. Sources: the item pages of each version,
the changelog, and one program compiled against each version and run on the same inputs. "Output"
excludes the script text, which was not compared.

## 0.11.21 to 0.12.8

**Types**

| Change | Item |
|---|---|
| Retyped | `flamegraph::from_files`, `from_lines`, `from_reader`, `from_readers` return `std::io::Result<()>`. In 0.11.21 they return `quick_xml::Result<()>` of quick-xml 0.26. |
| Added | module `collapse::xctrace` with `Folder` |

No other public item, field, variant, constant, trait implementation, default or feature changed.
Both versions have edition 2021 and Rust 1.71.

**Error text.** The 0.11 error displays as `I/O error: No stack counts found`; its `Debug` form is
`Io(Custom { ... })`. In 0.12 it is the plain I/O error.

**Output**

- Percentages of very large counts: with one line of 2^64 - 1 samples 0.11.21 prints `1.00%`,
  0.12.8 prints `100.00%`.
- The order of lines from `differential` is not fixed in any of the three versions.
- The changelog says 0.12.1 trims stacks that are reversed. A normal input showed no difference.

All other tested output is the same: 16 palettes in 3 colour modes, straight, inverted, reversed,
flame chart, diffusion, fixed width, subtitle, pretty form, perf, dtrace, sample, vtune, guess.

## 0.10.12 to 0.11.21

**Types**

| Change | Item |
|---|---|
| Retyped | `collapse::perf::Options::skip_after`: `Option<String>` in 0.10.12, `Vec<String>` since 0.11.0 |
| Retyped | The four `flamegraph::from_*` functions: `quick_xml::Result` of quick-xml 0.22 in 0.10.12 |
| Added | `flamegraph::Options` fields `uicolor`, `stroke_color`, `base` |
| Added | `flamegraph::color::StrokeColor`, `flamegraph::color::parse_hex_color` |
| Added | `flamegraph::color::MultiPalette::Python` (the enum is not `non_exhaustive`) and the palette name `python` |
| Added | `Eq` for `BackgroundColor`, `BasicPalette`, `MultiPalette`, `Palette`, `SearchColor` |
| Added | `flamegraph::color::Palette::VARIANTS` |
| Added | `flamegraph::defaults::STROKE_COLOR`, `UI_COLOR` |
| Added | modules `collapse::vsprof`, `collapse::recursive`, `collapse::ghcprof` |

No item was removed or renamed. The feature names are the same. 0.10.12 has edition 2018 and
declares no Rust version; its `multithreaded` feature also implies `num_cpus`.

**Defaults.** `FONT_TYPE` and `Options::font_type`: `Verdana` in 0.10.12, `monospace` later.

**SVG output**

- The style line for `text` in 0.10.12 is
  `text { font-family:"Verdana"; font-size:12px; fill:rgb(0,0,0); }`. Every font name is quoted.
- 0.10.12 has no `fill` on the control texts, no `#matched` style line, and no `text-anchor:end`
  for `#search`. `search` and `matched` have `x = W - 110` instead of `W - 10`.
- `js`: names with `/node_modules/` are green in 0.10.12 and purple later.
- `rust`: 0.10.12 does not drop the part before a backtick, so ``app`std::x`` is aqua there and
  orange later.
- Frames, titles, labels and all other colours are the same.

**Collapsers**

- perf, period: 0.10.12 counts every sample as 1. Later versions add the period if the event line
  has one. **This changes the counts for most real inputs.**
- perf, Java: with `include_pid` or `include_tid` 0.10.12 keeps the leading `L` of class names.
- perf, JIT: 0.10.12 adds `_[j]` also to a name that has it; later versions do not.
- dtrace: the changelog names a fix for combined kernel and user stacks in 0.11.21. The tested
  input gave the same result in all versions.

## Notes for a compatible crate

- One crate version can have only one return type. Callers that use `?` into `Box<dyn Error>`,
  `anyhow` or a type with `From<io::Error>`, or that only print the error, compile with
  `io::Result`. Callers that name `quick_xml::Error` (for a `From` implementation, or a match on
  its `Io` variant) do not. These need a change, or a separate 0.11 release line.
- `skip_after = Some(name)` (0.10) and `skip_after = vec![name]` (0.11 and later) cannot both compile.
- Cargo resolves `inferno = "0.11"` or `"0.10"` only to a package with that version. With
  `package = "flintstack"` the version requirement is the caller's own choice. A `[patch]` needs a
  package that is itself named `inferno` with a matching version.
- `flamegraph::Options`, the collapse options and `ghcprof::Source` are `non_exhaustive`: more fields
  break nobody. `MultiPalette`, `BasicPalette`, `Palette`, `BackgroundColor`, `StrokeColor`,
  `Direction`, `TextTruncateDirection` and `differential::Options` are exhaustive: another variant
  or field breaks callers.

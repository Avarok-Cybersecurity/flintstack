# Public API

License field `CDDL-1.0`, edition 2021, `rust-version = "1.71.0"`. The library name is `inferno`.
`Result` below means `std::io::Result` everywhere.

## Features

`default = ["cli", "multithreaded", "nameattr"]`.

| Feature | Effect on the public API |
|---|---|
| `cli` | None. It is needed to build the programs (`clap`, `env_logger`). |
| `multithreaded` | None in types. Default `nthreads` is the number of logical cores with it and 1 without it. `nthreads` fields exist, and any value is accepted, in both cases. |
| `nameattr` | Adds `flamegraph::FuncFrameAttrsMap` and the field `flamegraph::Options::func_frameattrs`. Without it both are absent. |

Optional dependencies also create implicit features of the same name: `clap`, `env_logger`,
`crossbeam-channel`, `crossbeam-utils`, `dashmap`, `indexmap`. Compiled and checked: no features,
each feature alone, `cli` + `multithreaded`, and `multithreaded` + `nameattr`; the programs were
built with all three.

The one public dependency is `rgb` 0.8 (`flamegraph::color::Color` is an alias of `rgb::RGB8`).

## Module `collapse`

```rust
pub trait Collapse {
    fn collapse<R: BufRead, W: Write>(&mut self, reader: R, writer: W) -> Result<()>;
    fn is_applicable(&mut self, input: &str) -> Option<bool>;
    // provided:
    fn collapse_file<P: AsRef<Path>, W: Write>(&mut self, infile: Option<P>, writer: W) -> Result<()>;
    fn collapse_file_to_stdout<P: AsRef<Path>>(&mut self, infile: Option<P>) -> Result<()>;
}
```

- The trait can be implemented outside the crate. It is not dyn compatible.
- `is_applicable`: `Some(true)` = this format, `Some(false)` = certainly not, `None` = needs more input.
- `collapse_file`: `None` reads standard input. A missing file gives the operating system error
  (`NotFound`). A relative path is relative to the working directory.

| Module | `Options` fields | `Folder` implements |
|---|---|---|
| `dtrace` | `includeoffset: bool`, `nthreads: usize` | `Default`, `From<Options>` |
| `ghcprof` | `source: Source` | `Clone`, `Default`, `From<Options>` |
| `guess` | `nthreads: usize` | `Clone`, `Default`, `From<Options>` |
| `perf` | see below | `Default`, `From<Options>` |
| `recursive` | `nthreads: usize` | `Clone`, `Default`, `From<Options>` |
| `sample` | `no_modules: bool` | `Clone`, `Default`, `From<Options>` |
| `vtune` | `no_modules: bool` | `Clone`, `Default`, `From<Options>` |
| `vsprof` | none (no `Options` type) | `Default` |
| `xctrace` | none (no `Options` type) | `Default` |

Every `Folder` also implements `Collapse`. No `Folder` implements `Debug`. For `perf`, `dtrace` and
`recursive` the original's documentation lists the implementation as a blanket one over a private
trait; callers cannot tell the difference.

`perf::Options`: `annotate_jit: bool`, `annotate_kernel: bool`, `event_filter: Option<String>`,
`include_addrs: bool`, `include_pid: bool`, `include_tid: bool`, `nthreads: usize`,
`skip_after: Vec<String>`.

`ghcprof::Source` is `#[non_exhaustive]`: `PercentTime` (default), `Ticks`, `Bytes`. It implements
`Clone`, `Debug`, `Default` (not `Copy`, not `PartialEq`).

Every collapse `Options` is `#[non_exhaustive]` and implements `Clone`, `Debug`, `Default`.
Defaults: all booleans false, `None`, empty `Vec`, `nthreads` as above. A `Folder` can be
used for more than one input, except `xctrace`: **Quirk**, a second input that repeats a frame id
of the first fails with `Repeated frame id in xctrace output: FrameId(N)`.

## Module `differential`

```rust
#[derive(Clone, Copy, Debug, Default)]
pub struct Options { pub normalize: bool, pub strip_hex: bool }   // NOT non_exhaustive
pub fn from_files<P1: AsRef<Path>, P2: AsRef<Path>, W: Write>(
    opt: Options, file_before: P1, file_after: P2, writer: W) -> Result<()>;
pub fn from_readers<R1: BufRead, R2: BufRead, W: Write>(
    opt: Options, before: R1, after: R2, writer: W) -> Result<()>;
```

Both defaults are false. `Options { normalize: true, strip_hex: false }` compiles in callers.

## Module `flamegraph`

```rust
pub fn from_files<W: Write>(opt: &mut Options<'_>, files: &[PathBuf], writer: W) -> Result<()>;
pub fn from_lines<'a, I: IntoIterator<Item = &'a str>, W: Write>(
    opt: &mut Options<'_>, lines: I, writer: W) -> Result<()>;
pub fn from_reader<R: Read, W: Write>(opt: &mut Options<'_>, reader: R, writer: W) -> Result<()>;
pub fn from_readers<R, W>(opt: &mut Options<'_>, readers: R, writer: W) -> Result<()>
    where R: IntoIterator, R::Item: Read, W: Write;
pub use color::Palette;
```

`flamegraph::Options<'a>` is `#[non_exhaustive]` and implements `Debug`, `Default`, `PartialEq`
(not `Clone`). Fields, in `Debug` order, with defaults:

| Field | Type | Default |
|---|---|---|
| `colors` | `Palette` | `Basic(Hot)` |
| `bgcolors` | `Option<BackgroundColor>` | `None` (chosen from the palette) |
| `uicolor` | `Color` | 0, 0, 0 |
| `hash`, `deterministic` | `bool` | false |
| `palette_map` | `Option<&'a mut PaletteMap>` | `None` |
| `func_frameattrs` | `FuncFrameAttrsMap` | empty |
| `direction` | `Direction` | `Straight` |
| `search_color` | `SearchColor` | 230, 0, 230 |
| `stroke_color` | `StrokeColor` | `None` |
| `title` | `String` | `Flame Graph` |
| `subtitle` | `Option<String>` | `None` |
| `image_width` | `Option<usize>` | `None` (fluid width) |
| `frame_height` | `usize` | 16 |
| `min_width` | `f64` | 0.01 (percent) |
| `font_type` | `String` | `monospace` |
| `font_size` | `usize` | 12 |
| `font_width` | `f64` | 0.59 |
| `text_truncate_direction` | `TextTruncateDirection` | `Left` |
| `count_name` | `String` | `samples` |
| `name_type` | `String` | `Function:` |
| `notes` | `String` | empty |
| `negate_differentials` | `bool` | false |
| `factor` | `f64` | 1.0 |
| `pretty_xml`, `no_sort`, `reverse_stack_order`, `color_diffusion`, `flame_chart` | `bool` | false |
| `base` | `Vec<String>` | empty |

The original's `Debug` output also shows one private boolean, `no_javascript`, after
`reverse_stack_order`. Callers cannot set it.

`Direction { Straight, Inverted }` (default `Straight`) and `TextTruncateDirection { Left, Right }`
(default `Left`) implement `Clone`, `Copy`, `Debug`, `Default`, `Eq`, `PartialEq`.

`FuncFrameAttrsMap` implements `Debug`, `Default`, `Eq`, `PartialEq`:

```rust
pub fn from_file(path: &Path) -> Result<FuncFrameAttrsMap>;
pub fn from_reader<R: BufRead>(reader: R) -> Result<FuncFrameAttrsMap>;
```

### `flamegraph::defaults`

`CHART_TITLE: &str = "Flame Chart"`, `COLORS: &str = "hot"`, `COUNT_NAME: &str = "samples"`,
`FACTOR: f64 = 1.0`, `FONT_SIZE: usize = 12`, `FONT_TYPE: &str = "monospace"`,
`FONT_WIDTH: f64 = 0.59`, `FRAME_HEIGHT: usize = 16`, `MIN_WIDTH: f64 = 0.01`,
`NAME_TYPE: &str = "Function:"`, `SEARCH_COLOR: &str = "#e600e6"`, `STROKE_COLOR: &str = "none"`,
`TITLE: &str = "Flame Graph"`, `UI_COLOR: &str = "#000000"`.

### `flamegraph::color`

```rust
pub type Color = rgb::RGB8;
pub fn parse_hex_color(s: &str) -> Option<Color>;
pub enum BasicPalette { Hot, Mem, Io, Red, Green, Blue, Aqua, Yellow, Purple, Orange }
pub enum MultiPalette { Java, Js, Perl, Python, Rust, Wakeup }
pub enum Palette { Basic(BasicPalette), Multi(MultiPalette) }
pub enum BackgroundColor { Yellow, Blue, Green, Grey, Flat(Color) }
pub enum StrokeColor { Color(Color), None }
pub struct SearchColor(/* private */);
pub struct PaletteMap(/* private */);
```

| Type | Implements |
|---|---|
| `BasicPalette`, `MultiPalette` | `Clone Copy Debug Eq PartialEq` |
| `Palette` | the same + `Default` (`Basic(Hot)`), `FromStr<Err = String>`, `const VARIANTS: &'static [&'static str]` |
| `BackgroundColor` | `Clone Copy Debug Default` (`Yellow`) `Eq PartialEq FromStr<Err = String>` |
| `StrokeColor` | `Clone Copy Debug Eq PartialEq FromStr<Err = String>` |
| `SearchColor` | `Clone Copy Debug Display Eq PartialEq FromStr<Err = String>` |
| `PaletteMap` | `Clone Debug Default Eq PartialEq` |

`StrokeColor` and `SearchColor` have **no** `Default`, although their documentation mentions one:
calling it is a compile error. No type implements `Hash`, `Ord` or `PartialOrd`.

**Strings.** A colour is `#` and exactly six hexadecimal digits, upper or lower case.
`parse_hex_color` returns `None` for anything else. `SearchColor` displays as the colour in the
form `rgb(230,0,230)`.

| `FromStr` | Accepts (case sensitive) | Error text for input `X` |
|---|---|---|
| `Palette` | `aqua blue green hot io java js mem orange perl python purple red rust wakeup yellow` | `unknown color palette: X` |
| `BackgroundColor` | `yellow blue green grey` or a colour | `unknown background color: X` |
| `StrokeColor` | `none` or a colour | `unknown color: X` |
| `SearchColor` | a colour | `unknown color: X` |

`Palette::VARIANTS` holds the sixteen names in the order of the table.

```rust
impl PaletteMap {
    pub fn get(&self, func: &str) -> Option<Color>;
    pub fn insert<S: ToString>(&mut self, func: S, color: Color) -> Option<Color>; // returns the old value
    pub fn iter(&self) -> impl Iterator<Item = (&str, Color)>;
    pub fn from_reader(reader: &mut dyn BufRead) -> Result<Self>;
    pub fn to_writer(&self, writer: &mut dyn Write) -> Result<()>;
    pub fn load_from_file_or_empty(path: &dyn AsRef<Path>) -> Result<Self>;
    pub fn save_to_file(&self, path: &dyn AsRef<Path>) -> Result<()>;
}
```

The file format is in `04-colors.md`.

## Auto traits

All public types are `Send`, `Sync`, `Unpin`, `UnwindSafe` and `RefUnwindSafe`, with one exception:
`flamegraph::Options<'a>` is not `UnwindSafe`.

## Errors

Every fallible function returns `std::io::Error`. The crate's own errors have kind `InvalidData`
and a message; each spec file lists its messages. Errors of the reader, of the writer and of the
file system are returned unchanged. Text that is not UTF-8 gives `InvalidData` with
`stream did not contain valid UTF-8`, or the bad bytes are replaced; each spec file says which.
Warnings go to the `log` crate; the texts are listed where they occur.

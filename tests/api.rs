//! The public surface as a dependent of inferno 0.12 uses it: paths, types, traits, defaults.
#![cfg(feature = "nameattr")]

use std::fmt::{Debug, Display};
use std::io;
use std::path::PathBuf;
use std::str::FromStr;

// What `inferno = { package = "flintstack", ... }` does in a manifest.
use flintstack as inferno;
use inferno::collapse::{
    dtrace, ghcprof, guess, perf, recursive, sample, vsprof, vtune, xctrace, Collapse,
};
use inferno::flamegraph::color::{
    parse_hex_color, BackgroundColor, BasicPalette, Color, MultiPalette, PaletteMap, SearchColor,
    StrokeColor,
};
use inferno::flamegraph::{self, defaults, Direction, FuncFrameAttrsMap, Palette};
use inferno::flamegraph::{Options, TextTruncateDirection};

fn value<T: Clone + Copy + Debug + Eq + PartialEq + Send + Sync + Unpin + 'static>() {}
fn thread_safe<T: Send + Sync + Unpin>() {}
fn folder<T: Collapse + Default + Send + Sync + Unpin>() {}
fn options<T: Clone + Debug + Default + Send + Sync>() {}
fn parsed<T: FromStr<Err = String>>() {}

#[test]
fn types_have_the_traits_that_callers_rely_on() {
    value::<BasicPalette>();
    value::<MultiPalette>();
    value::<Palette>();
    value::<BackgroundColor>();
    value::<StrokeColor>();
    value::<SearchColor>();
    value::<Direction>();
    value::<TextTruncateDirection>();
    value::<Color>();
    parsed::<Palette>();
    parsed::<BackgroundColor>();
    parsed::<StrokeColor>();
    parsed::<SearchColor>();
    thread_safe::<Options<'static>>();
    thread_safe::<FuncFrameAttrsMap>();
    thread_safe::<PaletteMap>();
    folder::<dtrace::Folder>();
    folder::<ghcprof::Folder>();
    folder::<guess::Folder>();
    folder::<perf::Folder>();
    folder::<recursive::Folder>();
    folder::<sample::Folder>();
    folder::<vsprof::Folder>();
    folder::<vtune::Folder>();
    folder::<xctrace::Folder>();
    options::<dtrace::Options>();
    options::<ghcprof::Options>();
    options::<guess::Options>();
    options::<perf::Options>();
    options::<recursive::Options>();
    options::<sample::Options>();
    options::<vtune::Options>();
    options::<inferno::differential::Options>();
    fn shown<T: Display>() {}
    shown::<SearchColor>();
}

#[test]
fn defaults_are_the_documented_ones() {
    let opt = Options::default();
    assert_eq!((defaults::FONT_SIZE, defaults::FONT_WIDTH, defaults::FACTOR), (12, 0.59, 1.0));
    assert_eq!((defaults::FRAME_HEIGHT, defaults::MIN_WIDTH), (16, 0.01));
    assert_eq!((defaults::TITLE, defaults::COUNT_NAME), ("Flame Graph", "samples"));
    assert_eq!((defaults::NAME_TYPE, defaults::FONT_TYPE), ("Function:", "monospace"));
    assert_eq!((defaults::COLORS, defaults::SEARCH_COLOR), ("hot", "#e600e6"));
    assert_eq!(opt.colors, Palette::Basic(BasicPalette::Hot));
    assert_eq!(opt.title, defaults::TITLE);
    assert_eq!(opt.count_name, defaults::COUNT_NAME);
    assert_eq!(opt.name_type, defaults::NAME_TYPE);
    assert_eq!(opt.font_type, defaults::FONT_TYPE);
    assert_eq!((opt.font_size, opt.font_width), (defaults::FONT_SIZE, defaults::FONT_WIDTH));
    assert_eq!((opt.frame_height, opt.min_width), (defaults::FRAME_HEIGHT, defaults::MIN_WIDTH));
    assert_eq!(opt.factor, defaults::FACTOR);
    assert_eq!(defaults::SEARCH_COLOR.parse(), Ok(opt.search_color));
    assert_eq!(defaults::STROKE_COLOR.parse(), Ok(opt.stroke_color));
    assert_eq!(parse_hex_color(defaults::UI_COLOR), Some(opt.uicolor));
    assert_eq!(defaults::COLORS.parse(), Ok(opt.colors));
    assert_eq!(defaults::CHART_TITLE, "Flame Chart");
    assert_eq!(Palette::VARIANTS.len(), 16);
    assert!(Palette::VARIANTS.iter().all(|name| name.parse::<Palette>().is_ok()));
    let threads = perf::Options::default().nthreads;
    assert!(if cfg!(feature = "multithreaded") { threads >= 1 } else { threads == 1 });
}

/// The calls that pprof, flamegraph and other dependents make.
#[test]
fn calls_compile_as_they_are_written_for_inferno() -> io::Result<()> {
    let mut perf_options = perf::Options::default();
    perf_options.skip_after = vec!["main".to_string()];
    let mut folder = perf::Folder::from(perf_options);
    let mut folded = Vec::new();
    folder.collapse(io::empty(), &mut folded)?;
    assert!(folder.collapse_file(Some("no/such/file"), &mut folded).is_err());

    let mut colors = PaletteMap::default();
    let mut svg = Vec::new();
    let mut opt = Options::default();
    opt.palette_map = Some(&mut colors);
    opt.direction = Direction::Inverted;
    flamegraph::from_lines(&mut opt, vec!["a;b 1", "a;c 2"], &mut svg)?;
    flamegraph::from_reader(&mut opt, io::Cursor::new("a 1"), &mut svg)?;
    flamegraph::from_readers(&mut opt, [io::Cursor::new("a 1")], &mut svg)?;
    let missing = flamegraph::from_files(&mut opt, &[PathBuf::from("no/such/file")], &mut svg);
    assert_eq!(missing.unwrap_err().kind(), io::ErrorKind::NotFound);
    drop(opt);
    assert!(colors.get("b").is_some());
    assert_eq!(colors.iter().count(), 4);
    Ok(())
}

#[test]
fn errors_have_the_documented_kind_and_text() {
    let mut out = Vec::new();
    let error = flamegraph::from_lines(&mut Options::default(), [], &mut out).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(error.to_string(), "No stack counts found");
    assert_eq!("plaid".parse::<Palette>(), Err("unknown color palette: plaid".to_string()));
}

/// A writer that fails: the error comes back, nothing panics.
#[test]
fn errors_of_the_writer_are_returned() {
    struct Full;
    impl io::Write for Full {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(io::ErrorKind::Other))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let error = flamegraph::from_lines(&mut Options::default(), ["a 1"], Full).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::Other);
    let folded = recursive::Folder::default().collapse(&b"a;a 1\n"[..], Full);
    assert_eq!(folded.unwrap_err().kind(), io::ErrorKind::Other);
}

//! Folded stacks to an interactive SVG flame graph.
//!
//! Every function here takes the same [`Options`] and writes the same SVG for the same lines. The
//! file is self-contained: it opens in any browser, where a click zooms and Ctrl+F searches.
//!
//! A line is a stack and a count, `root;caller;leaf 42`. A line with two counts,
//! `root;caller;leaf 40 42`, comes from [`differential`](crate::differential) and colours the frame
//! by the change.

#[cfg(feature = "nameattr")]
mod attrs;
#[cfg(not(feature = "nameattr"))]
#[path = "no_attrs.rs"]
mod attrs;
/// Colours and palettes.
pub mod color;
/// The default of every option, as the command line shows it.
pub mod defaults;
mod lines;
mod merge;
mod options;
mod svg;

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::PathBuf;

use log::{error, warn};

#[cfg(feature = "nameattr")]
pub use attrs::FuncFrameAttrsMap;
pub use color::Palette;
pub use options::{Direction, Options, TextTruncateDirection};

use crate::util::{invalid, not_utf8};

/// Makes a flame graph from folded lines.
///
/// The lines need not be sorted. Without a single usable sample the error has the kind
/// `InvalidData`, and a small SVG that says so is still written.
pub fn from_lines<'a, I, W>(opt: &mut Options<'_>, lines: I, writer: W) -> io::Result<()>
where
    I: IntoIterator<Item = &'a str>,
    W: Write,
{
    let reversed;
    let mut lines = lines::read(opt, lines)?;
    if opt.reverse_stack_order {
        if opt.no_sort {
            warn!(
                "Input lines are always sorted when `reverse_stack_order` is `true`. \
                 The `no_sort` option is being ignored."
            );
        }
        reversed = lines::reversed(&lines);
        lines = lines::read(&Options::default(), reversed.lines())?;
        lines::sort(&mut lines);
    } else {
        if !opt.base.is_empty() && !opt.no_sort && !opt.flame_chart {
            lines::cut_to_base(&opt.base, &mut lines);
        }
        lines::order(opt, &mut lines);
    }

    let frames = merge::merge(&lines, opt.min_width);
    drop(lines);
    if frames.total == 0 {
        const NOTHING: &str = "No stack counts found";
        error!("{NOTHING}");
        svg::write_error(opt, writer)?;
        return Err(invalid(NOTHING));
    }
    svg::write(opt, &frames, writer)
}

/// Makes a flame graph from a reader over folded lines.
///
/// The reader is read to its end first; it needs no buffer of its own.
pub fn from_reader<R: Read, W: Write>(
    opt: &mut Options<'_>,
    reader: R,
    writer: W,
) -> io::Result<()> {
    from_readers(opt, std::iter::once(reader), writer)
}

/// Makes one flame graph from several readers, as if their contents followed each other.
pub fn from_readers<R, W>(opt: &mut Options<'_>, readers: R, writer: W) -> io::Result<()>
where
    R: IntoIterator,
    R::Item: Read,
    W: Write,
{
    let mut input = Vec::new();
    for mut reader in readers {
        reader.read_to_end(&mut input)?;
    }
    from_bytes(opt, &input, writer)
}

/// Makes one flame graph from several files. `-`, or an empty list, is standard input.
pub fn from_files<W: Write>(opt: &mut Options<'_>, files: &[PathBuf], writer: W) -> io::Result<()> {
    let mut input = Vec::new();
    if files.is_empty() {
        io::stdin().read_to_end(&mut input)?;
    }
    for path in files {
        if path.as_os_str() == "-" {
            io::stdin().read_to_end(&mut input)?;
        } else {
            File::open(path)?.read_to_end(&mut input)?;
        }
    }
    from_bytes(opt, &input, writer)
}

fn from_bytes<W: Write>(opt: &mut Options<'_>, input: &[u8], writer: W) -> io::Result<()> {
    let text = std::str::from_utf8(input).map_err(|_| not_utf8())?;
    from_lines(opt, Lines { rest: text }, writer)
}

/// The lines of a text without their line breaks; trimming is left to the parser.
struct Lines<'a> {
    rest: &'a str,
}

impl<'a> Iterator for Lines<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        if self.rest.is_empty() {
            return None;
        }
        let end = memchr::memchr(b'\n', self.rest.as_bytes());
        let (line, rest) = match end {
            Some(end) => (&self.rest[..end], &self.rest[end + 1..]),
            None => (self.rest, ""),
        };
        self.rest = rest;
        Some(line)
    }
}

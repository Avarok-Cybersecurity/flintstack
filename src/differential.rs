//! Two folded profiles into one that shows what changed.
//!
//! The result has two counts per line, `stack before after`. [`flamegraph`](crate::flamegraph)
//! draws the counts of the second profile and colours each function by its change: red for more,
//! blue for less.
//!
//! ```
//! use flintstack::differential::{from_readers, Options};
//!
//! let mut out = Vec::new();
//! from_readers(Options::default(), &b"a;b 1\na;c 2\n"[..], &b"a;b 5\n"[..], &mut out)?;
//! assert_eq!(out, b"a;b 1 5\na;c 2 0\n");
//! # Ok::<(), std::io::Error>(())
//! ```

use std::borrow::Cow;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

use log::warn;

use crate::util::count::{self, parse_count, Counts};
use crate::util::hash::Seed;

/// How to compare two profiles.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// Scale the first profile so that both have the same total.
    pub normalize: bool,
    /// Write every number like `0x1f` as `0x...`, so that addresses do not keep stacks apart.
    pub strip_hex: bool,
}

/// Compares two files.
pub fn from_files<P1, P2, W>(
    opt: Options,
    file_before: P1,
    file_after: P2,
    writer: W,
) -> io::Result<()>
where
    P1: AsRef<Path>,
    P2: AsRef<Path>,
    W: Write,
{
    let before = BufReader::new(File::open(file_before)?);
    let after = BufReader::new(File::open(file_after)?);
    from_readers(opt, before, after, writer)
}

/// Compares two profiles. The lines come out sorted.
pub fn from_readers<R1, R2, W>(opt: Options, before: R1, after: R2, writer: W) -> io::Result<()>
where
    R1: BufRead,
    R2: BufRead,
    W: Write,
{
    let mut stacks = Counts::new(Seed::random());
    let total_before = read(opt, before, &mut stacks, 0)?;
    let total_after = read(opt, after, &mut stacks, 1)?;
    if opt.normalize && total_before != total_after {
        stacks.update(|[before, _]| {
            *before = (*before as f64 * total_after as f64 / total_before as f64) as u64;
        });
    }
    count::write(&[stacks], writer)
}

/// Adds the counts of one profile in column `side` and returns their sum.
fn read<R: BufRead>(
    opt: Options,
    mut reader: R,
    stacks: &mut Counts<2>,
    side: usize,
) -> io::Result<u64> {
    let mut total = 0_u64;
    let mut warned = false;
    let mut line = Vec::new();
    while reader.read_until(b'\n', &mut line)? > 0 {
        let text = String::from_utf8_lossy(&line);
        let mut cut = false;
        let parsed = parse(text.trim_end_matches(['\r', '\n']), &mut cut);
        if cut && !warned {
            warned = true;
            warn!("The input data has fractional sample counts that will be truncated to integers");
        }
        let Some((stack, count)) = parsed else {
            warn!("Unable to parse line: {text}");
            line.clear();
            continue;
        };
        let stack = if opt.strip_hex { strip_hex(stack) } else { Cow::Borrowed(stack) };
        total = total.wrapping_add(count);
        let sum = &mut stacks.of(&stack)[side];
        *sum = sum.wrapping_add(count);
        line.clear();
    }
    Ok(total)
}

fn parse<'a>(line: &'a str, cut: &mut bool) -> Option<(&'a str, u64)> {
    let (stack, count) = line.rsplit_once(' ')?;
    Some((stack.trim_end(), parse_count(count.trim_end(), cut)?))
}

/// Replaces the digits of every hexadecimal number by dots.
fn strip_hex(stack: &str) -> Cow<'_, str> {
    if !stack.contains("0x") {
        return Cow::Borrowed(stack);
    }
    let mut out = String::with_capacity(stack.len());
    let mut rest = stack;
    while let Some(at) = rest.find("0x") {
        let (head, tail) = rest.split_at(at + 2);
        let digits = tail.bytes().take_while(u8::is_ascii_hexdigit).count();
        out.push_str(head);
        if digits > 0 {
            out.push_str("...");
        }
        rest = &tail[digits..];
    }
    out.push_str(rest);
    Cow::Owned(out)
}

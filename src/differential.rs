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
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;

use log::warn;

use crate::util::count::parse_count;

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
pub fn from_readers<R1, R2, W>(opt: Options, before: R1, after: R2, mut writer: W) -> io::Result<()>
where
    R1: BufRead,
    R2: BufRead,
    W: Write,
{
    let mut stacks = BTreeMap::new();
    let total_before = read(opt, before, &mut stacks, 0)?;
    let total_after = read(opt, after, &mut stacks, 1)?;
    let mut out = Vec::new();
    for (stack, [mut before, after]) in stacks {
        if opt.normalize && total_before > 0 {
            before = (before as f64 * total_after as f64 / total_before as f64) as u64;
        }
        writeln!(out, "{stack} {before} {after}")?;
    }
    writer.write_all(&out)?;
    writer.flush()
}

/// Adds the counts of one profile in column `side` and returns their sum.
fn read<R: BufRead>(
    opt: Options,
    mut reader: R,
    stacks: &mut BTreeMap<String, [u64; 2]>,
    side: usize,
) -> io::Result<u64> {
    let mut total = 0_u64;
    let mut warned = false;
    let mut line = Vec::new();
    while reader.read_until(b'\n', &mut line)? > 0 {
        let text = String::from_utf8_lossy(&line);
        let Some((stack, count, cut)) = parse(text.trim_end_matches(['\r', '\n'])) else {
            warn!("Unable to parse line: {text}\n    ", text = text.trim_end_matches(['\r', '\n']));
            line.clear();
            continue;
        };
        if cut && !warned {
            warned = true;
            warn!("The input data has fractional sample counts that will be truncated to integers");
        }
        let stack = if opt.strip_hex { strip_hex(stack) } else { Cow::Borrowed(stack) };
        total = total.wrapping_add(count);
        let counts = match stacks.get_mut(&*stack) {
            Some(counts) => counts,
            None => stacks.entry(stack.into_owned()).or_default(),
        };
        counts[side] = counts[side].wrapping_add(count);
        line.clear();
    }
    Ok(total)
}

fn parse(line: &str) -> Option<(&str, u64, bool)> {
    let (stack, count) = line.rsplit_once(' ')?;
    let (count, cut) = parse_count(count)?;
    Some((stack.trim_end(), count, cut))
}

/// Replaces the digits of every hexadecimal number by dots.
fn strip_hex(stack: &str) -> Cow<'_, str> {
    let mut parts = stack.split("0x");
    let first = parts.next().unwrap_or_default();
    if first.len() == stack.len() {
        return Cow::Borrowed(stack);
    }
    let mut out = first.to_string();
    for part in parts {
        let digits = part.bytes().take_while(u8::is_ascii_hexdigit).count();
        out.push_str(if digits > 0 { "0x..." } else { "0x" });
        out.push_str(&part[digits..]);
    }
    Cow::Owned(out)
}
